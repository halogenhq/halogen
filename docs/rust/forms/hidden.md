---
title: Hidden
description: Hidden supplies an invisible browser input or a server-assigned create value.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Hidden
---

`Hidden` supplies an invisible browser input or a server-assigned create value.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, Hidden, Select, TextInput};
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
            // Whoever enters an order by phone took it.
            Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

**Binds to:** serializable values that the column’s form decoder accepts.

**Compiles only on:** columns implementing `FormValue` for the chosen constructor. Use the server-assignment constructor when a user must not choose the value. A browser-hidden input is editable through a direct request.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Browser-carried values](#hiddennew) | `Hidden::new` | a column | Create an input with no visible control. |
| [Server assignments](#hiddenfill_on_create) | `Hidden::fill_on_create` | a column, `Fn(&User) -> value` | Assign the column from a typed user closure during create. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Browser-carried values [#hiddennew]

Create an input with no visible control. Its submitted value remains user input and passes the field’s validation.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{FileUpload, Form, Hidden};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
FileUpload::new(Product::manual)
    .accepted_file_types(["application/pdf"])
    .store_file_names_in(Product::manual_name),
Hidden::new(Product::manual_name)
#     ,))
# }
# fn main() {}
```

[`Hidden::new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.new)

## Server assignments [#hiddenfill_on_create]

Assign the column from a typed user closure during create. Pages omit it, submitted values are ignored, and updates retain the stored assignment.

[`Hidden::fill_on_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.fill_on_create)

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, Hidden};
# use crate::models::{Order, ShippingMethod};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The counter's form takes orders that the customer collects.
Hidden::new(Order::shipping_method).default(ShippingMethod::Pickup)
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default_with)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn an_order_records_who_took_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let input = FormData::new()
        .set(Order::number, "10500")
        .set(Order::customer_id, customer.id)
        .set(Order::total, Decimal::from(120))
        .set(Order::shipping_country, "Canada")
        .set(Order::placed_at, Timestamp::now())
        .set(Order::user_id, admin.id);

    app.halogen()
        .store::<OrderResource>(input)
        .acting_as(&staff)
        .await
        .assert_redirect_contains("/edit");
    let order = Order::first_where(Order::number.eq("10500"))
        .await?
        .expect("the order is created");
    assert_eq!(order.user_id, Some(staff.id));
    Ok(())
}
```

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
