---
title: Checkbox
description: Checkbox writes a boolean through a labelled box.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Checkbox
---

`Checkbox` writes a boolean through a labelled box.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form with its number, customer, total, shipping country and placed date, and the Gift wrap checkbox checked under its helper text."}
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

**Binds to:** `bool` columns and boolean input members.

**Compiles only on:** `Boolean` columns. A checked box writes `true`; an unchecked box writes `false`. Create uses `false` when omitted unless a default overrides it. Strings, numbers and `null` fail decoding.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `bool` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Required agreement](#accepted) | `accepted` | — | Require the boolean value `true` and mark the control required. |
| [Required refusal](#declined) | `declined` | — | Require the boolean value `false` on the server. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default_with)

## Rules

Rules apply during a write, including a direct submission that bypasses the control.

### Required agreement [#accepted]

Require the boolean value `true` and mark the control required. Combining this with `declined` stops boot.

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

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.accepted)

### Required refusal [#declined]

Require the boolean value `false` on the server. Combining this with `accepted` stops boot.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.declined)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
