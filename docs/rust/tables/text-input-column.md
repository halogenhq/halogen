---
title: TextInputColumn
description: Edit text, numbers, decimals and IP addresses from a single-line input in each table row.
type: reference
related:
  - tables/editable-cells
  - forms/text-input
  - forms/validation
  - testing/tables
prerequisites:
  - tables
filament: TextInputColumn
---

`TextInputColumn` edits a record value through a single-line table input.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A list of products with a stock input in each row, followed by units."}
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

An admin can correct stock counts after checking the shelves. Changed text saves on blur or Enter; Escape restores the record value. Invalid input, such as a negative count rejected by `min_value(0)`, displays an error beneath the control.

Integer and float columns use browser number inputs. Decimal columns use text inputs with a decimal keyboard to preserve their digits. Clearing a nullable input sends `NULL`.

[Edit records in the table](editable-cells.md) explains shared authorization, form validation and conflict handling.

**Binds to:** `String`, integers, `f32`, `f64`, `Decimal`, `IpAddr`, `Ipv4Addr`, `Ipv6Addr`, or nullable forms. IP inputs must match their address type.

**Compiles only on:** supported input types. `email` requires text and `step` requires numbers.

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

The form must include a same-named field writable on edit, or boot fails:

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

`TextInputColumn` also accepts the shared [column options](column-basics.md). Its header supplies the input's accessible name.

## Kinds of input

### `email`

Uses a browser email input and email keyboard. The matching form field's `email` rule supplies server validation. This requires text.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Customer::email).email();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.email)

### `input_mode`

Requests a keyboard through `InputMode`, such as `Tel`, `Numeric`, `Decimal` or `Url`.

```rust,standalone_crate {preview="A Phone column of inputs, one holding +1 415 555 0142 and the other empty with No phone as its placeholder."}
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

Sets the step for number-input arrows, using the column's numeric type. Decimal columns accept `f64` steps but do not apply them because their inputs use text.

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

Displays text while the input is empty.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.placeholder)

### `prefix`

Displays text before the input, such as a currency sign. It is separate from the saved value.

```rust,standalone_crate {preview="A Price column of inputs with a $ prefix, holding 249.00 and 129.00."}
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

Displays text after the input, such as a unit, without including it in the value.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix)

### `prefix_icon`

Places an icon at the start of the input group, after any prefix text.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon)

### `suffix_icon`

Places an icon at the end of the input group, before any suffix text.

```rust,standalone_crate {preview="An Email column of inputs holding both customers' addresses, each ending in a gray mail icon."}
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

Sets the prefix icon's panel [color](../panels/colors.md).

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon_color)

### `suffix_icon_color`

Sets the suffix icon's color.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon_color)

## Writing

### `without_optimistic`

Waits for the server save before displaying the committed value.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.without_optimistic)

## Sorting and search

### `sortable`

Enables sorting by the stored value. [Sort a table](sort.md) covers sort levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.sortable)

### `searchable`

Includes the value in global search when its type is `String` or `Option<String>`.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.searchable)

## Testing

Use `update_column` to submit input. Rule violations return validation errors and preserve the stored value. [Test tables](../testing/tables.md) covers version arguments.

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

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`TextInput`](../forms/text-input.md), the field the column writes through
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test tables](../testing/tables.md)
- [`TextInputColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html)
