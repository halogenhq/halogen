---
title: TextInputColumn
description: An editable table column that shows text or a number as an input, which writes the record when the user leaves it or presses Enter.
type: reference
related:
  - tables/editable-cells
  - forms/text-input
  - forms/validation
  - testing/tables
prerequisites:
  - tables
filament: TextInputColumn
preview: A list of products with a stock input in each row, followed by units.
---

`TextInputColumn` is an editable table column: it shows text, a number, a `Decimal` or an IP address as a one-line input in each row, and writes the record when the user changes it.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TextInputColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextInputColumn::new(Product::stock)
                .suffix("units")
                .width("8rem"),
        ))
    }
}
# fn main() {}
```

After a count of the shelves, an admin corrects each product's stock in its row. The input writes when the user leaves it or presses Enter, if the text changed, and Escape puts the record's value back. The write goes through the form's field of the same column, as the edit page's save of that one field, so the field's rules check the value: a stock of `-3` breaks `min_value(0)`, and its error shows under the input while the record keeps its count. The policy's `update`, the field's `editable_by`, the save's hooks and events, and the row's version apply too, and the toast "Product saved" confirms a write that passes.

An integer or float column asks the browser for a number, and a `Decimal` column opens a phone's decimal keyboard. An empty input writes `NULL` on a nullable column.

[Edit records in the table](editable-cells.md) explains the write, its errors and its conflicts for every editable column.

**Binds to:** `String`, any integer, `f32`, `f64`, `Decimal`, `IpAddr`, `Ipv4Addr`, `Ipv6Addr`, or an `Option` of one. An IP address column requires an address of its kind.

**Compiles only on those columns,** and each option only where it fits: `email` on text, `step` on a number.

<details>
<summary><code>email()</code> on a number column</summary>

```text
error[E0277]: a text field can't edit a column of type `i32`
  --> src/admin/resources/products.rs:16:61
   |
16 |         table.columns((TextInputColumn::new(Product::stock).email(),))
   |                                                             ^^^^^ this column isn't text
   |
   = help: the trait `halogen::Text` is not implemented for `i32`
   = note: text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`
```

</details>

**Fails at boot without its field.** The form must have a field of the column's name that its edit page writes, or the panel refuses to boot with:

```text
ProductResource's TextInputColumn `stock` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`email`](#email) | | Asks for an email address |
| [`input_mode`](#input_mode) | `InputMode` | Picks a phone's keyboard |
| [`step`](#step) | the column's number | Sets the interval of a number input's arrows |
| [`placeholder`](#placeholder) | `impl Into<String>` | The text while the input is empty |
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text before or after the input |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon before or after the input |
| [`prefix_icon_color`](#prefix_icon_color), [`suffix_icon_color`](#suffix_icon_color) | `Color` | Colors those icons |
| [`without_optimistic`](#without_optimistic) | | Shows the value only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`searchable`](#searchable) | | Adds the column to the table's search |

`TextInputColumn` also takes every [column option](column-basics.md). Screen readers name each input by the column's header.

## Kinds of input

### `email`

Asks the browser for an email address and opens a phone's email keyboard. The form field's `email` rule checks the address on the server. Only on a text column.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Customer::email).email();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.email)

### `input_mode`

Opens a phone's keyboard of one kind: `InputMode::Tel` for a phone number, `Numeric` for digits, `Decimal` for digits and a separator, or `Url`.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::schema::InputMode;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Customer::phone)
    .input_mode(InputMode::Tel)
    .placeholder("No phone");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.input_mode)

### `step`

Sets the interval that a number input's arrows step by, in the column's own number type. Only on a number column. A `Decimal` column takes it as an `f64` and ignores it: its input is text, so that its digits reach the server exactly, and it has no arrows to step.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Product::stock).step(10);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.step)

## Look

### `placeholder`

The text that the input shows while it is empty, such as "No phone". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.placeholder)

### `prefix`

Text before the input, such as a currency's sign. It isn't part of the value.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Product::price)
    .prefix("$")
    .width("9rem");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix)

### `suffix`

Text after the input, such as a unit. It isn't part of the value. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix)

### `prefix_icon`

An icon before the input, after the prefix. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon)

### `suffix_icon`

An icon after the input, before the suffix.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::TextInputColumn;
# use halogen::{Color, Icon};
# fn main() {
TextInputColumn::new(Customer::email)
    .email()
    .suffix_icon(Icon::Mail)
    .suffix_icon_color(Color::Gray);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon)

### `prefix_icon_color`

Colors the prefix icon with one of the panel's [colors](../panels/colors.md). [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon_color)

### `suffix_icon_color`

Colors the suffix icon. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon_color)

## Writing

### `without_optimistic`

Shows the typed value only once the server has saved the record, rather than at once. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.without_optimistic)

## Sorting and search

### `sortable`

Lets users sort the list by the column. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.sortable)

### `searchable`

Adds the column to the table's search. Only on a `String` or `Option<String>` column. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.searchable)

## Testing

`update_column` sends the write that leaving the input sends. A value that breaks the field's rules is a validation error on the column, and the record keeps its value:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_stock_count_is_never_negative(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() { stock: 12 }).await?;

    app.halogen()
        .update_column::<ProductResource, _>(&product.slug, Product::stock, -3)
        .acting_as(&admin)
        .from("/admin/products")
        .await
        .assert_invalid(&["stock"]);
    assert_eq!(Product::find_or_fail(product.id).await?.stock, 12);
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the versions a write sends.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`TextInput`](../forms/text-input.md), the field the column writes through
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test tables](../testing/tables.md)
- [`TextInputColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html)
