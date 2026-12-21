---
title: ColorColumn
description: Display CSS colors as labelled swatches, with optional clipboard copying and wrapping.
type: reference
related:
  - tables/column-basics
  - forms/color-picker
  - infolists/icon-entry
  - testing/tables
prerequisites:
  - tables
filament: ColorColumn
---

`ColorColumn` shows a swatch with its CSS color value, so users read or copy the exact color without telling colors apart by sight.

## Usage

In the products' `Table`, put `&p.Colors` beside the searchable name. The **Comes in** column lets users copy the whole list, and wraps the swatches to fit the cell.

::include[../../../go/examples/shop/docs/tables/color-column/admin/products.go#tables/color-column/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, a list of them such as a `db.JSON[[]string]`, and a pointer to either for a nullable column.

**Checked at boot:** the field's type, `Wrap` on a field that holds one color, and `Searchable` on a list.

<details>
<summary>A <code>ColorColumn</code> on a number</summary>

`laravel.New` returns, for Shop's products with a `ColorColumn` over their stock, an `int`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the stock column shows CSS colors, which its column, whose type is int, doesn't hold: use a string column, or a list of them
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clipboard copying](#copyable) | `Copyable` | None | Copies the cell's color values. |
| [Wrapping](#wrap) | `Wrap` | None | Lets a list's swatches continue on another line. |
| [Sorting](#sortable) | `Sortable` | None | Orders the rows by the stored value. |
| [Search](#searchable) | `Searchable` | None | Matches a single text value. |

`Label` names the column. The setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## Look

### Clipboard copying [#copyable]

`Copyable` adds a button named with **Copy** and the column's label. A list copies as comma-separated values, and the button announces **Copied to the clipboard**.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Copyable)

### Wrapping [#wrap]

`Wrap` lets a list's swatches continue on the next line when they exceed the cell's width, and the copy button still copies every value. `Wrap` on a field that holds one color fails the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Wrap)

## Sorting and search

### Sorting [#sortable]

`Sortable` lets the header and **Sort by** order the list by the stored column. [Sort a table](sort.md) covers the sort's levels.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Sortable)

### Search [#searchable]

`Searchable` adds a text column, such as a category's single color, to the [table's search](search.md), which matches text with `LIKE`. The products' sample stores a JSON list, which the search doesn't look inside, so `Searchable` on **Comes in** fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the colors column holds a list, which the search, matching text with LIKE, can't look in: leave Searchable off
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Searchable)

## Testing

Compare the stored colors in the list's `records` prop, from which the browser draws the swatches. Shop's products' list shows their colors as the Usage sample does, and the test searches for its product to keep it on the first page.

::include[../../../go/examples/shop/docs/tables/color-column/tests/products_test.go#tables/color-column/4]{meta='title="tests/products_test.go"'}

[Test tables](../testing/tables.md) covers the list's other assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [ColorEntry](../../infolists/icon-entry.md#color-entry)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test tables](../testing/tables.md)
