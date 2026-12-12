---
title: ColorEntry
description: Display CSS colors as labeled swatches, with copying and wrapping for lists.
type: reference
related:
  - infolists/entry-basics
  - tables/color-column
  - forms/color-picker
  - testing/resources
prerequisites:
  - infolists
filament: ColorEntry
---

`ColorEntry` displays stored CSS colors as swatches with their text values.

## Usage

Present the colors a product comes in as read-only facts. A value that isn't a valid CSS color keeps its text even when no swatch can be drawn:

::include[../../../go/examples/shop/docs/infolists/color-entry/admin/products.go#infolists/color-entry/1]{meta='title="admin/products.go"'}

`Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** a `string` field, a list of them such as a `db.JSON[[]string]`, and a pointer to either for a nullable column. Wrapping needs a list.

**Checked at boot:** the field's type, and `Wrap` on a field that holds one color.

<details>
<summary>A <code>ColorEntry</code> on a number column</summary>

`laravel.New` returns, for Shop's products with a `ColorEntry` over their stock, an `int`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the stock entry shows CSS colors, which its column, whose type is int, doesn't hold: use a string column, or a list of them
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clipboard copying](#copyable) | `Copyable` | — | Adds a copy button. |
| [Wrapping](#wrap) | `Wrap` | — | Wraps a list of swatches. |

`Label`, `Placeholder` and the other setters that every entry shares are in the [entries package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/entries).

## Swatches

### Clipboard copying [#copyable]

`Copyable` adds a button that copies the colors. A list copies as comma-separated text, and its swatches keep their readable values beside them.

[`ColorEntry.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ColorEntry.Copyable)

### Wrapping [#wrap]

`Wrap` lets a list of swatches continue on more lines where the entry is narrow. The values stay complete.

[`ColorEntry.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ColorEntry.Wrap)

## Testing

Compare the stored colors with `AssertInfolistEntryState`, which reads the text apart from the swatches that draw it:

::include[../../../go/examples/shop/docs/infolists/color-entry/tests/products_test.go#infolists/color-entry/4]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [ColorColumn](../tables/color-column.md)
- Reference: [IconEntry](icon-entry.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
