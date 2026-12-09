---
title: React to input on the server
description: Run Rust when a field changes to fill other values, replace options or adjust field visibility.
type: how-to
related:
  - forms/conditions
  - forms/dependent-options
  - forms/field-authorization
  - forms/form-actions
  - testing/forms
prerequisites:
  - forms
filament: Live fields
roadmap: [P7]
---

Fill in the rest of the form from the database as the user picks a value, such as the shipping country of the customer they chose.

Before you start: a live field is any field with an `after_state_updated` hook, as [Field basics](field-basics.md) introduces fields.

## Run a hook when a field changes

`after_state_updated` makes a field live. When the user changes it, the browser sends the form's state to the server, which runs the hook and answers with what the hook changed. When the team picks an order's customer, the shipping country fills in from the customer's:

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

The hook is an `async fn`, or an async closure such as `async |state: &mut FormState<Order>, user: &User| { .. }`, that takes the form's `FormState` and the panel's user and returns `laravel::Result<()>`. It writes nothing to the database: the page shows the values it set as if the user had typed them, and the user's save writes them.

## Read and change the form

A hook reads and changes the form through `FormState`, one typed column at a time, as the browser holds it:

| Method | Does |
|---|---|
| `get(Order::customer_id)` | Returns the field's value, typed as its field writes it, or `None` when the state holds no value that fits the column, as for a field hidden from the user. An empty `Option` column reads `Some(None)`. |
| `set(Order::shipping_country, "Canada")` | Sets the field's value, which the page shows as if the user had typed it |
| `set_options(Order::status, [(OrderStatus::Pending, "Pending")])?` | Swaps the options a select offers, server-loaded ones included |
| `set_hidden(column, true)`, `set_required`, `set_disabled` | Hides, requires or disables the field on the page, or undoes that |
| `operation()` | Returns the page the form is on: `Operation::Create` or `Operation::Edit` |

A hook changes what the page shows, and the save still validates by the fields' own rules and conditions, which the server evaluates afresh:

- `set_options` can narrow a select's options but never widen them: the save checks the choice against the select's own options.
- `set_required` shows the required mark; the save requires the field only if its rules or conditions do.
- A field the hook hides or disables submits nothing, as with any hidden or disabled field.

So a field that a save must leave out or require takes [`visible_when`, `disabled_when` or `required_when`](conditions.md), and the hook sets the values those conditions read.

## Choose when the field sends its state

Each live field sets how often it sends the form's state:

- `live()`, the default, sends it on every change of the value, which suits a select, a toggle or a date.
- `live_on_blur()` sends it once the user leaves the field after a change.
- `live_debounced(Duration::from_millis(500))` sends it once the value has stayed unchanged that long, which suits a text input.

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

These three do nothing on a field without `after_state_updated`.

## Use live fields in modals, pages and items

A live field works in every form: an action's modal, a schema page, a relation manager's create and edit forms, and the items of a repeater or a builder. Each form sends its state through a route of its own, authorized as its own submit: an action's modal as the action's run, a schema page as its submit, a relation manager's form as its save. In a modal, the hook's `FormState` is typed by the action's input. When the team ships an order and picks the carrier, the tracking number starts with the carrier's prefix:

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

In a repeater's or a builder's item, the hook reads and sets the fields of that item, so each item reacts to its own values.

## What the server authorizes

A resource's form posts its state to `{panel}/{resource}/form-state`, a route that writes nothing. Each request is authorized as the page's save would be:

- on the create page by the policy's `create`, and on the edit page by its `update` of the record, within the resource's query scope;
- a user who may not save the form gets a `403`, and a record outside the scope a `404`;
- the hook reads only the fields the page shows the user, and its changes reach only the fields they may change, so a field the user may not change is never live for them (see [Control who sees and changes a field](field-authorization.md)).

These requests share the panel's Precognition throttle with [live validation](validation.md#validate-a-field-as-the-user-leaves-it): 60 a minute per user.

## How the page keeps edits and answers in step

- Whatever the user types into a field while a change is in flight stays.
- An answer that a later change or a save overtakes is dropped.
- A save first sends any change still waiting out its debounce, and goes once the changes before it are answered, so the form saves what the hook set. A change waits for a running save in the same way.

A [condition](conditions.md) shows or hides a field with no request at all, which a hook can't match for speed, so use a hook only when the decision needs the server.

## Test a live field

`form_state` sends a change as the browser does and asserts on what the hook set:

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

It starts from the create page's state, and `.record(order.number)` turns it into the edit page's. [Test forms](../testing/forms.md) has more.

## Troubleshooting

### The hook runs but a field doesn't change

The user may not change that field: an `editable_by` denies them, or the page shows it disabled or read-only. The hook's changes reach only the fields the user may change.

### `get` returns `None` for a field that has a value

The field is hidden from the user, by `visible_to` or by its page, so the state doesn't hold it for them; or the value doesn't fit the column's type.

## See also

- How-to: [Show, hide and disable fields](conditions.md)
- How-to: [Make options follow other fields](dependent-options.md)
- Reference: [Form actions](form-actions.md)
- Testing: [Test forms](../testing/forms.md)
