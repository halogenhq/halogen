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

Show the colors a product comes in without asking users to tell colors apart by sight alone:

::include[../../../go/examples/shop/docs/tables/color-column/admin/products.go#tables/color-column/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, a list of them such as a `db.JSON[[]string]`, and a pointer to either for a nullable column. Wrapping needs a list, and the search needs text.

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
| [Clipboard copying](#copyable) | `Copyable` | — | Adds a button that copies the colors. |
| [Wrapping](#wrap) | `Wrap` | — | Wraps a list's swatches onto more lines. |
| [Sorting](#sortable) | `Sortable` | — | Lets users sort by the column. |
| [Search](#searchable) | `Searchable` | — | Adds the column to the table's search. |

`Label` names the column; the setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## Look

### Clipboard copying [#copyable]

`Copyable` adds a button named from **Copy** and the column's label. A list copies as comma-separated values, and the panel announces **Copied to the clipboard**.

[`ColorColumn.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Copyable)

### Wrapping [#wrap]

`Wrap` lets a list's swatches continue on more lines where the cell is narrow. The values stay complete.

[`ColorColumn.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Wrap)

## Sorting and search

### Sorting [#sortable]

`Sortable` lets the header and the **Sort by** menu sort the list by the stored value. The server takes only the sorts that the table declares.

[`Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Sortable)

### Search [#searchable]

`Searchable` adds a text column to the table's search, which matches text with `LIKE`. A list isn't text, and the search doesn't look inside its JSON, so `Searchable` on a list stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the colors column holds a list, which the search, matching text with LIKE, can't look in: leave Searchable off
```

[`Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ColorColumn.Searchable)

## Testing

Compare the stored colors in the list's `records` prop. The swatches don't change that value. Shop's products list shows their colors as the Usage sample does, and the test searches for its product to keep it on the first page:

::include[../../../go/examples/shop/docs/tables/color-column/tests/products_test.go#tables/color-column/4]{meta='title="tests/products_test.go"'}

## See also

- Reference: [ColorEntry](../infolists/color-entry.md)
- Reference: [ImageColumn](image-column.md)
- How-to: [Add tabs to a list](tabs.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
