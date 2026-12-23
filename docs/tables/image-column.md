---
title: Image Column
description: Show photos from URLs or a storage disk, crop, stack and describe them, and open them over the list.
type: reference
related:
  - tables/columns
  - tables/layout
  - forms/file-upload
filament: ImageColumn
api:
  rust: halogen::table::ImageColumn
  go: halogenhq.dev/halogen/table.ImageColumn
  php: Halogen\Table\ImageColumn
---

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field to :rust[`ImageColumn::new`]:go[`table.NewImageColumn`]:php[`ImageColumn::make`], describe the photos using :rust[`alt`]:go[`Alt`]:php[`alt`] and name the storage disk that holds them using :rust[`disk`]:go[`Disk`]:php[`disk`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-3]{meta='preview="Two pairs of headphones side by side in the Images column."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-3]{meta='title="app/Admin/ProductResource.php"'}

Screen readers announce the description in place of each image. If the row already says everything the image conveys, you may use :rust[`decorative`]:go[`Decorative`]:php[`decorative`] to let screen readers skip it:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-4]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-4]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Use either `alt` or `decorative`. Until you do, the compiler won't let you add the image column to a table.
:::

:::go
Use either `Alt` or `Decorative`. Halogen checks the choice when the panel registers.
:::

:::php
Use either `alt` or `decorative`. Halogen checks the choice when the panel starts.
:::

See [columns](columns.md) to change the heading or choose who may see the photos.

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk. The :rust[`disk`]:go[`Disk`]:php[`disk`] method tells Halogen where to find the file, so it can turn each path into a URL.

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs for 30 minutes and only sends them for records the user may view.

If you keep public photos on another disk, you may tell Halogen to use public URLs with :rust[`visibility`]:go[`Visibility`]:php[`visibility`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-6]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-6]{meta='title="app/Admin/ProductResource.php"'}

If you set the visibility without naming a disk, Halogen uses the default disk. Leave out both options if the values are already URLs.

:::php
A related record's photos need a disk with public URLs. Otherwise, the panel won't start.
:::

### Showing a fallback image

By default, a product without photos shows a gray square with an image icon. You may give it a picture using :rust[`default_url`]:go[`DefaultURL`]:php[`defaultUrl`]. Here, :rust[`PLACEHOLDER_URL`]:go[`placeholderURL`]:php[`$noPhoto`] holds a URL such as `/images/no-photo.svg`, even though the photos come from a disk:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-7]{meta='preview="An Images column with headphones in the first row and a gray placeholder picture in the second."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-7]{meta='title="app/Admin/ProductResource.php"'}

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using :rust[`image_height`]:go[`ImageHeight`]:php[`imageHeight`] and :rust[`image_width`]:go[`ImageWidth`]:php[`imageWidth`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/dimensions]{meta='preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/dimensions]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/dimensions]{meta='title="app/Admin/ProductResource.php"'}

To give both sides the same length, use :rust[`image_size`]:go[`ImageSize`]:php[`imageSize`]. If the field holds a list, :rust[`limit`]:go[`Limit`]:php[`limit`] shows the first few photos and a count of the others:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-8]{meta='preview="A 32-pixel thumbnail followed by a count of two more photos."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-8]{meta='title="app/Admin/ProductResource.php"'}

## Showing several photos

The methods in this section that stack or wrap photos need a field that holds a list, as :rust[`limit`]:go[`Limit`]:php[`limit`] does.

You may crop each photo to a square using :rust[`square`]:go[`Square`]:php[`square`]. If there are several photos, the :rust[`stacked`]:go[`Stacked`]:php[`stacked`] method overlaps them to save space:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-1]{meta='preview="A Photos column with two overlapping square thumbnails and a count of one more photo."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/products.go#tables/icon-column/image-column-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-1]{meta='title="app/Admin/ProductResource.php"'}

### Overlapping round photos

To crop photos to circles, use :rust[`circular`]:go[`Circular`]:php[`circular`]. By default, each stacked image overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both measurements using :rust[`overlap`]:go[`Overlap`]:php[`overlap`] and :rust[`ring`]:go[`Ring`]:php[`ring`]. The ring may be between 0 and 8 pixels wide:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-9]{meta='preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-9]{meta='title="app/Admin/ProductResource.php"'}

### Wrapping onto another line

If you want to see each photo in full, you may let the images wrap using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/wrap]{meta='preview="Aria Wireless Headphones beside three square thumbnails, with two on the first line and one below."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/wrap]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/wrap]{meta='title="app/Admin/ProductResource.php"'}

## Choosing the photo on a card [#card_image]

When the table shows [cards](columns.md#cards), the first image column visible by default supplies the picture. If you choose which columns appear on the card, give the image a place too. The :rust[`card_image`]:go[`CardImage`]:php[`cardImage`] method puts the first photo beside the title:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/card]{meta='preview="Photos and the name Aria Wireless Headphones. On a narrow screen, the first photo sits beside the name on a card."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/card]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/card]{meta='title="app/Admin/ProductResource.php"'}

## Opening the photos

You may let your team open a photo in full size over the list using :rust[`openable`]:go[`Openable`]:php[`openable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/openable]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/openable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/openable]{meta='title="app/Admin/ProductResource.php"'}

A click on a photo then opens it in place of the record. In the viewer, your team may zoom in, download the photo and walk through the others of the same row with the arrow keys. A stack of photos opens at the first one. The [file entry](../infolists/file-entry.md#opening-a-file) opens its files in the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. This costs one read from the disk for each photo in the list, so use fewer rows on a page if the disk is remote.

This method needs a disk or a visibility. The panel won't start without one.

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Images | `ImageColumn::new` | `NewImageColumn` | `ImageColumn::make` | Read one image or a list. |
| Description | `alt`, `decorative` | `Alt`, `Decorative` | `alt`, `decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Fallback | `default_url` | `DefaultURL` | `defaultUrl` | Show an image when the field is empty. |
| Dimensions | `image_height`, `image_width`, `image_size` | `ImageHeight`, `ImageWidth`, `ImageSize` | `imageHeight`, `imageWidth`, `imageSize` | Set one or both dimensions in pixels. |
| Shape | `square`, `circular` | `Square`, `Circular` | `square`, `circular` | Crop images to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | `stacked`, `overlap`, `ring` | Overlap photos and set the space around each one. |
| Limit | `limit` | `Limit` | `limit` | Show the first photos and count the rest. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let images continue on another line. |
| Viewer | `openable` | `Openable` | `openable` | Open a photo over the list. |
| Card | `card_image` | `CardImage` | `cardImage` | Use the first image beside the card title. |
