---
title: Hidden
description: A field that writes a value no page shows, sent by the browser or set by the server for the user who creates the record.
type: reference
related:
  - forms/field-basics
  - forms/field-authorization
  - forms/file-upload
  - resources/lifecycle-hooks
  - testing/forms
prerequisites:
  - forms
  - core-concepts/writes
filament: Hidden
---

`Hidden` carries a value without a visible control; `Hidden::fill_on_create` assigns a value entirely on the server.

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

This form attributes an order to the user creating it. The request cannot choose `user_id`, and updates preserve the recorded user.

**Binds to:** serializable columns whose values a form can write.

## Options

| Method | Takes | Does |
|---|---|---|
| [`Hidden::new`](#hiddennew) | a column | A hidden input the browser sends |
| [`Hidden::fill_on_create`](#hiddenfill_on_create) | a column, `Fn(&User) -> value` | A value the server sets on create |
| [`default`](#default) | a value | The value a create writes |
| [`default_using`](#default_using) | `Fn(&User) -> value` | The value a create page starts with, per user |

[Field options](field-basics.md) such as expressions and rules apply to hidden inputs. Labels and helper text have no visible control to accompany.

## Hidden::new

Creates an input whose value travels through the browser. Edit forms start with the record's value; create forms use the default, if supplied. Treat its submitted value as user input.

```rust,standalone_crate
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

In this upload form, [`store_file_names_in`](file-upload.md#store_file_names_in) supplies the saved manual name. It overrides the value carried by the hidden input.

[`Hidden::new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.new)

## Hidden::fill_on_create

Computes a column value from the panel user when a create request runs. The closure's result converts to the column's input type, so an `i64` user key can fill `Option<i64>`.

Halogen omits this field from every page and ignores submitted values for it. The assignment satisfies the boot check for a required column. A closure expecting a different user type causes a server error on create.

A separate read-only field can display the assignment on Edit and View. Hide that field on Create, for example with `Select::relationship(Order::user_id, User::name).hidden_on(Operation::Create).read_only()`, and register a resource for the related users. Checks involving submitted values and the user belong in the resource's [`rules`](../resources/authorization.md).

[`Hidden::fill_on_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.fill_on_create)

## Values

### `default`

Sets the hidden input's create value and supplies it when the request omits the field. A value the column cannot decode stops boot with "the default of the `shipping_method` hidden field isn't a value of its column".

```rust,standalone_crate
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

### `default_using`

Computes the create default when the page opens. The browser receives this value and can change it. Use `fill_on_create` for assignments the user must not control. An invalid result causes a server error when the page opens.

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default_using)

## Testing

Create an order while submitting a different user key, then verify that the server assigned the acting user's key. [Test forms](../testing/forms.md) covers the request helpers.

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

- Reference: [Field basics](field-basics.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
- Reference: [`FileUpload`](file-upload.md), whose file names a hidden field carries
- Testing: [Test forms](../testing/forms.md)
- [`Hidden` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html)
