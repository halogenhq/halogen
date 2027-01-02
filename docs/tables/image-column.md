---
title: Image Column
description: Show photos from URLs, a storage disk or another service, crop, stack and describe them, and open or link them.
---

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field to :rust[`ImageColumn::new`]:go[`table.NewImageColumn`]:php[`ImageColumn::make`], describe the photos using :rust[`alt`]:go[`Alt`]:php[`alt`] and name the storage disk that holds them using :rust[`disk`]:go[`Disk`]:php[`disk`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-3]{meta='preview="Two pairs of headphones side by side in the Images column."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/photos/admin/resource.go#tables/icon-column/image-column-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/ImageColumn/ProductResource.php#tables/icon-column/image-column-3]{meta='title="app/Admin/ProductResource.php"'}

A screen reader announces the description in place of each photo. If the row already says what the photo shows, you may use :rust[`decorative`]:go[`Decorative`]:php[`decorative`] to let screen readers skip it:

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

To change the heading or choose who may see the photos, see [columns](columns.md).

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk, and Halogen turns it into a URL. Pass the same disk to :rust[`disk`]:go[`Disk`]:php[`disk`]. If the values are already URLs, leave it out.

:rust[By default, files on the `public` disk have public URLs.]:go[By default, files on the `public` disk have public URLs.]:php[By default, files on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs.] On other disks, Halogen signs URLs that last 30 minutes, and only sends them for records the user may view.:php[ The `public` disk needs the link that `php artisan storage:link` creates, or the photos are broken.]

If you keep public photos on another disk, you may ask for public URLs using :rust[`visibility`]:go[`Visibility`]:php[`visibility`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-6]

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-6]{meta='title="app/Admin/ProductResource.php"'}

If you set the visibility without naming a disk, Halogen uses the default disk.

:::php
A related record's photos need a disk with public URLs. Otherwise, the panel won't start.
:::

### Showing a fallback image

