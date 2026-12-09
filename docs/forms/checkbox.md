---
title: Checkbox
description: A checkbox for a bool column, with rules that require it checked, as for a confirmation, or left unchecked.
type: reference
related:
  - forms/toggle
  - forms/checkbox-list
  - actions/modals
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: Checkbox
preview: An order's form with its number, customer, total, shipping country and placed date, and the Gift wrap checkbox checked under its helper text.
---

`Checkbox` edits a boolean value with a box beside its label.

![An order's "Gift wrap" checkbox, checked, with "Ships without its prices on the packing slip" under it](/previews/forms/checkbox.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Checkbox, DateTimePicker, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            Checkbox::new(Order::gift_wrap)
                .helper_text("Ships without its prices on the packing slip."),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

An order's gift-wrap choice saves as `true` or `false`. An omitted value on create defaults to `false`; strings, numbers and `null` fail validation.

**Binds to:** `bool` columns and boolean [action inputs](../actions/modals.md).

**Compiles only on:** `bool`.

<details>
<summary>A checkbox bound to a nullable text column</summary>

```text
error[E0277]: a boolean component can't show a column of type `Option<String>`
   --> src/admin/resources/orders.rs:6:23
    |
  6 |         Checkbox::new(Order::notes),
    |         ------------- ^^^^^^^^^^^^ this column isn't `bool`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Boolean` is not implemented for `Option<String>`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`default`](#default), [`default_with`](#default_with) | `bool`, or `Fn(&User) -> bool` | Whether a create form starts with it checked |
| [`accepted`](#accepted) | | Requires the box checked |
| [`declined`](#declined) | | Requires the box unchecked |

`Checkbox` also takes every [field option](field-basics.md).

## Values

### `default`

Sets the create form's checked state. Halogen also uses this value when a create request omits the field. The implicit default is `false`.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Checkbox, Form};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Checkbox::new(Order::gift_wrap).default(true)
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default)

### `default_with`

Computes the create default from the panel user. The closure receives `&User` and returns `bool`.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default_with)

## Rules

### `accepted`

Requires `true`. The browser marks the box required, and the server validates the submitted value. Use it for a confirmation before an action runs:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
use halogen::form::Checkbox;
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Cancels an open order, once the team has refunded its payment.
#[derive(Action)]
pub struct CancelOrder;

#[derive(Input, Serialize, Deserialize)]
pub struct CancelOrderInput {
    pub refunded: bool,
}

impl Action<OrderResource> for CancelOrder {
    type Input = CancelOrderInput;

    fn definition(
        definition: ActionDefinition<Order, CancelOrderInput>,
    ) -> ActionDefinition<Order, CancelOrderInput> {
        definition.schema((Checkbox::new(CancelOrderInput::refunded)
            .label("The customer's payment is refunded")
            .accepted(),))
    }

    async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(match order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order is cancelled."),
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: CancelOrderInput,
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!("Order #{} cancelled.", order.number)))
    }
}
# fn main() {}
```

Combining `accepted` and `declined` stops boot with "the `refunded` checkbox can't be both accepted and declined".

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.accepted)

### `declined`

Requires `false`. The server checks this rule; the browser has no corresponding constraint.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.declined)

## Testing

Submit a boolean with `FormData`, then reload the order to check its saved gift-wrap choice. [Test forms](../testing/forms.md) describes the helpers.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_is_wrapped_as_a_gift(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let wrapped = FormData::new().set(Order::gift_wrap, true);

    app.halogen()
        .update::<OrderResource>(&order.number, wrapped)
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert!(Order::find_or_fail(order.id).await?.gift_wrap);
    Ok(())
}
```

## See also

- Reference: [`Toggle`](toggle.md), the same value as a switch
- Reference: [`CheckboxList`](checkbox-list.md), for several values
- How-to: [Ask for input in a modal](../actions/modals.md)
- Testing: [Test forms](../testing/forms.md)
- [`Checkbox` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html)
