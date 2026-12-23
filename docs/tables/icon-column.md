---
title: Icon Column
description: Show a status, a yes or no answer or a list of values as icons.
type: reference
related:
  - tables/columns
  - tables/text-column
  - tables/relationship-columns
  - tables/grouping
filament: IconColumn
api:
  rust: halogen::table::IconColumn
  go: halogenhq.dev/halogen/table.IconColumn
  php: Halogen\Table\IconColumn
---

## Introduction

An icon column shows an icon in place of a value. For example, you may show a clock for an order awaiting payment and a truck for one that has shipped. Pass the field to :rust[`IconColumn::new`]:go[`table.NewIconColumn`]:php[`IconColumn::make`], then pass each value and its icon to the :rust[`icons`]:go[`Icons`]:php[`icons`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/3]{meta='preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/3]{meta='title="app/Admin/OrderResource.php"'}

:::go
If your enum has an `Icon` method, you don't need to list the icons again. Pass its constants to `EnumIcons`, as in `EnumIcons(models.OrderStatuses...)`. The `EnumColors` and `EnumLabels` methods do the same for the color and the label.
:::

If a status has no icon, its cell shows a dash. If you give the same status two icons, Halogen uses the last one.

:::go
Give a column `Icons` or the `Boolean` method below, but not both. A text field may go without, because it can [name its own icon](#showing-a-stored-icon). Halogen checks this when the panel registers.
:::

Like a [text column](text-column.md), an icon column may have a [heading or a link](columns.md). To show a photo instead, use an [image column](image-column.md).

## Showing a yes or no answer

For a boolean value, the :rust[`boolean`]:go[`Boolean`]:php[`IconColumn::boolean`] method shows a green check for true and a gray cross for false:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/6]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/6]{meta='title="app/Admin/ProductResource.php"'}