By default, a row without a photo shows a gray square with an image icon, and a row whose list is empty shows a dash. You may show a picture instead using :rust[`default_url`]:go[`DefaultURL`]:php[`defaultUrl`]. Here, :rust[`PLACEHOLDER_URL`]:go[`placeholderURL`]:php[`$noPhoto`] holds a URL such as `/images/no-photo.svg`:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-7]{meta='preview="An Images column with headphones in the first row and a gray placeholder picture in the second."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-7]{meta='title="app/Admin/ProductResource.php"'}

The fallback is always a URL, even if the photos come from a disk.

## Loading photos from elsewhere [#related]

The photos may live outside the record's own columns, such as in the service of your photo studio or in the table of a [plugin](../plugins/index.md). You may load the photos of a whole page at once using :rust[`ImageColumn::related`]:go[`table.NewRelatedImageColumn`]:php[`ImageColumn::loaded`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/related]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/studio_photos.go#tables/image-column/related]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/related]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Tables/StudioPhotos.php#tables/image-column/related]{meta='title="app/Admin/StudioPhotos.php"'}

:::rust
The first argument names the column. The second is a [related value](../customization/custom-components.md#storing-a-value-in-another-table). Its `load` method receives the records of the page, and returns the photos of each record in the same order. The photos may be of any type that converts into a `NamedImage`.
:::

:::go
The first argument names the column. The second has a `Load` method, which receives the records of the page and returns the photos of each record in the same order. The photos may be of any type with a `NamedImage` method.
:::

:::php
The first argument names the column. The second is a function, which receives the records of the page and returns the photos of each record by its key.
:::

Each photo has a name, which a screen reader announces, so you don't need :rust[`alt`]:go[`Alt`]:php[`alt`]. It also has the URL to show. A file without a URL, such as a PDF, shows as an icon.

The rows appear before the photos arrive. Since the photos have their own URLs, the methods that need a disk don't apply here. You also can't sort by this column. :rust[In a relation manager or a table widget, it stays empty.]:go[In a relation manager or a table widget, it stays empty.]:php[In a relation manager or a table widget, the photos load with the rows.]

The column loads the photos for everyone who sees the list. If only some users may see them, use :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using :rust[`image_height`]:go[`ImageHeight`]:php[`imageHeight`] and :rust[`image_width`]:go[`ImageWidth`]:php[`imageWidth`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/dimensions]{meta='preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/dimensions]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/dimensions]{meta='title="app/Admin/ProductResource.php"'}

To give both sides the same length, use :rust[`image_size`]:go[`ImageSize`]:php[`imageSize`]. If the field holds a list, you may also show the first few photos and count the others using :rust[`limit`]:go[`Limit`]:php[`limit`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-8]{meta='preview="A 32-pixel thumbnail followed by a count of two more photos."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-8]{meta='title="app/Admin/ProductResource.php"'}

## Showing several photos

To stack, limit or wrap photos, the field must hold a list.

You may crop each photo to a square using :rust[`square`]:go[`Square`]:php[`square`]. If there are several photos, :rust[`stacked`]:go[`Stacked`]:php[`stacked`] overlaps them to save space:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-1]{meta='preview="A Photos column with two overlapping square thumbnails and a count of one more photo."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/products.go#tables/icon-column/image-column-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-1]{meta='title="app/Admin/ProductResource.php"'}

### Overlapping round photos

To crop photos to circles, use :rust[`circular`]:go[`Circular`]:php[`circular`]. By default, each stacked photo overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both using :rust[`overlap`]:go[`Overlap`]:php[`overlap`] and :rust[`ring`]:go[`Ring`]:php[`ring`]. The ring may be between 0 and 8 pixels wide:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/icon-column/image-column-9]{meta='preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/icon-column/image-column-9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/icon-column/image-column-9]{meta='title="app/Admin/ProductResource.php"'}

### Wrapping onto another line

If you want to see each photo in full, you may let them continue on another line using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/wrap]{meta='preview="Aria Wireless Headphones beside three square thumbnails, with two on the first line and one below."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/wrap]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/wrap]{meta='title="app/Admin/ProductResource.php"'}

## Choosing the photo on a card [#card_image]

When the table shows [cards](columns.md#cards), a card uses the first image column that isn't hidden by default. If you choose which columns appear on the card, give the image a place too. The :rust[`card_image`]:go[`CardImage`]:php[`cardImage`] method puts the first photo beside the title:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/card]{meta='preview="Photos and the name Aria Wireless Headphones. On a narrow screen, the first photo sits beside the name on a card."'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/card]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/card]{meta='title="app/Admin/ProductResource.php"'}

## Opening the photos

You may let your team open a photo in full size over the list using :rust[`openable`]:go[`Openable`]:php[`openable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/openable]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/openable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/openable]{meta='title="app/Admin/ProductResource.php"'}

A click on a photo then opens the photo and not the record. In the viewer, your team may zoom in, download the photo and walk through the others of the same row with the arrow keys. A stack of photos opens at the first one. The [file entry](../infolists/file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. This costs one read from the disk for each photo in the list, so show fewer rows on a page if the disk is remote.

This method needs a disk or a visibility. The panel won't start without one.

## Linking the photos

You may link the photos to an address using :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`]. Here, they lead to the product's page in the store:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/image_column.rs#tables/image-column/url]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/icon-column/image-column/admin/columns.go#tables/image-column/url]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/image-column.php#tables/image-column/url]{meta='title="app/Admin/ProductResource.php"'}

To keep the list open, add :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`]. If a row should keep its usual link, return :rust[`None`]:go[an empty string]:php[`null`].

A screen reader names the link after the photos, so describe them rather than marking them as decorative. A linked photo can't be :rust[`openable`]:go[`Openable`]:php[`openable`] too, since a click would have to do both. Otherwise, the panel won't start.

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Images | `ImageColumn::new` | `NewImageColumn` | `ImageColumn::make` | Read one image or a list. |
| Images from elsewhere | `ImageColumn::related` | `NewRelatedImageColumn` | `ImageColumn::loaded` | Load the images of a page in one call. |
| Description | `alt`, `decorative` | `Alt`, `Decorative` | `alt`, `decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Fallback | `default_url` | `DefaultURL` | `defaultUrl` | Show an image when the field is empty. |
| Dimensions | `image_height`, `image_width`, `image_size` | `ImageHeight`, `ImageWidth`, `ImageSize` | `imageHeight`, `imageWidth`, `imageSize` | Set one or both dimensions in pixels. |
| Shape | `square`, `circular` | `Square`, `Circular` | `square`, `circular` | Crop images to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | `stacked`, `overlap`, `ring` | Overlap photos and set the space around each one. |
| Limit | `limit` | `Limit` | `limit` | Show the first photos and count the rest. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let images continue on another line. |
| Viewer | `openable` | `Openable` | `openable` | Open a photo over the list. |
| Links | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | `urlUsing`, `openUrlInNewTab` | Link the photos of each record. |
| Card | `card_image` | `CardImage` | `cardImage` | Use the first image beside the card title. |
