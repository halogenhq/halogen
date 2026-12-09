---
title: ColorColumn
description: A table column that shows a CSS color, or a list of them, as swatches beside the colors' text.
type: reference
related:
  - tables/column-basics
  - forms/color-picker
  - infolists/color-entry
  - testing/tables
prerequisites:
  - tables
filament: ColorColumn
preview: A list of products, each name beside swatches of the colors it comes in.
---

`ColorColumn` is a table column that shows a CSS color, such as `#1f2937`, as a small swatch beside the color's text, or a swatch for each color of a list.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{ColorColumn, Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            ColorColumn::new(Product::colors)
                .label("Comes in")
                .copyable()
                .wrap(),
        ))
    }
}
# fn main() {}
```

Each product shows a swatch for every color it comes in, with the color's text in the panel's monospace font beside it, so a user who can't tell two swatches apart reads the difference. A product without colors shows a dash. The swatch's color is set through the element's style, which the panel's strict Content Security Policy allows, and a value that isn't a CSS color leaves its swatch blank.

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>`, or an `Option` of one, holding CSS colors.

**Compiles only on those columns.**

<details>
<summary>A <code>ColorColumn</code> on a number</summary>

```text
error[E0277]: a color column or entry can't show a column of type `i32`
  --> src/admin/resources/products.rs:16:24
   |
16 |         table.columns((ColorColumn::new(Product::stock),))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column doesn't hold colors as text
   |
   = help: the trait `halogen::table::Colors` is not implemented for `i32`
   = note: `ColorColumn::new` and `ColorEntry::new` take a `String` or `Json<Vec<String>>` column, or an `Option` of one, holding CSS colors such as `#2563eb`
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`copyable`](#copyable) | | Adds a button that copies the colors |
| [`wrap`](#wrap) | | Wraps a list's swatches onto more lines |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`searchable`](#searchable) | | Adds the column to the table's search |

`ColorColumn` also takes every [column option](column-basics.md).

## Look

### `copyable`

Adds a button after the swatches that copies the colors to the clipboard, separated by commas for a list, and confirms with "Copied to the clipboard". Screen readers name the button "Copy" followed by the column's label. A designer who matches the store's banners to a product copies its colors from the list this way. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.copyable)

### `wrap`

Wraps a list's swatches onto more lines when the column is narrower than they are, rather than keeping them on one. Only on a list column. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.wrap)

## Sorting and search

### `sortable`

Lets users sort the list by the column's stored text. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.sortable)

### `searchable`

Adds the column to the table's search, so typing `#1f2937` finds the records of that color. Only on a `String` or `Option<String>` column: a list of colors is JSON, which the search doesn't look in.

<details>
<summary><code>searchable()</code> on a list of colors</summary>

```text
error[E0277]: a search can't look in a column of type `std::option::Option<laravel::db::Json<Vec<std::string::String>>>`
  --> src/admin/resources/products.rs:16:58
   |
16 |         table.columns((ColorColumn::new(Product::colors).searchable(),))
   |                                                          ^^^^^^^^^^ this column isn't text
   |
   = help: the trait `Searchable` is not implemented for `std::option::Option<laravel::db::Json<Vec<std::string::String>>>`
   = note: search matches text with `LIKE`, so only `String` and `Option<String>` columns are searchable
```

</details>

[Search a table](search.md) covers how the search runs. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.searchable)

## Testing

The list's records carry the colors as their column holds them, which a test reads from the page's props:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_shows_the_colors_a_product_comes_in(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let colors = Json(vec!["#1f2937".to_owned(), "#f5f5f4".to_owned()]);
    create!(Product::factory() { colors: Some(colors) }).await?;

    app.halogen()
        .index::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("records.data.0.colors", json!(["#1f2937", "#f5f5f4"]));
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the list's other props.

## See also

- Reference: [`ColorPicker`](../forms/color-picker.md), the field that writes a color
- Reference: [`ColorEntry`](../infolists/color-entry.md), the same swatches on a View page
- Reference: [Column basics](column-basics.md)
- Testing: [Test tables](../testing/tables.md)
- [`ColorColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html)
