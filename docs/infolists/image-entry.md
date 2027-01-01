---
title: Image Entry
description: Show a record's photos from a disk, a URL or a plugin's table, size, crop and stack them, and open them over the page.
---

## Introduction

An image entry shows a photo or a list of photos. Pass the field that holds them to :rust[`ImageEntry::new`]:go[`entries.NewImageEntry`]:php[`ImageEntry::make`] and name the files' disk using :rust[`disk`]:go[`Disk`]:php[`disk`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-5]{meta='title="src/admin/resources/products.rs" preview="A photo of headphones."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/photos/admin/resource.go#infolists/icon-entry/image-entry-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Infolists/ImageEntry/ProductResource.php#infolists/icon-entry/image-entry-5]{meta='title="app/Admin/ProductResource.php"'}

If the field already holds URLs, leave out the disk. If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value).

:rust[An image entry only works in an infolist. In a form, a]:go[An image entry only works in an infolist. In a form, a]:php[To let your team change the photos, use a] [file upload](../forms/file-upload.md):rust[ shows the photos your team has uploaded.]:go[ shows the photos your team has uploaded.]:php[ in the form.]

## Describing the photos

A screen reader can't see a photo. It announces the text you pass to :rust[`alt`]:go[`Alt`]:php[`alt`] instead. If the text around a photo already says what it shows, use :rust[`decorative`]:go[`Decorative`]:php[`decorative`] to let screen readers skip it:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-4]{meta='title="src/admin/resources/products.rs" preview="One photo of headphones followed by a count of two more."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/icon-entry/image-entry-4]{meta='title="app/Admin/ProductResource.php"'}

Every image entry over a field of the model needs one of the two.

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

:::php
Halogen checks this when the panel starts.
:::

## Choosing the kind of URL

A file upload saves a path, and Halogen turns it into a URL. Use the same disk as the upload. :rust[By default, files on the `public` disk have public URLs.]:go[By default, files on the `public` disk have public URLs.]:php[By default, files on a disk whose `visibility` is `public` in `config/filesystems.php` have public URLs.] On other disks, Halogen signs URLs that last 30 minutes.

If you keep public photos on another disk, you may ask for public URLs using :rust[`visibility`]:go[`Visibility`]:php[`visibility`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/visibility]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/visibility]{meta='title="app/Admin/ProductResource.php"'}

If you set the visibility without naming a disk, Halogen uses the default disk.

### Skipping missing files

A photo may be gone from the disk while its path is still on the record. You may leave such photos out using :rust[`check_file_existence`]:go[`CheckFileExistence`]:php[`checkFileExistence`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/icon-entry/image-entry-6]{meta='title="app/Admin/ProductResource.php"'}

Halogen looks up each path on the disk every time the page opens, which takes time on a remote disk. The check needs a disk or a visibility, and the panel fails to start without one.

### Showing a fallback image

If there's no photo to show, you may show a stand-in using :rust[`default_url`]:go[`DefaultURL`]:php[`defaultUrl`]. Here, :rust[`NO_PHOTO_URL`]:go[`noPhotoURL`]:php[`$noPhoto`] holds a URL such as `/images/no-photo.svg`:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-7]{meta='title="src/admin/resources/products.rs" preview="A gray picture of mountains in place of the photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/icon-entry/image-entry-7]{meta='title="app/Admin/ProductResource.php"'}

## Showing photos that a plugin stores [#related]

