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

`ColorColumn` shows a swatch with its CSS color value so users can read or copy the exact color.

## Usage

In `ProductResource::table`, put `Product::colors` beside the searchable name. The **Comes in** column lets users copy the whole list and wraps the swatches to fit the cell.

::include[../../../rust/examples/shop/docs/tables-columns/src/color_column.rs#tables/color-column/1]{meta='title="src/admin/resources/products.rs" preview="A list of products, each name beside swatches of the colors it comes in."'}

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>` and their `Option` forms.

**Compiles only on:** values satisfying `Colors`. A stock count can't supply color text.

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
| [Clipboard copying](#copyable) | `copyable` | None | Copies the cell's color values. |
| [Wrapping](#wrap) | `wrap` | None | Lets swatches continue on another line. |
| [Sorting](#sortable) | `sortable` | None | Orders rows by stored value. |
| [Search](#searchable) | `searchable` | None | Matches a single text value. |

For labels and widths, see [Column basics](column-basics.md).

## Look

### Clipboard copying [#copyable]

`ColorColumn::copyable` adds a button named with **Copy** and the column label. A list copies as comma-separated values. On success the control announces **Copied to the clipboard**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.copyable)

### Wrapping [#wrap]

Use `wrap()` on a list when all the swatches might exceed the cell width. They continue on the next line and the copy button still includes every value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.wrap)

## Sorting and search

### Sorting [#sortable]

`sortable()` lets the user order records by the stored column through the header or **Sort by**. See [Sort a table](sort.md).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ColorColumn.html#method.sortable)

### Search [#searchable]

`searchable()` requires `String` or `Option<String>`. You can [search](search.md) a single category color. The products example stores a JSON list, so adding search to **Comes in** gives this error.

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

The [list test](../testing/tables.md) creates a product with two hex values in `laravel::db::Json`. It expects the first returned record's `colors` to contain both strings in order. The browser draws the swatches from those strings.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/color_column.rs#tables/color-column/4]{meta='title="tests/products.rs"'}

When other products share the list, narrow the query to the fixture before asserting on row zero.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
