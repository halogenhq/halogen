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

Run server code when a user changes a field, then apply its results to the form before saving.

Before you start: [Field basics](field-basics.md) introduces the fields that can carry an `after_state_updated` hook.

## Run a hook when a field changes

Attach `after_state_updated` to fill an order's shipping country from its chosen customer:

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

The browser sends form state to the server, which returns a patch. The async hook receives `&mut FormState<Order>` and the panel user and returns `laravel::Result<()>`. It does not save the record. The returned values become form edits for the user's next save.

## Read and change the form

`FormState` reads and changes values through typed columns:

| Method | Does |
|---|---|
| `get(Order::customer_id)` | Returns the field's value, typed as its field writes it, or `None` when the state holds no value that fits the column, as for a field hidden from the user. An empty `Option` column reads `Some(None)`. |
| `set(Order::shipping_country, "Canada")` | Sets the field's value, which the page shows as if the user had typed it |
| `set_options(Order::status, [(OrderStatus::Pending, "Pending")])?` | Swaps the options a select offers, server-loaded ones included |
| `set_hidden(column, true)`, `set_required`, `set_disabled` | Hides, requires or disables the field on the page, or undoes that |
| `operation()` | Returns the page the form is on: `Operation::Create` or `Operation::Edit` |

Patches affect the interface; save validation still uses the declared fields, rules and expressions. `set_options` can narrow choices but cannot make an otherwise invalid choice save. `set_required` changes the mark, while server requirements come from rules. Hidden or disabled controls omit their values from submission.

For requirements and write exclusions the server must enforce, declare [`visible_when`, `disabled_when` or `required_when`](conditions.md) and have the hook fill their source values.

## Choose when the field sends its state

Use `live()` to send every change, `live_on_blur()` to wait for focus to leave, or `live_debounced(Duration::from_millis(500))` to wait for a typing pause:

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

Immediate changes are the default for fields with hooks. Timing methods alone do not make a field live.

## Use live fields in modals, pages and items

Action modals, schema pages and relation-manager forms send state through their own routes, authorized like their submit operations. An action hook uses `FormState` parameterized by the action's input:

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

Within a repeater item or builder block, the hook reads and changes only that item's fields.

## What the server authorizes

Resource forms post to `{panel}/{resource}/form-state`. Create requests require the policy's `create`; edits require `update` on a record within the resource scope. Denial returns `403`, while an out-of-scope record returns `404`.

Hooks read only fields the user can see and change only fields they can edit. [Field authorization](field-authorization.md) applies to the live field itself and to its patch. Requests share the 60-per-minute panel Precognition budget with [live validation](validation.md#validate-a-field-as-the-user-leaves-it).

## How the page keeps edits and answers in step

The browser preserves edits made while a request runs and discards answers overtaken by another change or a save. Saving first flushes pending debounced changes and waits for their answers. Live changes also wait for an active save.

Use an [expression](conditions.md) when form values alone determine the result; it evaluates without a server request.

## Test a live field

Send state with `form_state` and assert the returned patch:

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

The helper starts in Create. Add `.record(order.number)` for Edit. [Test forms](../testing/forms.md) covers state assertions.

## Troubleshooting

### The hook runs but a field doesn't change

Check `editable_for`, page disabling and read-only settings. The response includes changes only to fields the user can edit.

### `get` returns `None` for a field that has a value

Check whether page restrictions or `visible_for` exclude it, or whether the supplied value decodes as its column type. An empty nullable field reads as `Some(None)`.

## See also

- How-to: [Show, hide and disable fields](conditions.md)
- How-to: [Make options follow other fields](dependent-options.md)
- Reference: [Form actions](form-actions.md)
- Testing: [Test forms](../testing/forms.md)
