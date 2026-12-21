---
title: ImageEntry
description: Display images from URLs or storage disks, with text alternatives, sizing, crops and list layouts.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - forms/file-upload
  - deployment/files
  - testing/resources
prerequisites:
  - infolists
filament: ImageEntry
---

`ImageEntry` displays one photo or a list of photos on a record's View page.

## Usage

Build an `*entries.Infolist` that reads a product's `Images` from the public disk. The stack spans the grid and shows up to four photos at 96 pixels high. An empty gallery shows **No photos**.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, or a `*string` for a nullable column, which holds one image's URL or path, and a list field such as a `db.JSON[[]string]` or a pointer to one, which holds several.

**Checked at boot:** that the entry describes its images with `Alt` or marks them `Decorative`, that it sits in the resource's infolist, the width of a stack's ring, and that `CheckFileExistence` has a disk to read. Use [FileUpload](../forms/file-upload.md) for images on an editable form.

<details>
<summary>An <code>ImageEntry</code> without <code>Alt</code> or <code>Decorative</code></summary>

`laravel.New` returns, for Shop's products whose infolist shows their photos as its second component and describes them neither way:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 2: the images entry's images have no text alternative: describe them with Alt, or mark them Decorative
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Text alternative](#alt) | `Alt` | `string` or an `i18n.Label` | Describes each photo. |
| [Decorative images](#decorative) | `Decorative` | None | Gives redundant images empty alternative text. |
| [Storage disk](#disk) | `Disk` | A disk's name | Resolves paths on a named disk. |
| [File visibility](#visibility) | `Visibility` | `schema.FileVisibility` | Chooses public or signed links. |
| [Missing file checks](#check_file_existence) | `CheckFileExistence` | None | Skips files missing from storage. |
| [Fallback image](#default_url) | `DefaultURL` | A URL | Shows an image when the entry has none. |
| [Size](#size) | `Size` | `uint16` | Sets the height in CSS pixels. |
| [Image width](#image_width) | `ImageWidth` | `uint16` | Sets the width in CSS pixels. |
| [Circular crop](#circular) | `Circular` | None | Displays a circle. |
| [Square crop](#square) | `Square` | None | Displays a square. |
| [Image stack](#stacked) | `Stacked` | None | Overlaps photos in a list. |
| [Visible value limit](#limit) | `Limit` | `int` | Shows the first images and counts the rest. |
| [Stack ring](#ring) | `Ring` | `uint8` | Sets the ring's thickness. |
| [Stack overlap](#overlap) | `Overlap` | `uint8` | Sets how far photos overlap. |
| [Wrapping](#wrap) | `Wrap` | None | Allows another line of images. |

[Entry basics](entry-basics.md) covers the label, the empty message and the grid placement.

## Text alternatives

Choose the alternative by what the photo tells the reader.

### Text alternative [#alt]

`ImageEntry.Alt` gives one description to every image of the entry, so in a list choose words that fit each photo. A label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog) describes them in the reader's language.

[`ImageEntry.Alt` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Alt)

### Decorative images [#decorative]

When the text nearby already says what the image shows, `Decorative()` gives it an empty alternative, and assistive technology skips it. This entry shows the first product photo beside the product's name.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/4]{meta='title="admin/products.go"'}

[`ImageEntry.Decorative` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Decorative)

## Files on a disk

Without a disk or a visibility, the entry treats its strings as URLs. With either, the server turns the paths into URLs while it prepares the record.

### Storage disk [#disk]

Add this entry to the product infolist to read the same `public` disk as the upload field. That disk gives public URLs. Any other disk gives signed links that last 30 minutes.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/5]{meta='title="admin/products.go"'}

[`ImageEntry.Disk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Disk)

### File visibility [#visibility]

`Visibility` takes `schema.FileVisibilityPublic` or `schema.FileVisibilityPrivate` and overrides how the URLs are made. With a visibility alone, the entry reads the application's default disk. [Store uploads and generated files](../deployment/files.md) covers the storage's own permissions.

[`ImageEntry.Visibility` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Visibility)

### Missing file checks [#check_file_existence]

`CheckFileExistence()` leaves missing photos out of a list. A missing single photo falls back to the default image or the placeholder. Each path costs one storage lookup.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/6]{meta='title="admin/products.go"'}

The check reads the entry's disk, so the panel fails to boot when the entry has no `Disk` or `Visibility`:

```text
the images entry checks its images' files, which it reads from no disk: call Disk
```

[`ImageEntry.CheckFileExistence` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.CheckFileExistence)

### Fallback image [#default_url]

Point `DefaultURL` at an image that the browser can load. This product entry uses `/images/no-photo.svg` when there's no photo to show.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/7]{meta='title="admin/products.go"'}

[`ImageEntry.DefaultURL` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.DefaultURL)

## Size and shape

### Size

`Size` sets each image's height in CSS pixels. The default is 128, and the gallery in [Usage](#usage) uses 96.

[`ImageEntry.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Size)

### Image width [#image_width]

`ImageWidth` fixes the width. Leave it unset to keep an uncropped image's proportions at the chosen height.

[`ImageEntry.ImageWidth` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.ImageWidth)

### Circular crop [#circular]

`Circular()` makes a round thumbnail. The crop changes the display alone.

[`ImageEntry.Circular` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Circular)

### Square crop [#square]

`Square()` gives thumbnails one shape when the source images have different proportions.

[`ImageEntry.Square` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Square)

## Lists

These options apply to a list of paths or URLs.

### Image stack [#stacked]

`Stacked()` overlaps neighboring photos. A ring in the background color separates their edges.

[`ImageEntry.Stacked` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Stacked)

### Visible value limit [#limit]

`Limit(4)` shows the first four photos and a count of the others. The stored list stays whole.

[`ImageEntry.Limit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Limit)

### Stack ring [#ring]

`Ring` takes a thickness from 0 to 8 CSS pixels, and defaults to 2. A wider ring fails the boot with `a stacked image's ring is at most 8 pixels wide, not 9`. This entry pairs a 3-pixel ring with circular photos.

::include[../../../go/examples/shop/docs/infolists/image-entry/admin/products.go#infolists/image-entry/8]{meta='title="admin/products.go"'}

[`ImageEntry.Ring` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Ring)

### Stack overlap [#overlap]

`Overlap` sets how far each photo covers the one before it, 8 CSS pixels by default. The stack above uses 12.

[`ImageEntry.Overlap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Overlap)

### Wrapping [#wrap]

`Wrap()` continues the list of images on another line when it runs out of space.

[`ImageEntry.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ImageEntry.Wrap)

## Testing

The [View test](../testing/resources.md) stores `products/headphones.jpg` in a product's list of photos and opens the product by its slug. It checks that the record's first image is that path's URL on the public disk. For private files, check for a resolved URL rather than a signature, which changes with each request.

::include[../../../go/examples/shop/docs/infolists/image-entry/tests/products_test.go#infolists/image-entry/9]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Reference: [ImageColumn](../../tables/icon-column.md#image-column)
- Testing: [Test resource pages and writes](../testing/resources.md)
