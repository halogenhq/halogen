---
title: Icon Entry
description: Show a status or a yes or no answer as an icon beside its meaning.
---

## Introduction

An icon entry shows an icon beside the meaning of a value. For example, an order that is on its way shows a truck. Pass the field to :rust[`IconEntry::new`]:go[`entries.NewIconEntry`]:php[`IconEntry::make`, or to `IconEntry::enum` if the field is an enum], then give each value an icon, a color and a name:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A truck in the primary color beside Shipped."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/order_resource.go#infolists/icon-entry/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Infolists/IconEntry/OrderResource.php#infolists/icon-entry/8]{meta='title="app/Admin/OrderResource.php"'}

The :rust[`icons`]:go[`Icons`]:php[`icons`], :rust[`colors`]:go[`Colors`]:php[`colors`] and :rust[`labels`]:go[`Labels`]:php[`labels`] methods each take :rust[pairs of a value and what to show for it]:go[pairs of a value and what to show for it]:php[an array of what to show, with the values as keys]. If the values are an enum's, as here, :rust[`enum_icons`, `enum_colors` and `enum_labels` read all three]:go[`EnumIcons`, `EnumColors` and `EnumLabels` read all three]:php[`IconEntry::enum` reads the labels, and the colors and icons that the enum has,] from [the enum](../resources/enums.md).

You may use the built-in icons or [register your own](../panels/appearance.md#icon-sets). A value that you leave out shows the entry's [placeholder](entries.md#explaining-a-value), or a dash if there's none. If you give the same value two icons, Halogen uses the last one.

## Showing a yes or no answer

For a boolean value, use :rust[`boolean`]:go[`Boolean`]:php[`IconEntry::boolean`]. It shows a green check with Yes or a gray cross with No:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/4]{meta='title="src/admin/resources/products.rs" preview="A green check beside Yes for a featured product."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/4]{meta='title="app/Admin/ProductResource.php"'}

You may say what each answer means using :rust[`labels`]:go[`Labels`]:php[`labels`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/1]{meta='title="src/admin/resources/products.rs" preview="A green check beside On the home page."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/1]{meta='title="app/Admin/ProductResource.php"'}

To replace the check or the cross, use :rust[`true_icon`]:go[`TrueIcon`]:php[`trueIcon`] and :rust[`false_icon`]:go[`FalseIcon`]:php[`falseIcon`]. Here, a star marks a featured product and a minus sign marks any other:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/5]{meta='title="src/admin/resources/products.rs" preview="A green star beside Yes for a featured product."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/5]{meta='title="app/Admin/ProductResource.php"'}

:rust[These two methods tell Halogen that the value is a boolean, so you may leave out `boolean`. The same applies when you change a color. Use]:go[These two methods tell Halogen that the value is a boolean, so you may leave out `Boolean`. The same applies when you change a color. Use]:php[You may change the colors too. Use] :rust[`true_color`]:go[`TrueColor`]:php[`trueColor`] for the check:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/6]{meta='title="src/admin/resources/products.rs" preview="A blue check beside Yes for a featured product."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/6]{meta='title="app/Admin/ProductResource.php"'}

Use :rust[`false_color`]:go[`FalseColor`]:php[`falseColor`] for the cross:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/7]{meta='title="src/admin/resources/products.rs" preview="A red cross beside No for a product off the home page."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/7]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Only a boolean column has a yes or no answer. For example, the compiler rejects a product's status:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/usage_2.rs#infolists/icon-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
```
:::

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call :rust[`icons`]:go[`Icons`]:php[`icons`], the entry draws the icon with that name:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/stored]{meta='title="src/admin/resources/categories.rs" preview="Headphones as the icon of a category."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/categories.go#infolists/icon-entry/stored]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/stored]{meta='title="app/Admin/CategoryResource.php"'}

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Using the whole record

Sometimes the value alone doesn't decide the icon. In that case, return it from :rust[`icon_with`]:go[`IconFunc`]:php[`iconUsing`], and its color from :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`]. Both receive the record. Where a function returns :rust[`None`]:go[an empty value]:php[`null`], the entry keeps what it shows for the value:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/of-record]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/orders.go#infolists/icon-entry/of-record]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/of-record]{meta='title="app/Admin/OrderResource.php"'}

## Showing the icon alone

If the label above already says enough, you may hide the text beside the icon using :rust[`icon_only`]:go[`IconOnly`]:php[`iconOnly`]. The text still appears when someone hovers over the icon or focuses it:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/9]{meta='title="src/admin/resources/products.rs" preview="A green check without the word Yes beside it."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/9]{meta='title="app/Admin/ProductResource.php"'}

## Changing the size

Icons are large by default, which is 20 pixels. You may choose another size using :rust[`size`]:go[`Size`]:php[`size`], from 12 to 32 pixels:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/10]{meta='title="src/admin/resources/products.rs" preview="A slightly smaller green check beside Yes."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/products.go#infolists/icon-entry/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/10]{meta='title="app/Admin/ProductResource.php"'}

## Showing a list of values

If the field holds a list, the entry shows an icon for each item. An item without an icon shows a dash. If you don't call :rust[`icons`]:go[`Icons`]:php[`icons`], each item names its own icon.

By default, the items stay on one line. You may let them continue on another using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/11]{meta='title="src/admin/resources/customers.rs" preview="A mail icon beside Email and a speech bubble beside SMS."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/11]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

An icon entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `IconEntry::new` | `NewIconEntry` | `IconEntry::make`, `IconEntry::enum` | Read a field from the record, or draw the icon it names. |
| Meanings | `icons`, `colors`, `labels`, `enum_icons`, `enum_colors`, `enum_labels` | `Icons`, `Colors`, `Labels`, `EnumIcons`, `EnumColors`, `EnumLabels` | `icons`, `colors`, `labels` | Give each value an icon, a color and a name. |
| Look by record | `icon_with`, `color_with` | `IconFunc`, `ColorFunc` | `iconUsing`, `colorUsing` | Choose the icon or its color with a function. |
| Yes or no | `boolean` | `Boolean` | `IconEntry::boolean` | Show a check for true and a cross for false. |
| Answer icons | `true_icon`, `false_icon` | `TrueIcon`, `FalseIcon` | `trueIcon`, `falseIcon` | Replace the check or the cross. |
| Answer colors | `true_color`, `false_color` | `TrueColor`, `FalseColor` | `trueColor`, `falseColor` | Color the check or the cross. |
| Compact | `icon_only` | `IconOnly` | `iconOnly` | Show the meaning on hover and focus only. |
| Size | `size` | `Size` | `size` | Choose a size other than large. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let the items of a list take more than one line. |
