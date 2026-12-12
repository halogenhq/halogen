---
title: React to input on the server
description: Run a server hook when a field changes, and merge what it sets into the form's unsaved values.
type: how-to
related:
  - forms/form-state
  - forms/repeater
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms/form-state
filament: Live fields
roadmap: [P7]
---

Run a hook on the server each time a field changes, and merge the values it sets into the form before the user saves. Choosing an order's customer fills in the country it ships to, and the team can still change it for a gift.

Before you start, reach for an [expression](expressions.md) when the decision reads only the form's values, and for [dependent options](dependent-options.md) when one select's choices follow another's. A live field is for what needs the database or the user.

## Run a hook when a field changes

Give the field `after_state_updated`. The hook takes `&mut FormState<Order>` and the panel's user, returns `laravel::Result<()>`, and may await queries. This one reads the chosen customer's country into the shipping country. It writes nothing: the page merges what the hook set, and the next save writes it.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, FormState, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            Select::relationship(Order::customer_id, Customer::name)
                .label("Customer")
                .searchable()
                .required()
                .after_state_updated(fill_shipping_country),
            TextInput::new(Order::shipping_country).required().max_length(100),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}

/// An order ships to where its customer lives, which the team can change for a gift.
async fn fill_shipping_country(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(customer) = state.get(Order::customer_id)
        && let Some(customer) = Customer::find(customer).await?
    {
        state.set(Order::shipping_country, customer.country);
    }
    Ok(())
}
# fn main() {}
```

## Read and change the form

`get(column)` reads a value typed by its column, and `set(column, value)` sets one. A value that's missing, or that doesn't decode as its column's, reads `None`, and a nullable column left empty reads `Some(None)`. `operation()` tells the create form from the edit form.

`set_options` replaces the choices that a select shows, and returns a result since it encodes them. `set_hidden`, `set_required` and `set_disabled` change how the page shows a field. They change the page alone: the save still checks the declared rules and option sources, so a required mark that the hook adds requires nothing on the server, and an option it adds lets no value through. Declare `required_when`, `visible_when` or `disabled_when` for a decision the server enforces, and set the values that those expressions read.

## Choose when the field sends its state

A field with a hook sends the form's state each time its value changes. `live_on_blur()` waits until the focus leaves the field, and `live_debounced(Duration::from_millis(500))` until the user pauses typing for that long. `live()` sends each change again. A timing without a hook sends nothing.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use std::time::Duration;

use halogen::form::{FormState, TextInput};
use crate::models::{Order, User};

async fn normalize_number(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(number) = state.get(Order::number) {
        state.set(Order::number, number.trim().to_owned());
    }
    Ok(())
}
# fn main() { let _ =
TextInput::new(Order::number)
    .live_debounced(Duration::from_millis(500))
    .after_state_updated(normalize_number)
# ; }
```

## Fill an item's fields

A field of a [repeater's](repeater.md) or a builder's items takes the item's own state: the hook's `FormState` is typed by the item's struct or related model, and reads and sets the fields of the item whose field changed, never the rest of the form. Here a line of an order starts at its product's price, which the team can lower for a discount.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, FormState, Repeater, Select, TextInput};

use crate::models::{Order, OrderItem, Product, User};

/// A line starts at its product's price, which the team can lower for a discount.
async fn fill_unit_price(
    state: &mut FormState<OrderItem>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(product) = state.get(OrderItem::product_id)
        && let Some(product) = Product::find(product).await?
    {
        state.set(OrderItem::unit_price, product.price);
    }
    Ok(())
}
# fn form(form: Form<Order>) -> Form<Order> { form.components((
Repeater::has_many(Order::items).schema(|item: Form<OrderItem>| {
    item.components((
        Select::relationship(OrderItem::product_id, Product::name)
            .required()
            .after_state_updated(fill_unit_price),
        TextInput::new(OrderItem::quantity).required().min_value(1),
        TextInput::new(OrderItem::unit_price).prefix("$").required(),
    ))
})
# ,)) }
# fn main() {}
```

The page names the field by its path in the form, the list's name, the item's index and the field's name, as `items.1.product_id`, and a builder's block puts its `data` before the field, as `sections.2.data.title`. What the hook sets comes back under the same item's path, so the other items keep their values. A list that the user may not change, or that their policy hides, makes its items' fields so too.

## Use live fields in pages, relation managers and modals

The same hook works in every form that sends its state, each typed by what the form holds:

- A [schema page's](../pages/index.md) form, when the page has a `submit`: the hook takes `FormState` of the page's data, such as `FormState<Profile>`.
- A [relation manager's](../resources/relation-managers.md) create and edit forms, typed by the related model: Shop's Items manager can give its product select `fill_unit_price` from the sample above.
- An [action's](../actions/index.md) modal, typed by the action's input.

```rust,ignore {title="src/admin/actions/ship_with_carrier.rs"}
use halogen::form::{FormState, Select, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct ShipWithCarrier;

#[derive(Input, Serialize, Deserialize)]
pub struct ShipInput {
    pub carrier: String,
    pub tracking_number: String,
}

impl Action<OrderResource> for ShipWithCarrier {
    type Input = ShipInput;

    fn definition(
        definition: ActionDefinition<Order, ShipInput>,
    ) -> ActionDefinition<Order, ShipInput> {
        definition.schema((
            Select::new(ShipInput::carrier)
                .options([("ups", "UPS"), ("fedex", "FedEx"), ("dhl", "DHL")])
                .required()
                .after_state_updated(tracking_prefix),
            TextInput::new(ShipInput::tracking_number).required().max_length(40),
        ))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: ShipInput,
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Shipped).shipped_at(laravel::now()).await?;
        Ok(ActionResult::success(format!("Order #{} shipped.", order.number)))
    }
}

