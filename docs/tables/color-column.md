---
title: ColorColumn
description: Display CSS colors as labelled swatches, with optional clipboard copying and wrapping.
type: reference
related:
  - tables/column-basics
  - forms/color-picker
  - infolists/color-entry
  - testing/tables
prerequisites:
  - tables
filament: ColorColumn
---

`ColorColumn` displays CSS color strings as swatches with their text values.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A list of products, each name beside swatches of the colors it comes in."}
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

Product colors appear beside monospace text, so users can distinguish values without relying on color perception. Empty values display a dash. Invalid CSS colors leave the swatch blank while retaining the text; valid colors are applied through the element's style.

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>`, or nullable forms.

**Compiles only on:** those text and text-list types.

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

`ColorColumn` also accepts the shared [column options](column-basics.md).

## Look

### `copyable`

Adds a button that copies the color text. Lists copy as comma-separated values. The button's accessible name combines **Copy** and the column label, and a successful copy confirms "Copied to the clipboard".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.copyable)

### `wrap`

Allows list swatches to occupy additional lines when the cell is narrow. This requires a list value.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.wrap)

## Sorting and search

### `sortable`

Sorts by the stored value. [Sort a table](sort.md) explains sort levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.sortable)

### `searchable`

Includes a `String` or `Option<String>` color in global search, for example to find `#1f2937`. A list cannot use this method because text search does not inspect its JSON items. [Search a table](search.md) describes matching.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.searchable)

## Testing

Check color values directly in the records prop; the server sends their stored text. [Test tables](../testing/tables.md) describes response assertions.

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

## See also

- Reference: [`ColorPicker`](../forms/color-picker.md), the field that writes a color
- Reference: [`ColorEntry`](../infolists/color-entry.md), the same swatches on a View page
- Reference: [Column basics](column-basics.md)
- Testing: [Test tables](../testing/tables.md)
- [`ColorColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html)
