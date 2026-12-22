---
title: IconColumn, ImageColumn, ColorColumn, ProgressColumn and SparklineColumn
description: Show values as icons, images, color swatches, progress bars or sparklines.
type: reference
related:
  - tables/column-basics
  - tables/text-column
  - tables/relationship-columns
  - tables/grouping
---

Pair a familiar status icon with a readable label.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its status as a colored icon, a truck, a package and a clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/1]{meta='title="admin/orders.go"'}

## IconColumn [#icon-column]

| Option | Rust | Go | Does |
|---|---|---|---|
| Mapping | `icons`, `colors`, `labels` | `Icons`, `Colors`, `Labels` | Choose an icon, color and accessible name per value. |
| Presentation | `icon_only`, `size` | `IconOnly`, `Size` | Keep the label on hover and focus or adjust the icon size. |
| Boolean | `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` | `Boolean`, `TrueIcon`, `FalseIcon`, `TrueColor`, `FalseColor` | Start with a check and a cross or customize either state. |
| Per record | `icon_with`, `color_with`, `tooltip_with` | `IconFunc`, `ColorFunc`, `TooltipFunc` | Choose the icon, color or help from the whole record. |
| List | `IconColumn::list`, `wrap` | `NewIconColumn`, `Wrap` | Map each item to an icon and allow wrapping. |
| Relationship | `IconColumn::exists` | `NewExistsIconColumn` | Show whether a related record exists. |

A text column without a mapping shows the icon that its value names, as an [icon picker](../forms/slider.md#icon-picker) stores it.

See [Column basics](column-basics.md) for header, sort and link options.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/3]{meta='preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/4]{meta='preview="A Status column with an amber clock for Pending and a truck and package in the text color."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/5]{meta='preview="A Status column of small icons in the text color: a truck, a package and a clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/5]{meta='title="admin/orders.go"'}

### Distinguish two states

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/6]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/7]{meta='preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/8]{meta='preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/8]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/9]{meta='preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/9]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/10]{meta='preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/products.go#tables/icon-column/10]{meta='title="admin/products.go"'}

### Choose an icon for each record

[Counting icons](grouping.md#count-each-icon) requires a fixed mapping from values to icons.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/11]

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/12]

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/12]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/13]

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/13]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/14]{meta='preview="A Status column with a sortable header above a truck, a package and a clock."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/orders.go#tables/icon-column/14]{meta='title="admin/orders.go"'}

### Show several icons

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/15]{meta='title="src/admin/resources/customers.rs" preview="Customers with a Reach by column of small icons: a mail and a speech bubble for Ethan Carter, a mail for Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/15]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/16]{meta='preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/16]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column.rs#tables/icon-column/17]{meta='preview="A Has ordered column with a green check for both customers."'}

::include[../../go/examples/shop/docs/tables/icon-column/admin/customers.go#tables/icon-column/17]{meta='title="admin/customers.go"'}

## ImageColumn [#image-column]

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/products.go#tables/icon-column/image-column-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Alternative text | `alt`, `decorative` | `Alt`, `Decorative` | Describe the image or tell assistive technology to skip it. Choose one. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | Resolve paths on a disk with public or signed URLs. |
| Fallback | `default_url` | `DefaultURL` | Show another image when the value is missing. |
| Dimensions | `image_height`, `image_width`, `image_size` | `ImageHeight`, `ImageWidth`, `ImageSize` | Set height, width or both in CSS pixels. Height defaults to 40. |
| Crop | `circular`, `square` | `Circular`, `Square` | Crop to a circle or square. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | Overlap images and separate them with a ring up to 8 pixels wide. |
| Long lists | `limit`, `wrap` | `Limit`, `Wrap` | Cap the visible images and count the rest, or wrap the images. |
| Card | `card_image` | `CardImage` | Put the first image beside the card’s title. |

### Describe a product photo

Mark the image decorative only if the row already says everything it conveys.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-3]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-4]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-4]{meta='title="admin/products.go"'}

### Read files from a disk

Without a disk or visibility setting, supply URLs. The `public` disk defaults to public URLs. Other disks default to signed URLs that last 30 minutes.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-5]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-6]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-7]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-8]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-8]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-9]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-9]{meta='title="admin/products.go"'}

### Pick a card image [#card_image]