/// UPS numbers start with "1Z", which the team then completes from the label.
async fn tracking_prefix(
    state: &mut FormState<ShipInput>,
    _user: &User,
) -> laravel::Result<()> {
    if state.get(ShipInput::carrier).as_deref() == Some("ups") {
        state.set(ShipInput::tracking_number, "1Z");
    }
    Ok(())
}
```

A form that sends no state fails the boot with its live fields named, as [Form boot errors](../reference/boot-forms.md#live-fields-outside-a-form-that-sends-its-state) lists: a dashboard's filters, a record page's form and a schema page without `submit`.

## What the server authorizes

Each form posts its state to a route of its own, authorized as the form's save is:

| Form | Route | Authorized by |
|---|---|---|
| A resource's create or edit form | `POST {panel}/{resource}/form-state` | The policy's `create`, or its `update` of the record within the resource's query scope |
| A nested resource's create or edit form | `POST {panel}/{parent}/{parent_key}/{resource}/form-state` | The parent resource's `view` of the parent record, then the nested resource's `create` or `update`, over the parent record's related records |
| A schema page's form | `POST {panel}/{page}/form-state` | The page's `authorize` and `authorize_submit` |
| A relation manager's create or edit form | `POST {panel}/{resource}/{record}/relations/{relation}/form-state` | The manager's create action, which the related policy's `create` offers, or the rows' edit action and the policy's `update` of the related record, whose form no lock holds |
| An action's modal | `POST {action's URL}/form-state` | The action's own run: its `authorize` and the record's policy |

A denial is a `403`, as is a field that the user may not change, and a record outside the scope is a `404`, as is a field that the form doesn't show or that has no hook. On every route the hook reads only the fields that the user may see and sets only those they may change. The routes share the panel's Precognition budget of 60 requests a minute for each user.

## How the page keeps edits and answers in step

An answer never overwrites what the user typed while it was on its way: a field, or a list whose item the user edited, keeps the user's value. The page drops an answer that a later change overtook, and sends a waiting debounced change before a save. A save waits for the answers in flight, and a live change waits for a save, so the save submits the values that the last answer set.

## Test a live field

`form_state` sends a change of a resource's create form, with typed `FormData` as the state before it, and `assert_set` checks what the hook set. `record(key)` sends the edit form's. Check that the record is unchanged afterwards. A schema page's, a relation manager's or an item's field is a `post` of the form's route with the field's name or path and the state as JSON.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_customer_fills_the_country(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .form_state::<OrderResource>(FormData::new().set(Order::number, "10264"))
        .set(Order::customer_id, customer.id)
        .acting_as(&staff)
        .await
        .assert_set(Order::shipping_country, customer.country.clone());
    Ok(())
}
```

## Troubleshooting

A hook can't widen what the user may do: compare the access of the field that changed with that of the fields the hook reads and sets.

### The hook runs but a field doesn't change

Check the field's `visible_for` and `editable_for`, the operations it's hidden or disabled on, and whether it's read-only. The answer holds only the fields that the user may change. An item's field changes only in the item whose field the user changed.

### A present value cannot be read [#get-returns-none-for-a-field-that-has-a-value]

Check whether a policy hides the field from the user, and whether its value decodes as its column's. A field that the state leaves out reads `None`, and a nullable column left empty reads `Some(None)`.

## See also

- Reference: [Repeater](repeater.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
