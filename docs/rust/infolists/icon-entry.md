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

`IconEntry` shows a record's value as an icon, with a label that assistive technology reads.

## Usage

Build an `Infolist<Product>` with two entries. `ProductStatus` supplies the icon, color and label of each status. The featured flag shows a check or a cross, with words of the storefront's own.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s status as a green check icon and its Featured state as a check icon."'}

An `Icon` is a Lucide icon, such as `Icon::Star`, or a custom one that an [icon set](../../panels/branding.md#icon-sets) draws, named with `Icon::custom`. The page's response carries the drawing of each icon that the entry names.

**Binds to:** a model column that holds a value or a list of values.

**Compiles only on:** a column whose values serialize, for the mappings, and a `bool` column for `boolean` and the true and false setters. `ProductStatus` is an enum, so give it an icon map.

<details>
<summary>Why the status enum can't use boolean display</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/usage_2.rs#infolists/icon-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Boolean display](#boolean) | `boolean` | Nothing | Shows a check or a cross. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Replaces the check. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Replaces the cross. |
| [True color](#true_color) | `true_color` | `Color` | Replaces the color of true. |
| [False color](#false_color) | `false_color` | `Color` | Replaces the color of false. |
| [Value icons](#icons) | `icons` | `(value, Icon)` pairs | Maps values to icons. |
| [Value colors](#colors) | `colors` | `(value, Color)` pairs | Maps values to colors. |
| [Value labels](#labels) | `labels` | `(value, impl Into<Label>)` pairs | Names the icons. |
| [Icon without visible text](#icon_only) | `icon_only` | Nothing | Shows the labels on hover and focus. |
| [Size](#size) | `size` | `IconSize` | Sets the icon's size. |
| [Wrapping](#wrap) | `wrap` | Nothing | Lets a list of icons run onto more lines. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the placement that every entry shares.

## Booleans

`boolean` and each true or false setter make the entry boolean. A value that isn't `true` or `false` shows the entry's placeholder.

### Boolean display [#boolean]

`IconEntry::boolean()` shows `true` as a check in the success color and `false` as a gray cross. Their labels, **Yes** and **No**, show beside the icons and keep the meaning without relying on color.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/4]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green check and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.boolean)

### True icon [#true_icon]

`true_icon` replaces the check. With `halogen::Icon` imported, a featured product shows a star, and the same entry shows a minus for other products.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green star and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_icon)

### False icon [#false_icon]

`false_icon` replaces the cross, and leaves the check in place unless `true_icon` replaces it too.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### True color [#true_color]

`true_color` replaces the success color of true. With `halogen::Color` imported, `Color::Info` shows the check in blue, and false keeps its gray.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/6]{meta='title="src/admin/resources/products.rs" preview="Featured shows a blue check beside Yes."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### False color [#false_color]

`false_color` sets the color of false, gray by default. In a customer's infolist, a `RepeatableEntry` lists the stored addresses with a `TextEntry` and an `IconEntry` each, and every address but the primary one shows a gray cross.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Home shows a green check with Yes, and Office shows a gray cross with No."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

The mappings take values of the column's type, and a later pair for a value replaces the earlier one. A value that fails to serialize to JSON panics, so that the panel fails to boot.

### Value icons [#icons]

`icons` maps values to icons. Set `labels` beside it, so readers can tell what each icon stands for. A value without an icon shows the entry's placeholder. On an order's infolist, `OrderStatus` supplies its icons, colors and labels through `HasIcon`, `HasColor` and `HasOptions`, as `ProductStatus` does.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Status entry with a truck icon in the primary colour and the label Shipped for the first order."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icons)

### Value colors [#colors]

`colors` maps values to `Color` tokens. `OrderStatus::colors()` reuses the enum's palette, so a shipment has the same tone in the list and on the View page. An icon without a color takes the text's.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### Value labels [#labels]

`labels` maps values to the words that name them, as pairs that you write, as for the featured flag, or as `OrderStatus::options()` gives them. A label is words or a catalog key, read in the request's locale. A value without a label shows no words, and its own value names the icon to assistive technology.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### Icon without visible text [#icon_only]

`icon_only` hides the words beside each icon. They show on hover and keyboard focus, and still name the icon to assistive technology. This compact product summary shows the featured check alone.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/9]{meta='title="src/admin/resources/products.rs" preview="Featured shows a green check without adjacent Yes text."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### Size

`size` takes an `IconSize`, imported from `halogen::table`, from `ExtraSmall` to `TwoExtraLarge`. The default is `IconSize::Large`, and the featured flag here is `Medium`.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/10]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a medium-sized green check and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.size)

### Wrapping [#wrap]

A list column shows an icon for each of its items, in one line. `wrap` lets them run onto more lines where the entry is narrow, as a customer's contact channels may. The mappings take the column's own type, a list here, so this sample maps no icon.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/11]{meta='title="src/admin/resources/customers.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

A [View page test](../testing/resources.md) creates a featured product and requests it by slug. `assert_infolist_entry_state` checks the stored `true`. The icons, colors and labels belong to the schema, so the test reads the value that they stand for.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/icon_entry.rs#infolists/icon-entry/12]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Reference: [IconColumn](../../tables/icon-column.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
