---
title: Image Entry
description: Show a record's photos from a disk or a URL, size, crop and stack them, and open them over the page.
type: reference
related:
  - infolists/entries
  - infolists/file-entry
  - tables/image-column
  - forms/file-upload
filament: ImageEntry
api:
  rust: halogen::entries::ImageEntry
  go: halogenhq.dev/halogen/entries.ImageEntry
---

## Introduction

An image entry shows a photo or a list of photos. Pass the field that holds them to :rust[`ImageEntry::new`]:go[`entries.NewImageEntry`] and say which disk the files are on using :rust[`disk`]:go[`Disk`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-5]{meta='title="src/admin/resources/products.rs" preview="A photo of headphones."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-5]{meta='title="admin/products.go"'}

Leave out the disk if the field already holds URLs. If it's empty, the entry shows its [placeholder](entries.md#explaining-a-value).

An image entry only works in an infolist. In a form, a [file upload](../forms/file-upload.md) shows the photos your team has uploaded.

## Describing the photos

A screen reader announces the text you pass to :rust[`alt`]:go[`Alt`] in place of each photo. If the text around a photo already says what it shows, use :rust[`decorative`]:go[`Decorative`] to let screen readers skip it:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-4]{meta='title="src/admin/resources/products.rs" preview="One photo of headphones followed by a count of two more."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-4]{meta='title="admin/products.go"'}

Every image entry needs one of the two.

:::rust
Until you call one, the compiler won't accept the entry:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/image_entry_usage_2.rs#infolists/icon-entry/image-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: `halogen::entries::ImageEntry<app::models::Product, Option<laravel::db::json::Json<Vec<String>>>>` isn't a component of an `Infolist<app::models::Product>`
```
:::

:::go
Halogen checks this when the panel registers.
:::

## Choosing the kind of URL

A file upload saves a path, and Halogen turns it into a URL. Use the same disk as the upload. By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes.

If you keep public photos on another disk, you may ask for public URLs using :rust[`visibility`]:go[`Visibility`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/visibility]{meta='title="admin/products.go"'}

If you set the visibility without naming a disk, Halogen uses the default disk.

### Skipping missing files

A photo may be gone from the disk while its path is still on the record. Use :rust[`check_file_existence`]:go[`CheckFileExistence`] to leave such photos out:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-6]{meta='title="admin/products.go"'}

Halogen looks up each path on the disk every time the page opens, which takes time on a remote disk. The check needs a disk or a visibility. :rust[It does nothing without one.]:go[The panel fails to start without one.]

### Showing a fallback image

If no photo is left to show, you may show a stand-in using :rust[`default_url`]:go[`DefaultURL`]. Here, :rust[`NO_PHOTO_URL`]:go[`noPhotoURL`] holds a URL such as `/images/no-photo.svg`:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-7]{meta='title="src/admin/resources/products.rs" preview="A gray picture of mountains in place of the photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-7]{meta='title="admin/products.go"'}

## Sizing the photos

By default, photos are 128 pixels tall and keep their proportions. You may set another height using :rust[`size`]:go[`Size`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/size]{meta='title="src/admin/resources/products.rs" preview="Three small photos, each 64 pixels tall."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/size]{meta='title="admin/products.go"'}

To give every photo the same width too, use :rust[`image_width`]:go[`ImageWidth`]. Halogen crops a photo that doesn't fit:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/width]{meta='title="src/admin/resources/products.rs" preview="Two wide photos, each 128 by 64 pixels, cropped at the top and bottom."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/width]{meta='title="admin/products.go"'}

### Cropping to a shape

You may crop each photo to a square using :rust[`square`]:go[`Square`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/square]{meta='title="src/admin/resources/products.rs" preview="Two square photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/square]{meta='title="admin/products.go"'}

To crop them to circles, use :rust[`circular`]:go[`Circular`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/circular]{meta='title="src/admin/resources/products.rs" preview="Two round photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/circular]{meta='title="admin/products.go"'}

## Showing several photos

If a product has many photos, you may overlap them using :rust[`stacked`]:go[`Stacked`]. The :rust[`limit`]:go[`Limit`] method shows the first few and counts the others:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-1]{meta='title="src/admin/resources/products.rs" preview="Two overlapping photos followed by a count of one more."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-1]{meta='title="admin/products.go"'}

:::rust
Both methods need a list. The compiler rejects them on a column that holds one photo.
:::

By default, each photo overlaps the last by 8 pixels and has a 2-pixel ring around it. You may change both using :rust[`overlap`]:go[`Overlap`] and :rust[`ring`]:go[`Ring`]. The ring may be between 0 and 8 pixels wide:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-8]{meta='title="src/admin/resources/products.rs" preview="Two round photos overlapping by 12 pixels, each with a 3-pixel ring."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-8]{meta='title="admin/products.go"'}

### Wrapping onto another line

By default, photos stay on one line. If you want to see each of them in full, use :rust[`wrap`]:go[`Wrap`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/wrap]{meta='title="src/admin/resources/products.rs" preview="Three photos that continue on another line in a narrow container."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/wrap]{meta='title="admin/products.go"'}

## Opening the photos

You may let your team open a photo in full size over the page using :rust[`openable`]:go[`Openable`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/openable]{meta='title="src/admin/resources/products.rs" preview="A photo of headphones open in a viewer over the page, with buttons to zoom, download it and go to the next of three photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/openable]{meta='title="admin/products.go"'}

In the viewer, they may zoom in, download the photo and walk through the others with the arrow keys. A stack of photos opens at the first one. If the entry has a limit, the viewer also shows the photos that the entry only counts. The [file entry](file-entry.md#opening-a-file) opens its files in the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. An SVG shows in the entry as usual, but doesn't open.

This method needs a disk or a visibility, and works on the View page. The panel won't start if you use it in a table row's infolist or an action's modal, or on an entry that is also a link.

## Available methods

An image entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Photos | `ImageEntry::new` | `NewImageEntry` | Read one image or a list. |
| Description | `alt`, `decorative` | `Alt`, `Decorative` | Describe the photos or let screen readers skip them. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | Choose a disk and public or signed URLs. |
| Missing files | `check_file_existence` | `CheckFileExistence` | Leave out photos that aren't on the disk. |
| Fallback | `default_url` | `DefaultURL` | Show an image when there's no photo. |
| Dimensions | `size`, `image_width` | `Size`, `ImageWidth` | Set the height and width in pixels. |
| Shape | `square`, `circular` | `Square`, `Circular` | Crop the photos to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | Overlap the photos and set the space around each. |
| Limit | `limit` | `Limit` | Show the first photos and count the others. |
| Wrapping | `wrap` | `Wrap` | Let the photos continue on another line. |
| Viewer | `openable` | `Openable` | Open a photo over the page. |
