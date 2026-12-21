---
title: ImageEntry
description: Display images from URLs or storage disks, with text alternatives, sizing, crops and list layouts.
type: reference
related:
  - infolists/entry-basics
  - tables/image-column
  - forms/file-upload
  - deployment/files
  - testing/resources
prerequisites:
  - infolists
filament: ImageEntry
---

`ImageEntry` displays one photo or a list of photos on a record's View page.

## Usage

Build an `Infolist<Product>` that reads `Product::images` from the public disk. The stack spans the grid and shows up to four photos at 96 pixels high. An empty gallery shows **No photos**.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** `String`, `Json<Vec<String>>` and their optional forms. Each string holds a direct URL or a storage path.

**Compiles only on:** a `FilePath` value with the entry in the `Described` state. Choose `alt` or `decorative` to reach that state. Use [FileUpload](../forms/file-upload.md) for images on an editable form.

<details>
<summary>Why a disk alone doesn't describe the image</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/image_entry/usage_2.rs#infolists/image-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: `halogen::entries::ImageEntry<app::models::Product, Option<laravel::db::json::Json<Vec<String>>>>` isn't a component of an `Infolist<app::models::Product>`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Text alternative](#alt) | `alt` | `impl Into<Label>` | Describes each photo. |
| [Decorative images](#decorative) | `decorative` | None | Gives redundant images empty alternative text. |
| [Storage disk](#disk) | `disk` | a disk's name | Resolves paths on a named disk. |
| [File visibility](#visibility) | `visibility` | `FileVisibility` | Chooses public or signed links. |
| [Missing file checks](#check_file_existence) | `check_file_existence` | None | Skips files missing from storage. |
| [Fallback image](#default_url) | `default_url` | a URL | Shows an image when the entry has none. |
| [Size](#size) | `size` | `u16` | Sets the height in CSS pixels. |
| [Image width](#image_width) | `image_width` | `u16` | Sets the width in CSS pixels. |
| [Circular crop](#circular) | `circular` | None | Displays a circle. |
| [Square crop](#square) | `square` | None | Displays a square. |
| [Image stack](#stacked) | `stacked` | None | Overlaps photos in a list. |
| [Visible value limit](#limit) | `limit` | `u32` | Shows the first images and counts the rest. |
| [Stack ring](#ring) | `ring` | `u8` | Sets the ring's thickness. |
| [Stack overlap](#overlap) | `overlap` | `u8` | Sets how far photos overlap. |
| [Wrapping](#wrap) | `wrap` | None | Allows another line of images. |

Use [entry options](entry-basics.md) for a label, empty message and grid placement.

## Text alternatives

Choose the alternative according to what the photo tells the reader.

### Text alternative [#alt]

`ImageEntry::alt` supplies one description for all images in the entry. In a list, choose wording that applies to every photo. A [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog) describes them in the reader's language.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.alt)

### Decorative images [#decorative]

If nearby text already conveys the image's meaning, use `decorative()` for empty alternative text. This component shows only the first product photo.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/4]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.decorative)

## Files on a disk

Without storage settings, the entry treats strings as URLs. When you supply a disk or visibility, the server resolves paths while preparing the record.

### Storage disk [#disk]

Add this entry to the product infolist's component tuple to read the same `public` disk as the upload field. That disk produces public URLs. Other disks default to signed links lasting 30 minutes.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/5]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.disk)

### File visibility [#visibility]

Set `visibility` to `FileVisibility::Public` or `FileVisibility::Private` to override URL generation. With visibility alone the application uses its default disk. Check [storage permissions](../deployment/files.md) separately.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.visibility)

### Missing file checks [#check_file_existence]

Use `check_file_existence()` to leave missing photos out of a list. A missing single photo falls back to the default image or placeholder. Budget one storage lookup per path. The option doesn't check direct URLs.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/6]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.check_file_existence)

### Fallback image [#default_url]

Point `default_url` at an image the browser can load. This product entry uses `/images/no-photo.svg` when there's no photo to show.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/7]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.default_url)

## Size and shape

### Size

`size` sets the height of each image in CSS pixels. The default is 128. The gallery in [Usage](#usage) reduces it to 96.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.size)

### Image width [#image_width]

Set `image_width` for a fixed width. Leave it unset to keep the proportions of an uncropped image at the chosen height.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.image_width)

### Circular crop [#circular]

Use `circular()` for a round thumbnail. Cropping affects the display only.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.circular)

### Square crop [#square]

Use `square()` for equally shaped thumbnails when the source images have different proportions.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.square)

## Lists

Bind these options to a list of paths or URLs.

### Image stack [#stacked]

`stacked()` overlaps neighboring photos. A ring in the background color separates their edges.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.stacked)

### Visible value limit [#limit]

`limit(4)` shows the first four photos and a count for any others. It leaves the stored list intact.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.limit)

### Stack ring [#ring]

Choose a `ring` thickness from 0 to 8 CSS pixels. The default is 2. Larger values panic with `a stacked image's ring is at most 8 pixels wide`. This component combines a 3-pixel ring with circular photos.

::include[../../../rust/examples/shop/docs/infolists/src/image_entry.rs#infolists/image-entry/8]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.ring)

### Stack overlap [#overlap]

`overlap` controls how far each photo covers its predecessor. The stack above uses 12 CSS pixels. The default is 8.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.overlap)

### Wrapping [#wrap]

Use `wrap()` to continue the image list on another line when it runs out of space.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.wrap)

## Testing

The [View test](../testing/resources.md) stores `products/headphones.jpg` in a JSON list and requests the product by slug. It checks that the response contains `record.images.0`. For private files, check for a resolved URL without hard-coding a signature that varies by request.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/image_entry.rs#infolists/image-entry/9]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