You may replace the check using :rust[`true_icon`]:go[`TrueIcon`]:php[`trueIcon`]. For example, a star can mark a featured product:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/7]{meta='preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/7]{meta='title="app/Admin/ProductResource.php"'}

To change the cross to a minus sign, use :rust[`false_icon`]:go[`FalseIcon`]:php[`falseIcon`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/8]{meta='preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/8]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Both methods tell Halogen the value is a boolean, so you may leave out `boolean`. The same applies when you change either color.
:::

:::go
Both methods tell Halogen the value is a boolean, so you may leave out `Boolean`. The same applies when you change either color.
:::

Use :rust[`true_color`]:go[`TrueColor`]:php[`trueColor`] to draw the check in another color:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/9]{meta='preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/9]{meta='title="app/Admin/ProductResource.php"'}

Use :rust[`false_color`]:go[`FalseColor`]:php[`falseColor`] to change the color of the cross:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/10]{meta='preview="A Featured column with a green check and a red cross."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/10]{meta='title="app/Admin/ProductResource.php"'}

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call :rust[`icons`]:go[`Icons`]:php[`icons`], the column draws the icon with that name:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/stored]{meta='title="src/admin/resources/categories.rs" preview="Headphones, a speaker and a watch, each beside the name of its category."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/categories.go#tables/icon-column/stored]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/stored]{meta='title="app/Admin/CategoryResource.php"'}

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`:rust[, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`]:go[, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`]:php[, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`]. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Naming the icons

Does a check mean a product is featured or in stock? You may say what each icon means using :rust[`labels`]:go[`Labels`]:php[`labels`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/labels]{meta='preview="A check beside Featured and a cross beside Standard."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/labels]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/labels]{meta='title="app/Admin/ProductResource.php"'}

:::go
Each `table.ValueLabel` pairs a value with its label.
:::

The label appears beside the icon and gives screen readers a name to announce. To save space, use :rust[`icon_only`]:go[`IconOnly`]:php[`iconOnly`]. The label still appears when someone hovers over the icon or focuses it:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/icon-only]{meta='preview="A check and a cross with the labels Featured and Standard available on hover or focus."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/icon-only]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/icon-only]{meta='title="app/Admin/ProductResource.php"'}

## Choosing colors and sizes

You may pass a color for each status to :rust[`colors`]:go[`Colors`]:php[`colors`]. If your statuses already have icons and colors, you may use them together:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/1]{meta='preview="A Status column with a truck in the primary color, a blue package and an amber clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/1]{meta='title="app/Admin/OrderResource.php"'}

:::go
Here, `orderStatusIcons` and `orderStatusColors` pair each status with its icon and color using `table.ValueIcon` and `table.ValueColor`.
:::

You may also give just one status a color. Here, only the clock appears in amber:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/4]{meta='preview="A Status column with an amber clock for Pending and a truck and package in the text color."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/4]{meta='title="app/Admin/OrderResource.php"'}

By default, icons are 20 pixels across. To show smaller icons, use the :rust[`size`]:go[`Size`]:php[`size`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/5]{meta='preview="A Status column of small icons in the text color: a truck, a package and a clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/5]{meta='title="app/Admin/OrderResource.php"'}

## Using the whole record

Sometimes two orders with the same status need different icons. You may pass a function to :rust[`icon_with`]:go[`IconFunc`]:php[`iconUsing`]. It runs on the server for each order. Here, a speech bubble marks open orders with a note:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/11]{meta='preview="Two processing orders, one with a speech bubble for a note and one with the usual package."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/11]{meta='title="app/Admin/OrderResource.php"'}

If you want to [count each icon](grouping.md), give each value a fixed icon. Halogen rejects an icon count when a function chooses the icons.

You may also use :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`] to draw attention to an open order that's more than two days old:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/12]{meta='preview="A red clock for an overdue order and a truck in the primary color for a shipped order."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/12]{meta='title="app/Admin/OrderResource.php"'}

To show more information on hover or focus, return it from :rust[`tooltip_with`]:go[`TooltipFunc`]:php[`tooltipUsing`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/13]

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/13]{meta='title="app/Admin/OrderResource.php"'}

## Showing several icons

If a customer accepts messages by email and by text, you may show both icons in one cell. Use :rust[`IconColumn::list`]:go[`table.NewIconColumn`]:php[`IconColumn::make`] with a list of values and give each item an icon:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/15]{meta='preview="A Reach by column with a mail icon and a speech bubble in the first row and mail alone in the second."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/15]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/15]{meta='title="app/Admin/CustomerResource.php"'}

By default, all the icons stay on one line. The :rust[`wrap`]:go[`Wrap`]:php[`wrap`] method lets them continue on another line when space is short:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/16]{meta='preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/16]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/16]{meta='title="app/Admin/CustomerResource.php"'}

You can't sort by a list. The functions in [Using the whole record](#using-the-whole-record) have no effect on one either, since each item keeps its own icon.

## Checking for related records

To show whether a customer has ever placed an order, use :rust[`IconColumn::exists`]:go[`table.NewExistsIconColumn`]:php[`IconColumn::exists`]. It shows a check if the customer has any orders and a cross otherwise:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/17]{meta='preview="A Has ordered column with a green check for Ethan Carter and a gray cross for Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/17]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/17]{meta='title="app/Admin/CustomerResource.php"'}

:::go
The customer model holds the answer in a field tagged `model:"exists=orders"`.
:::

See [relationship columns](relationship-columns.md) for other ways to show related values, including a flag on a join row.

## Sorting by the value

You may use :rust[`sortable`]:go[`Sortable`]:php[`sortable`] to let your team sort by the stored status behind each icon:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/mod.rs#tables/icon-column/14]{meta='preview="A Status column with a sortable header above a truck, a package and a clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/icon-column.php#tables/icon-column/14]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

An icon column also has the [methods that columns share](columns.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `IconColumn::new` | `NewIconColumn` | `IconColumn::make` | Read a value from the record, or draw the icon it names. |
| Icons | `icons` | `Icons`, `EnumIcons`, `ValueIcon` | `icons` | Choose an icon for each value. |
| Colors | `colors` | `Colors`, `EnumColors`, `ValueColor` | `colors` | Choose a color for each value. |
| Names | `labels`, `icon_only` | `Labels`, `EnumLabels`, `ValueLabel`, `IconOnly` | `labels`, `iconOnly` | Name each icon and choose when to show the label. |
| Size | `size` | `Size` | `size` | Change the size of the icons. |
| Boolean | `boolean` | `Boolean` | `IconColumn::boolean` | Show a check or a cross. |
| Boolean icons | `true_icon`, `false_icon` | `TrueIcon`, `FalseIcon` | `trueIcon`, `falseIcon` | Replace either symbol. |
| Boolean colors | `true_color`, `false_color` | `TrueColor`, `FalseColor` | `trueColor`, `falseColor` | Change either color. |
| Record | `icon_with`, `color_with`, `tooltip_with` | `IconFunc`, `ColorFunc`, `TooltipFunc` | `iconUsing`, `colorUsing`, `tooltipUsing` | Choose an icon, color or tooltip for each row. |
| List | `IconColumn::list`, `wrap` | `NewIconColumn`, `Wrap` | `IconColumn::make`, `wrap` | Show an icon for each item and allow wrapping. |
| Relationship | `IconColumn::exists` | `NewExistsIconColumn` | `IconColumn::exists` | Show whether any related record exists. |
