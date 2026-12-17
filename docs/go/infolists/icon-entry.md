---
title: IconEntry
description: Display values as labeled icons, including boolean checks and crosses or lists of icons.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - panels/icons
  - testing/resources
prerequisites:
  - infolists
filament: IconEntry
---

`IconEntry` displays a value as an icon with an accessible label.

## Usage

Show a status or a yes-or-no fact as an icon, and keep its meaning for readers who can't see the icon:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/1]{meta='title="admin/products.go"'}

`table.ValueIcon`, `table.ValueColor` and `table.ValueLabel` pair a value with its icon, color and words. Shop builds the pairs from each status's `Icon`, `Color` and `Label` methods. `Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** a value that maps to icons, and a list of values such as a `db.JSON[[]T]`. The boolean setters need a `bool` field.

**Checked at boot:** `Boolean`, and the setters that make the entry boolean, on a field that isn't a `bool`.

<details>
<summary><code>Boolean</code> on an enum column</summary>

`laravel.New` returns, for Shop's products with a boolean `IconEntry` over their status, a `models.ProductStatus`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the status entry, whose type is models.ProductStatus, shows yes or no, which only a bool column holds
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Boolean display](#boolean) | `Boolean` | None | Uses check and cross icons. |
| [True icon](#true_icon) | `TrueIcon` | `schema.Icon` | Replaces the check. |
| [False icon](#false_icon) | `FalseIcon` | `schema.Icon` | Replaces the cross. |
| [True color](#true_color) | `TrueColor` | `schema.Color` | Chooses a tone for true. |
| [False color](#false_color) | `FalseColor` | `schema.Color` | Chooses a tone for false. |
| [Value icons](#icons) | `Icons` | `schema.ValueIcon` pairs | Maps values to icons. |
| [Value colors](#colors) | `Colors` | `schema.ValueColor` pairs | Maps values to colors. |
| [Value labels](#labels) | `Labels` | `i18n.ValueLabel` pairs | Names the icons. |
| [Icon without visible text](#icon_only) | `IconOnly` | None | Moves labels into tooltips. |
| [Size](#size) | `Size` | `schema.IconSize` | Sets the icon's size. |
| [Wrapping](#wrap) | `Wrap` | None | Wraps a list of icons. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the placement that every entry shares.

## Booleans

### Boolean display [#boolean]

`Boolean` shows true as a check in the success color and false as a cross in the danger color. Their accessible names, **Yes** and **No**, keep the meaning without relying on color:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/4]{meta='title="admin/products.go"'}

[`IconEntry.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Boolean)

### True icon [#true_icon]

`TrueIcon` replaces the check of true, and makes the entry boolean:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/5]{meta='title="admin/products.go"'}

[`IconEntry.TrueIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.TrueIcon)

### False icon [#false_icon]

`FalseIcon` replaces the cross of false, and makes the entry boolean.

[`IconEntry.FalseIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.FalseIcon)

### True color [#true_color]

`TrueColor` replaces the success color of true, and makes the entry boolean:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/6]{meta='title="admin/products.go"'}

[`IconEntry.TrueColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.TrueColor)

### False color [#false_color]

`FalseColor` replaces the danger color of false, and makes the entry boolean. In a customer's addresses, every address but the primary one shows a gray cross:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/7]{meta='title="admin/customers.go"'}

[`IconEntry.FalseColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.FalseColor)

## Icons for values

### Value icons [#icons]

`Icons` maps values to icons. Set `Labels` beside it, so readers can tell what each icon stands for. A value without an icon shows none.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/orders.go#infolists/icon-entry/8]{meta='title="admin/orders.go"'}

[`IconEntry.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Icons)

### Value colors [#colors]

`Colors` maps values to colors, each pair from `table.ValueColor`. The value is the field's own, such as a `models.OrderStatus`.

[`IconEntry.Colors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Colors)

### Value labels [#labels]

`Labels` maps values to the words that name them, each pair from `table.ValueLabel` with words or an `i18n.Label`, which each request reads in its own language. A value without words shows its own.

[`IconEntry.Labels` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Labels)

## Look

### Icon without visible text [#icon_only]

`IconOnly` hides the words beside an icon. They show on hover and focus, and still name the icon to assistive technology:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/9]{meta='title="admin/products.go"'}

[`IconEntry.IconOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.IconOnly)

### Size

`Size` takes a `schema.IconSize`, from `schema.IconSizeXS` to `schema.IconSize2XL`. The renderer draws icons at 20 pixels by default, and the value's words stay available:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/10]{meta='title="admin/products.go"'}

[`IconEntry.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Size)

### Wrapping [#wrap]

`Wrap` lets a list of icons continue on more lines where the entry is narrow:

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/11]{meta='title="admin/customers.go"'}

[`IconEntry.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Wrap)

## Testing

Check the stored value with `AssertInfolistEntryState`. The icons, colors and words belong to the schema, so the test reads the value that they stand for:

::include[../../../go/examples/shop/docs/infolists/icon-entry/tests/products_test.go#infolists/icon-entry/12]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Reference: [IconColumn](../tables/icon-column.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
