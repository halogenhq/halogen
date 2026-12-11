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

`ColorColumn` displays CSS color values as swatches paired with readable text.

## Usage

Show a product’s stored color list without requiring users to distinguish colors by sight alone.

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

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>` and nullable equivalents. List wrapping requires a list; table search requires scalar text.

**Compiles only on:** the `Colors` value bound. Scalar search additionally requires the text-search bound.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clipboard copying](#copyable) | `copyable` | — | Adds a button that copies the colors. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list's swatches onto more lines. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [Search](#searchable) | `searchable` | — | Adds the column to the table's search. |

Also use the shared [column options](column-basics.md).

## Look

### Clipboard copying [#copyable]

Call `copyable()` to add a button named from Copy and the column label. Lists copy comma-separated values. Success announces **Copied to the clipboard**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.copyable)

### Wrapping [#wrap]

Call `wrap()` to let the list continue on additional lines when the available width is narrow. The original values remain complete.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.wrap)

## Sorting and search

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.sortable)

### Search [#searchable]

Calling `searchable()` includes a text value in table search. Column-level text search requires `String` or `Option<String>`. Lists do not become searchable JSON contents. [Search a table](search.md) covers matching and indexed modes.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.searchable)

## Testing

Compare stored color text in the records prop. Swatch rendering does not change that value. [Test tables](../testing/tables.md) covers list helpers.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
