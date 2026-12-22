---
title: IconColumn, ImageColumn and ColorColumn
description: Show values as icons, images or color swatches.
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