Without [card roles](column-basics.md#cards), the first image column visible by default supplies the picture. Otherwise assign the image role explicitly.

## ColorColumn [#color-column]

Supply a CSS color such as `#2563eb` or a list of colors.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/color_column.rs#tables/icon-column/color-column-1]{meta='title="src/admin/resources/products.rs" preview="A list of products, each name beside swatches of the colors it comes in."'}

::include[../../go/examples/shop/docs/tables/icon-column/color-column/admin/products.go#tables/icon-column/color-column-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Clipboard | `copyable` | `Copyable` | Copy a swatch’s color value. |
| Several colors | `wrap` | `Wrap` | Continue a list of swatches on another line. |

## ProgressColumn [#progress-column]

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a sortable Stock column: 25 of 100 beside a quarter-full bar, and 64 of 100 beside a bar that is about two thirds full."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/products.go#tables/icon-column/progress-column-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Maximum | `max_value`, `max`, `max_with` | `MaxValue`, `Max`, `MaxFunc` | Supply a positive constant, another column or a value per record. |
| Bar color | `color`, `thresholds`, `lower_is_better` | `Color`, `Thresholds`, `LowerIsBetter` | Set a base color, color by percentage or warn as the bar fills. |
| Missing value | `placeholder` | `Placeholder` | Show text for a missing number. |
| Context | `description_with`, `tooltip_with` | `DescriptionFunc`, `TooltipFunc` | Calculate text below the bar or on hover and focus. |
| Related values | `ProgressColumn::count`, `ProgressColumn::sum` | `NewCountProgressColumn`, `NewSumProgressColumn` | Measure a related count or sum. |

### Choose a maximum

Supply a number and a maximum. A zero or missing maximum shows the number alone. The bar stops at either end. Sorting and text use the actual value.

:::rust
::include[../../rust/examples/shop/tests/compile_fail/tables/icon_column/usage_2.rs#tables/icon-column/progress-column-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```
:::

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-3]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-4]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-4]{meta='title="admin/products.go"'}

### Warn as a limit approaches [#thresholds]

The highest threshold reached wins. With no custom colors, the bar starts in the primary color and uses the success color at capacity. For a quota, :rust[`lower_is_better`]:go[`LowerIsBetter`] switches to warning at 75% and danger at 100%.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-5]{meta='preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-6]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-7]{meta='preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-7]{meta='title="admin/products.go"'}

### Measure related records

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-8]{meta='preview="Customers with a Loyalty column: 7 of 10 for Ethan Carter and 1 of 10 for Poppy Turner, each beside its bar."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-9]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-9]{meta='title="admin/customers.go"'}

## SparklineColumn [#sparkline-column]

Draw how a record’s related records come in, or any list of numbers, as a line without axes. Screen readers hear the lowest, the highest and the last value.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/icon-column/sparkline-column-1]{meta='title="src/admin/resources/customers.rs" preview="Customers beside a line of their orders per month: several peaks for Ethan Carter, and one at the end for Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/icon-column/sparkline-column-1]{meta='title="admin/customers.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Source | `SparklineColumn::trend`, `SparklineColumn::loaded` | `NewSparklineColumn`, `NewLoadedSparklineColumn` | Bucket related records by a date, or load the numbers by key. |
| Value | `count`, `sum`, `avg`, `min`, `max` | `Count`, `Sum`, `Avg`, `Min`, `Max` | Compute each bucket. A count is the default. |
| Buckets | `per`, `last` | `Per`, `Last` | Set the interval and how many buckets to draw, the current one included. The default is the last 30 days. |
| Color | `color` | `Color` | Replace the primary color. |
| Missing value | `placeholder` | `Placeholder` | Show text for a record without numbers. |

### Draw related records over time

One query reads the values of every record on the page. Buckets follow UTC, a week starts on Monday and a bucket without records is 0. Records in the trash stay out. The list can't sort or search the column, and an export leaves it out.

A table takes one trend of a relationship by a date, since the column is named after both, as `orders_trend_placed_at`.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/icon-column/sparkline-column-2]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/icon-column/sparkline-column-2]{meta='title="admin/customers.go"'}

:::go
The relationship is a `has_many`, a `morph_many` or one through a join table. Another kind fails the boot.
:::

### Load the numbers from a service

The loader takes the page’s keys and returns the numbers of each, in the order of time, as [`TextColumn` loads a value](relationship-columns.md#textcolumnloaded). The cells show a placeholder until the numbers arrive.

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/icon-column/sparkline-column-3]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/icon-column/sparkline-column-3]{meta='title="admin/products.go"'}
