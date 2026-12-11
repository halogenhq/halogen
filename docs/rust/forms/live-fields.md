---
title: React to input on the server
description: Run a server hook after a field changes and apply its returned patch to unsaved form values.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Live fields
roadmap: [P7]
---

Run a server hook after a field changes and apply its returned patch to unsaved form values.

Before you start, use an [expression](expressions.md) for decisions based only on form values and [dependent options](dependent-options.md) for a single choice source.

## Run a hook when a field changes

Attach `after_state_updated` to the triggering field. The hook receives `&mut FormState<Order>` and the panel user, returns `laravel::Result<()>` and may await database queries. This example loads the customer’s country into shipping country. It does not persist the order: the response patches form state for the next save.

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

Read typed values through `get(column)` and set them through `set(column, value)`. A missing or undecodable value returns `None`; a nullable empty column returns `Some(None)`. `operation()` identifies Create or Edit. `set_options` returns a result and replaces visible choices; `set_hidden`, `set_required` and `set_disabled` patch presentation with booleans.

The save still checks declared rules and option sources. A patched required mark cannot create a server requirement, and a patched option list cannot authorize an invalid value. Declare `required_when`, `visible_when` or `disabled_when` for server-enforced decisions, then set values those expressions read.

## Choose when the field sends its state

A field with a hook sends changes immediately by default. Choose `live_on_blur()` to wait until focus leaves, or `live_debounced(Duration::from_millis(500))` for a typing pause. `live()` restores immediate changes. A timing option without a hook does not make a request.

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

## Use live fields in modals, pages and items

Action inputs use `FormState<Input>` rather than model state. Action modals, schema pages and relation-manager forms authorize their state routes like their submissions. Item hooks operate within their own item’s fields.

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

## What the server authorizes

Resource forms post to `{panel}/{resource}/form-state`. Create needs `create`; Edit needs `update` on a record resolved within the resource scope. Denial returns `403`, and an unavailable record returns `404`. The server removes hidden state and filters patches to editable fields. Requests share the panel’s 60-per-minute user budget with Precognition validation.

## How the page keeps edits and answers in step

A response does not overwrite edits made while it was running. The browser drops obsolete answers and flushes pending debounced changes before saving. A save waits for those answers; live requests also wait for an active save. This ordering keeps the saved submission aligned with the latest accepted patch.

## Test a live field

Call `form_state` with typed `FormData` and assert the returned fields with `assert_set`. The helper starts in Create; add `record(key)` for Edit. Check that a patch changes form state without persisting the record.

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

Compare the triggering field’s access with the fields the hook reads and changes. A valid hook cannot expand its own write access.

### The hook runs but a field doesn't change

Check field policies, operation restrictions and read-only or disabled state. The returned patch includes only fields the user may edit.

### A present value cannot be read [#get-returns-none-for-a-field-that-has-a-value]

Check whether visibility excluded the field and whether the value decodes as its column type. Distinguish missing state from a nullable empty value, which reads `Some(None)`.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
