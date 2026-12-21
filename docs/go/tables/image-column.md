---
title: ImageColumn
description: Display images from URLs or disk paths with accessible descriptions, sizing and list layouts.
type: reference
related:
  - tables/column-basics
  - forms/file-upload
  - deployment/files
  - infolists/icon-entry
  - testing/tables
prerequisites:
  - tables
filament: ImageColumn
---

`ImageColumn` shows the images that a record stores as URLs or as paths on a disk.

## Usage

In the products' `Table`, describe the photos, read their paths from the public disk, and show at most three of them, square, as a stack.

::include[../../../go/examples/shop/docs/tables/image-column/admin/products.go#tables/image-column/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, or a `*string` for a nullable column, which holds one image's URL or path, and a list field, such as a `db.JSON[[]string]` or a pointer to one, which holds several.

**Checked at boot:** the column describes its images with `Alt`, or says with `Decorative` that the row already does, one or the other. The setters of a list sit on a list column, and a stack's ring is 8 pixels wide at most.

<details>
<summary>An <code>ImageColumn</code> without <code>Alt</code> or <code>Decorative</code></summary>

`laravel.New` returns, for Shop's products with a column of their photos that describes neither:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: the images column's images have no text alternative: call Alt, or Decorative for images that the row already describes
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Text alternative](#alt) | `Alt` | `string` or an `i18n.Label` | Describes the images for screen readers. |
| [Decorative images](#decorative) | `Decorative` | None | Marks the images as adding nothing to the row. |
| [Storage disk](#disk) | `Disk` | A disk's name | Reads the images from files on a disk. |
| [File visibility](#visibility) | `Visibility` | `schema.FileVisibility` | Serves the files at public or signed URLs. |
| [Fallback image](#default_url) | `DefaultURL` | A URL | Shows an image for records without one. |
| [Image height](#image_height) | `ImageHeight` | `int64` pixels | Sets the images' height, 40 by default. |
| [Image width](#image_width) | `ImageWidth` | `int64` pixels | Sets the images' width. |
| [Image dimensions](#image_size) | `ImageSize` | `int64` pixels | Sets both. |
| [Circular crop](#circular) | `Circular` | None | Crops the images round. |
| [Square crop](#square) | `Square` | None | Crops the images square. |
| [Image stack](#stacked) | `Stacked` | None | Overlaps a list's images. |
| [Stack overlap](#overlap) | `Overlap` | `int64` pixels | Sets how far each stacked image overlaps the last. |
| [Stack ring](#ring) | `Ring` | `int64` pixels | Sets the ring that keeps stacked images apart. |
| [Visible value limit](#limit) | `Limit` | `int64` | Shows that many images, then the count of the others. |
| [Wrapping](#wrap) | `Wrap` | None | Wraps a list's images onto more lines. |
| [Card image](#card_image) | `CardImage` | None | Leads a phone's card with the first image. |
| [Sorting](#sortable) | `Sortable` | None | Lets users sort by the column. |

`Label` names the column. The setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## Describing the images

### Text alternative [#alt]

`Alt` describes what the images are for, and applies to every image of the column, each item of a list included. A label of your [catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog) describes them in the reader's language. A column takes `Alt` or `Decorative`, and both fail the boot, as neither does.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/3]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Alt)

### Decorative images [#decorative]

`Decorative` gives the images an empty text alternative, for a column whose row already says what they show, such as a product's cover beside its name.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/4]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Decorative)

## Where the images come from

### Storage disk [#disk]

`Disk` reads the values as paths on the named disk, and the list sends each image's URL in the path's place. The `public` disk gives public URLs. Any other disk gives signed URLs that last 30 minutes, for a record that the user may view alone, unless `Visibility` says otherwise. Without `Disk` or `Visibility`, the values are the images' URLs.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/5]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Disk)

### File visibility [#visibility]

`Visibility` chooses public URLs with `schema.FileVisibilityPublic`, or signed ones with `schema.FileVisibilityPrivate`, whatever the disk. This declaration asks for public URLs on the `s3` disk. The [file upload field](../../forms/file-upload.md) takes the same `schema.FileVisibility`.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/6]{meta='title="admin/products.go"'}

`Visibility` without `Disk` reads the paths on the application's default disk.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Visibility)

### Fallback image [#default_url]

`DefaultURL` shows the image at its URL for a record without one. Without it, the cell shows the column's empty state.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/7]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.DefaultURL)

## Size and shape

### Image height [#image_height]

`ImageHeight` sets each image's height in CSS pixels, 40 by default.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageHeight)

### Image width [#image_width]

`ImageWidth` sets each image's width in CSS pixels. Without it, an image that isn't cropped keeps its proportions at the column's height.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageWidth)

### Image dimensions [#image_size]

`ImageSize` sets the width and the height to the same number of CSS pixels, which gives images of different shapes one box.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/8]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageSize)

### Circular crop [#circular]

`Circular` crops each image to a circle as it shows. The stored image stays as it is.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Circular)

### Square crop [#square]

`Square` crops each image to a square, which lines up photos of different proportions in a row or a list.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Square)

## Several images

The setters of this section apply to a list column alone. On a column of one image, they fail the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: the manual column shows one image, a *string, which Stacked, Limit, Ring, Overlap and Wrap don't apply to: use a list column
```

### Image stack [#stacked]

`Stacked` overlaps the images of a list, each with a ring of the background's color that keeps their edges apart.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Stacked)

### Stack overlap [#overlap]

`Overlap` sets how far each stacked image overlaps the one before it, in CSS pixels, 8 by default.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Overlap)

### Stack ring [#ring]

`Ring` sets the width of the ring around each stacked image, from 0 to 8 CSS pixels, 2 by default. A wider ring fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: the images column's ring is 9 pixels wide: a stacked image's ring is at most 8
```

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/9]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Ring)

### Visible value limit [#limit]

`Limit` shows the first images of a list and the count of the others. The record keeps every path.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Limit)

### Wrapping [#wrap]

`Wrap` lets a list's images continue on more lines where the cell is narrow, in place of one line.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Wrap)

## On a phone

### Card image [#card_image]

`CardImage` shows the column's first image at the start of the record's card, which a phone shows in place of the row. The image sits in a box of the column's size, which keeps its place where a record has no image or its image fails to load, so the lines of every card start together. Without a role on any column, the first image column that isn't hidden at first takes this place. [Lay out a table on every screen](layout.md#choose-what-a-card-shows) covers the card's other places.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.CardImage)

## Sorting

### Sorting [#sortable]

`Sortable` lets the header and **Sort by** order the list by the stored value. [Sort a table](sort.md) covers the sort's levels.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Sortable)

## Testing

Read an image's URL from the list's `records` prop, which holds the URL that the disk gives in place of the stored path. A private image's URL is signed for each request, so check its path and not the whole URL. Shop's products' list shows their photos as the Usage sample does, and the test searches for its product to keep it on the first page.

::include[../../../go/examples/shop/docs/tables/image-column/tests/products_test.go#tables/image-column/10]{meta='title="tests/products_test.go"'}

[Test tables](../testing/tables.md) covers the list's other assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [FileUpload](../../forms/file-upload.md)
- Reference: [ImageEntry](../../infolists/icon-entry.md#image-entry)
- Testing: [Test tables](../testing/tables.md)