A [plugin](../plugins/index.md) or a [field of your own](../customization/custom-components.md#storing-a-value-in-another-table) may keep the photos in another table. Pass :rust[the type of the field's value and the field's name to `ImageEntry::related`, such as `ImageEntry::related::<MediaCollection<Product>>("photos")`]:go[the pointer that the field takes to `entries.NewRelatedImageEntry`, such as `entries.NewRelatedImageEntry(&p.Photos)`]:php[a name and a function to `ImageEntry::loaded`. It takes the same function as the [image column](../tables/image-column.md#related)].

:rust[The entry shows the photos to a user who may see the field. ]:go[The entry shows the photos to a user who may see the field. ]Each photo brings its own name and URL, so you don't need :rust[`alt`]:go[`Alt`]:php[`alt`] or a disk. A file without a URL, such as a PDF, shows as an icon.

A photo may also have a caption, such as who took it. Set the :rust[`caption` of its `NamedImage`]:go[`Caption` of its `schema.NamedImage`]:php[`caption` of its `NamedImage`], and the entry shows it under the photo. Photos that you [stack](#showing-several-photos) show no captions.

## Sizing the photos

By default, photos are 128 pixels tall and keep their proportions. You may set another height using :rust[`size`]:go[`Size`]:php[`size`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/size]{meta='title="src/admin/resources/products.rs" preview="Three small photos, each 64 pixels tall."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/size]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/size]{meta='title="app/Admin/ProductResource.php"'}

To give every photo the same width too, use :rust[`image_width`]:go[`ImageWidth`]:php[`imageWidth`]. Halogen crops a photo that doesn't fit:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/width]{meta='title="src/admin/resources/products.rs" preview="Two wide photos, each 128 by 64 pixels, cropped at the top and bottom."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/width]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/width]{meta='title="app/Admin/ProductResource.php"'}

### Cropping to a shape

You may crop each photo to a square using :rust[`square`]:go[`Square`]:php[`square`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/square]{meta='title="src/admin/resources/products.rs" preview="Two square photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/square]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/square]{meta='title="app/Admin/ProductResource.php"'}

To crop them to circles, use :rust[`circular`]:go[`Circular`]:php[`circular`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/circular]{meta='title="src/admin/resources/products.rs" preview="Two round photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/circular]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/circular]{meta='title="app/Admin/ProductResource.php"'}

## Showing several photos

If a product has many photos, you may overlap them using :rust[`stacked`]:go[`Stacked`]:php[`stacked`]. To show the first few and count the others, use :rust[`limit`]:go[`Limit`]:php[`limit`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-1]{meta='title="src/admin/resources/products.rs" preview="Two overlapping photos followed by a count of one more."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/icon-entry/image-entry-1]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Both methods need a list. The compiler rejects them on a column that holds one photo.
:::

By default, each photo overlaps the last by 8 pixels and has a 2-pixel ring around it. You may change both using :rust[`overlap`]:go[`Overlap`]:php[`overlap`] and :rust[`ring`]:go[`Ring`]:php[`ring`]. The ring may be between 0 and 8 pixels wide:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/icon-entry/image-entry-8]{meta='title="src/admin/resources/products.rs" preview="Two round photos overlapping by 12 pixels, each with a 3-pixel ring."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/icon-entry/image-entry-8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/icon-entry/image-entry-8]{meta='title="app/Admin/ProductResource.php"'}

### Wrapping onto another line

By default, photos stay on one line. If you want to see each of them in full, use :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/wrap]{meta='title="src/admin/resources/products.rs" preview="Three photos that continue on another line in a narrow container."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/wrap]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/wrap]{meta='title="app/Admin/ProductResource.php"'}

## Opening the photos

You may let your team open a photo in full size over the page using :rust[`openable`]:go[`Openable`]:php[`openable`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/image_entry.rs#infolists/image-entry/openable]{meta='title="src/admin/resources/products.rs" preview="A photo of headphones open in a viewer over the page, with buttons to zoom, download it and go to the next of three photos."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/image_entry.go#infolists/image-entry/openable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/image-entry.php#infolists/image-entry/openable]{meta='title="app/Admin/ProductResource.php"'}

In the viewer, they may zoom in, download the photo and walk through the others with the arrow keys. A stack of photos opens at the first one. If the entry has a limit, the viewer also shows the photos beyond it. The [file entry](file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. An SVG shows in the entry as usual, but doesn't open.

This method needs a disk or a visibility, and the panel won't start without one.

:::rust
It works on the View page only. The panel won't start if you use it in a table row's infolist or an action's modal, or on an entry that is also a link.
:::

:::go
It works on the View page only. The panel won't start if you use it in a table row's infolist or an action's modal, or on an entry that is also a link.
:::

## Available methods

An image entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Photos | `ImageEntry::new` | `NewImageEntry` | `ImageEntry::make` | Read one image or a list. |
| Photos of a plugin | `ImageEntry::related` | `NewRelatedImageEntry` | `ImageEntry::loaded` | Show photos that another table or service holds. |
| Description | `alt`, `decorative` | `Alt`, `Decorative` | `alt`, `decorative` | Describe the photos or let screen readers skip them. |
| Storage | `disk`, `visibility` | `Disk`, `Visibility` | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Missing files | `check_file_existence` | `CheckFileExistence` | `checkFileExistence` | Leave out photos that aren't on the disk. |
| Fallback | `default_url` | `DefaultURL` | `defaultUrl` | Show an image when there's no photo. |
| Dimensions | `size`, `image_width` | `Size`, `ImageWidth` | `size`, `imageWidth` | Set the height and width in pixels. |
| Shape | `square`, `circular` | `Square`, `Circular` | `square`, `circular` | Crop the photos to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | `Stacked`, `Overlap`, `Ring` | `stacked`, `overlap`, `ring` | Overlap the photos and set the space around each. |
| Limit | `limit` | `Limit` | `limit` | Show the first photos and count the others. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let the photos continue on another line. |
| Viewer | `openable` | `Openable` | `openable` | Open a photo over the page. |
