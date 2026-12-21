---
title: IconEntry
description: Display values as labeled icons, including boolean checks and crosses or lists of icons.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - panels/branding
  - testing/resources
prerequisites:
  - infolists
filament: IconEntry
---

`entries.NewIconEntry` shows a record's value as an icon, with a label that assistive technology reads.

## Usage

Show a product's status and whether the home page features it as icons. The statuses supply each icon, color and label, and the featured flag shows a check or a cross, with words of the storefront's own.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/1]{meta='title="admin/products.go"'}

`table.ValueIcon`, `table.ValueColor` and `table.ValueLabel` pair a value with its icon, color and words. Shop builds the pairs from each status's `Icon`, `Color` and `Label` methods. `Resource.Infolist` takes the function, as [Add a View page](../../resources/pages.md#view-page) shows.

A `schema.Icon` is a Lucide icon, such as `schema.IconStar`, or a custom one that an [icon set](../../panels/branding.md#icon-sets) draws, named with `schema.CustomIcon`. The page's response carries the drawing of each icon that the entry names.

**Binds to:** a field of one value, or a list of values such as a `db.JSON[[]T]`. The boolean setters need a `bool` or `*bool` field.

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
| [Boolean display](#boolean) | `Boolean` | Nothing | Shows a check or a cross. |
| [True icon](#true_icon) | `TrueIcon` | `schema.Icon` | Replaces the check. |
| [False icon](#false_icon) | `FalseIcon` | `schema.Icon` | Replaces the cross. |
| [True color](#true_color) | `TrueColor` | `schema.Color` | Replaces the color of true. |
| [False color](#false_color) | `FalseColor` | `schema.Color` | Replaces the color of false. |
| [Value icons](#icons) | `Icons` | `...schema.ValueIcon` | Maps values to icons. |
| [Value colors](#colors) | `Colors` | `...schema.ValueColor` | Maps values to colors. |
| [Value labels](#labels) | `Labels` | `...i18n.ValueLabel` | Names the icons. |
| [Icon without visible text](#icon_only) | `IconOnly` | Nothing | Shows the labels on hover and focus. |
| [Size](#size) | `Size` | `schema.IconSize` | Sets the icon's size. |
| [Wrapping](#wrap) | `Wrap` | Nothing | Lets a list of icons run onto more lines. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the placement that every entry shares.

## Booleans

`Boolean` and each true or false setter make the entry boolean. A value that isn't `true` or `false`, such as a `nil` `*bool`, shows the entry's placeholder.

### Boolean display [#boolean]

`Boolean` shows `true` as a check in the success color and `false` as a gray cross. Their labels, **Yes** and **No**, show beside the icons and keep the meaning without relying on color.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/4]{meta='title="admin/products.go"'}

[`IconEntry.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Boolean)

### True icon [#true_icon]

`TrueIcon` replaces the check. A featured product shows a star, and the same entry shows a minus for other products.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/5]{meta='title="admin/products.go"'}

[`IconEntry.TrueIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.TrueIcon)

### False icon [#false_icon]

`FalseIcon` replaces the cross, and leaves the check in place unless `TrueIcon` replaces it too.

[`IconEntry.FalseIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.FalseIcon)

### True color [#true_color]

`TrueColor` replaces the success color of true. `schema.ColorInfo` shows the check in blue, and false keeps its gray.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/6]{meta='title="admin/products.go"'}

[`IconEntry.TrueColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.TrueColor)

### False color [#false_color]

`FalseColor` sets the color of false, gray by default. In a customer's infolist, a repeatable entry lists the stored addresses with a text entry and an icon entry each, and every address but the primary one shows a gray cross.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/7]{meta='title="admin/customers.go"'}

[`IconEntry.FalseColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.FalseColor)

## Icons for values

`table.ValueIcon`, `table.ValueColor` and `table.ValueLabel` take the field's own value, such as a `models.OrderStatus`, and a later pair for a value replaces the earlier one.

### Value icons [#icons]

`Icons` maps values to icons. Set `Labels` beside it, so readers can tell what each icon stands for. A value without an icon shows the entry's placeholder. On an order's infolist, each status supplies its icon, color and label, as the product's do.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/orders.go#infolists/icon-entry/8]{meta='title="admin/orders.go"'}

[`IconEntry.Icons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Icons)

### Value colors [#colors]

`Colors` maps values to colors, each pair from `table.ValueColor`. A status's `Color` method gives the same tone in the list and on the View page. An icon without a color takes the text's.

[`IconEntry.Colors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Colors)

### Value labels [#labels]

`Labels` maps values to the words that name them, each pair from `table.ValueLabel`, with words or an `i18n.Label`, which each request reads in its own language. A value without words shows none, and its own value names the icon to assistive technology.

[`IconEntry.Labels` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Labels)

## Look

### Icon without visible text [#icon_only]

`IconOnly` hides the words beside each icon. They show on hover and keyboard focus, and still name the icon to assistive technology. This compact product summary shows the featured check alone.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/9]{meta='title="admin/products.go"'}

[`IconEntry.IconOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.IconOnly)

### Size

`Size` takes a `schema.IconSize`, from `schema.IconSizeXS` to `schema.IconSize2XL`. The default is `schema.IconSizeLG`, and the featured flag here is `schema.IconSizeMD`.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/10]{meta='title="admin/products.go"'}

[`IconEntry.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Size)

### Wrapping [#wrap]

A list shows an icon for each of its items, in one line. `Wrap` lets them run onto more lines where the entry is narrow, as a customer's contact channels may. Each item takes the icon, color and words that its own value maps to.

::include[../../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/11]{meta='title="admin/customers.go"'}

[`IconEntry.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#IconEntry.Wrap)

## Testing

Check the stored value with `AssertInfolistEntryState`. The icons, colors and words belong to the schema, so the test reads the value that they stand for:

::include[../../../go/examples/shop/docs/infolists/icon-entry/tests/products_test.go#infolists/icon-entry/12]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Reference: [IconColumn](../../tables/icon-column.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
