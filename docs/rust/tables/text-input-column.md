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

`TextInputColumn` edits a stored scalar value through an input in each row.

## Usage

Keep the table input and same-named form field together so validation and write authorization agree.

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

**Binds to:** Supported text, numbers, decimals and IP addresses, including nullable forms. `email` and `searchable` require text; `step` requires a number.

**Compiles only on:** the field's `TextInputValue` types. Text search and email input require text; numeric steps require numeric values.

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

```text
ProductResource's TextInputColumn `stock` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email input](#email) | `email` | — | Asks for an email address. |
| [Keyboard mode](#input_mode) | `input_mode` | `InputMode` | Picks a phone's keyboard. |
| [Number step](#step) | `step` | the column's number | Sets the interval of a number input's arrows. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | The text while the input is empty. |
| [Prefix](#prefix) | `prefix` | `impl Into<String>` | Text before or after the input. |
| [Suffix](#suffix) | `suffix` | `impl Into<String>` | Text before or after the input. |
| [Prefix icon](#prefix_icon) | `prefix_icon` | `Icon` | An icon before or after the input. |
| [Suffix icon](#suffix_icon) | `suffix_icon` | `Icon` | An icon before or after the input. |
| [Prefix icon color](#prefix_icon_color) | `prefix_icon_color` | `Color` | Colors those icons. |
| [Suffix icon color](#suffix_icon_color) | `suffix_icon_color` | `Color` | Colors those icons. |
| [Save before display](#without_optimistic) | `without_optimistic` | — | Shows the value only once the server saved. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Disables the input of the records it holds for, and refuses their writes. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [Search](#searchable) | `searchable` | — | Adds the column to the table's search. |

Also use the shared [column options](column-basics.md).

## Kinds of input

### Email input [#email]

Call `email()` on text to request an email input. Keep the `email` validation rule on the matching form field; browser input hints don't replace server validation.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Customer::email).email();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.email)

### Keyboard mode [#input_mode]

Choose an `InputMode` to request the appropriate keyboard, such as `Tel` for phone numbers. The matching form field still determines validation.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.input_mode)

### Number step [#step]

Set a typed numeric step for the input's increment controls. The argument follows the number column's type, including decimal steps.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Product::stock).step(10);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.step)

## Look

### Empty value text [#placeholder]

Set the input's hint while it is empty. The hint doesn't submit a default or replace server validation.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.placeholder)

### Prefix

Set visible text before the editable input, such as a currency sign. The prefix isn't part of the submitted value.

```rust,standalone_crate {preview="A Price column of inputs with a $ prefix, holding 249.00 and 129.00."}
# use app::models::Product;
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Product::price)
    .prefix("$")
    .width("9rem");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix)

### Suffix

Set visible text after the editable input, such as a stock unit. The suffix isn't part of the submitted value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix)

### Prefix icon [#prefix_icon]

Place an icon between the input's prefix and its editable text.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon)

### Suffix icon [#suffix_icon]

Place an icon between the editable text and the suffix.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon)

### Prefix icon color [#prefix_icon_color]

Choose a panel color for the prefix icon. This doesn't color the typed value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon_color)

### Suffix icon color [#suffix_icon_color]

Choose a panel color for the suffix icon. This doesn't color the typed value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon_color)

## Writing

### Save before display [#without_optimistic]

Call `without_optimistic()` to keep the saved value visible until the server accepts the write. The default displays the pending choice and restores the saved value after failure. Both paths use the form field's validation and the record's update policy.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Call `disabled_with` to disable the input of each record that the closure holds for. The cell shows the record's value in a disabled input, and the server refuses a write of that cell with `403`, as it checks the closure again on the record the write reaches. Here an archived product keeps its last stock count:

```rust,standalone_crate
# use app::models::{Product, ProductStatus};
# use halogen::table::TextInputColumn;
# fn main() {
TextInputColumn::new(Product::stock)
    .disabled_with(|product: &Product| product.status == ProductStatus::Archived);
# }
```

[Edit records in the table](editable-cells.md#where-cells-stay-read-only) lists the other places where a cell stays read-only.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.sortable)

### Search [#searchable]

Calling `searchable()` includes a text value in table search. Column-level text search requires `String` or `Option<String>`. Lists don't become searchable JSON contents. [Search a table](search.md) covers matching and indexed modes.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.searchable)

## Testing

Send `update_column` through the matching form field and check its saved value. Include denied, invalid and stale requests to verify that failures write nothing. [Test tables](../testing/tables.md) covers row versions and cell requests.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
