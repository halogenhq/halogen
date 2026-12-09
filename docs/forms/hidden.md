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

`Hidden` is a field that writes a value without showing it. `Hidden::fill_on_create` writes a value that the server sets for the user who creates the record, which no page shows or sends.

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

When a member of the team creates an order, the server writes their key to `user_id`, whatever the request holds for it. No page shows the field or sends it, and an update leaves the column as it is.

**Binds to:** any column that a form writes.

## Options

| Method | Takes | Does |
|---|---|---|
| [`Hidden::new`](#hiddennew) | a column | A hidden input the browser sends |
| [`Hidden::fill_on_create`](#hiddenfill_on_create) | a column, `Fn(&User) -> value` | A value the server sets on create |
| [`default`](#default) | a value | The value a create writes |
| [`default_with`](#default_with) | `Fn(&User) -> value` | The value a create page starts with, per user |

`Hidden` takes the [field options](field-basics.md) that apply without a visible input, such as `hidden_on`, `visible_when` and the rules; a label or helper text has nowhere to show.

## Hidden::new

A hidden input: the edit page holds the record's own value and writes it back, and the create page holds the field's default, if it has one. The value comes from the browser like any other input's, so a user can change it; it suits a value that the page fills in, not one the user must not choose.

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

Here the save writes the manual's original file name into `manual_name` from the upload, whatever the hidden input holds, so the field carries the column through the form without letting the user set it. [`store_file_names_in`](file-upload.md#store_file_names_in) explains it.

[`Hidden::new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.new)

## Hidden::fill_on_create

Sets the column on create to what the closure returns for the user who creates the record. The closure takes the panel's user type, and its value goes into the column, so `user.id` fills an `Option<i64>` column with `Some(id)`.

- No page shows or sends the field: a create writes the closure's value whatever its input holds, and an update leaves the column alone.
- It counts as the default of a column that the model requires, so the panel's boot check is satisfied without a visible field.
- A closure over another user type than the panel's is a server error when a create runs.

To show the value on the edit and View pages, add another field of the same column, hidden on the create page and read-only, such as `Select::relationship(Order::user_id, User::name).hidden_on(Operation::Create).read_only()` once the panel has a resource of the team. A check that depends on both the user and the submitted values belongs in the resource's [`rules`](../resources/authorization.md).

[`Hidden::fill_on_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.fill_on_create)

## Values

### `default`

The value the create page's hidden input holds, which a create also writes when its input leaves the field out. A default the column can't hold stops the panel's boot with "the default of the `shipping_method` hidden field isn't a value of its column".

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

### `default_with`

Works the create page's value out when the page opens, from the user who opens it. The browser still sends it back, so the user can change it; for a value they must not choose, write `fill_on_create`. A value the column can't hold is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Hidden.html#method.default_with)

## Testing

Create a record with `FormData` and read back the column that no page sends. A value the request holds for it changes nothing. [Test forms](../testing/forms.md) covers the helpers.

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
