---
title: Image Column
description: Show photos from URLs or a storage disk and choose how to crop, stack and describe them.
type: reference
related:
  - tables/columns
  - tables/layout
  - forms/file-upload
filament: ImageColumn
api:
  rust: halogen::table::ImageColumn
  go: halogenhq.dev/halogen/table.ImageColumn
---

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field that holds the URLs to :rust[`ImageColumn::new`]:go[`table.NewImageColumn`] and describe the photos using :rust[`alt`]:go[`Alt`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-3]{meta='preview="Two pairs of headphones side by side in the Images column."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-3]{meta='title="admin/products.go"'}

Screen readers announce this text in place of each image. If the row already says everything the image conveys, you may use :rust[`decorative`]:go[`Decorative`] to let screen readers skip it:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-4]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-4]{meta='title="admin/products.go"'}

:::rust
Use either `alt` or `decorative`. Until you do, the compiler won't let you add the image column to a table.
:::

:::go
Use either `Alt` or `Decorative`. Halogen checks the choice when the panel registers.
:::

See [columns](columns.md) to change the heading or choose who may see the photos.

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk. Pass the disk's name to :rust[`disk`]:go[`Disk`] so Halogen can turn each path into a URL:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-5]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-5]{meta='title="admin/products.go"'}

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs for 30 minutes and only sends them for records the user may view.

If you keep public photos on another disk, you may tell Halogen to use public URLs with :rust[`visibility`]:go[`Visibility`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-6]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-6]{meta='title="admin/products.go"'}

If you set the visibility without naming a disk, Halogen uses the default disk. Leave out both options if the values are already URLs.

### Showing a fallback image

By default, a product without photos shows a dash. You may give it a picture using :rust[`default_url`]:go[`DefaultURL`]. Here, :rust[`PLACEHOLDER_URL`]:go[`placeholderURL`] holds a URL such as `/images/no-photo.svg`, even though the photos come from a disk:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-7]{meta='preview="An Images column with headphones in the first row and a gray placeholder picture in the second."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-7]{meta='title="admin/products.go"'}

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using :rust[`image_height`]:go[`ImageHeight`] and :rust[`image_width`]:go[`ImageWidth`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/dimensions]{meta='preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/dimensions]{meta='title="admin/columns.go"'}

To give both sides the same length, use :rust[`image_size`]:go[`ImageSize`]. Here, :rust[`limit`]:go[`Limit`] shows just the first photo and a count of the others:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-8]{meta='preview="A 32-pixel thumbnail followed by a count of two more photos."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-8]{meta='title="admin/products.go"'}

## Showing several photos

You may crop each photo to a square using :rust[`square`]:go[`Square`]. If there are several photos, the :rust[`stacked`]:go[`Stacked`] method overlaps them to save space:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-1]{meta='preview="A Photos column with two overlapping square thumbnails and a count of one more photo."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/products.go#tables/icon-column/image-column-1]{meta='title="admin/products.go"'}

### Overlapping round photos

To crop photos to circles, use :rust[`circular`]:go[`Circular`]. By default, each stacked image overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both measurements using :rust[`overlap`]:go[`Overlap`] and :rust[`ring`]:go[`Ring`]. The ring may be between 0 and 8 pixels wide:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-9]{meta='preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-9]{meta='title="admin/products.go"'}

### Wrapping onto another line

If you want to see each photo in full, you may let the images wrap using :rust[`wrap`]:go[`Wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/wrap]{meta='preview="Three square thumbnails that can wrap onto another line in a narrow column."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/wrap]{meta='title="admin/columns.go"'}

## Choosing the photo on a card [#card_image]

When the table shows [cards](columns.md#cards), the first image column visible by default supplies the picture. If you choose which columns appear on the card, give the image a place too. The :rust[`card_image`]:go[`CardImage`] method puts the first photo beside the title:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/card]{meta='preview="Photos and the name Aria Wireless Headphones, with the first photo beside the title on a narrow card."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/card]{meta='title="admin/columns.go"'}

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Images | `ImageColumn::new` | `NewImageColumn` | Read one image or a list. |
| Description | `alt`, `decorative` | `Alt`, `Decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | Choose a disk and public or signed URLs. |
| Fallback | `default_url` | `DefaultURL` | Show an image when the field is empty. |
| Dimensions | `image_height`, `image_width`, `image_size` | `ImageHeight`, `ImageWidth`, `ImageSize` | Set one or both dimensions in pixels. |
| Shape | `square`, `circular` | `Square`, `Circular` | Crop images to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | Overlap photos and set the space around each one. |
| Limit | `limit` | `Limit` | Show the first photos and count the rest. |
| Wrapping | `wrap` | `Wrap` | Let images continue on another line. |
| Card | `card_image` | `CardImage` | Use the first image beside the card title. |
