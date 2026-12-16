---
title: ImageColumn
description: Display images from URLs or disk paths with accessible descriptions, sizing and list layouts.
type: reference
related:
  - tables/column-basics
  - forms/file-upload
  - deployment/files
  - infolists/image-entry
  - testing/tables
prerequisites:
  - tables
filament: ImageColumn
---

`ImageColumn` displays stored image URLs or file paths in a table cell.

## Usage

Describe the product photos, read their paths from the public disk and show at most three of them as a stack:

::include[../../../go/examples/shop/docs/tables/image-column/admin/products.go#tables/image-column/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, or a `*string` for a nullable column, which holds one image's URL or path, and a list field, such as a `db.JSON[[]string]` or a pointer to one, which holds several.

**Checked at boot:** that the column describes its images with `Alt` or says with `Decorative` that the row already does, one or the other; that the setters of a list sit on a list column; and the width of a stack's ring.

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
| [Decorative images](#decorative) | `Decorative` | — | Marks the images as adding nothing to the row. |
| [Storage disk](#disk) | `Disk` | a disk's name | Reads the images from files on a disk. |
| [File visibility](#visibility) | `Visibility` | `schema.FileVisibility` | Serves the files at public or signed URLs. |
| [Fallback image](#default_url) | `DefaultURL` | a URL | Shows an image for records without one. |
| [Image height](#image_height) | `ImageHeight` | `int64` pixels | Sets the images' height, 40 by default. |
| [Image width](#image_width) | `ImageWidth` | `int64` pixels | Sets the images' width. |
| [Image dimensions](#image_size) | `ImageSize` | `int64` pixels | Sets both. |
| [Circular crop](#circular) | `Circular` | — | Crops the images round. |
| [Square crop](#square) | `Square` | — | Crops the images square. |
| [Image stack](#stacked) | `Stacked` | — | Overlaps a list's images. |
| [Stack overlap](#overlap) | `Overlap` | `int64` pixels | How far each stacked image overlaps the last. |
| [Stack ring](#ring) | `Ring` | `int64` pixels | The ring that sets stacked images apart. |
| [Visible value limit](#limit) | `Limit` | `int64` | Shows that many images, then the count of the others. |
| [Wrapping](#wrap) | `Wrap` | — | Wraps a list's images onto more lines. |
| [Sorting](#sortable) | `Sortable` | — | Lets users sort by the column. |

`Label` names the column; the setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table).

## Describing the images

### Text alternative [#alt]

`Alt` describes what the images are for, and applies to every image of the column, each item of a list included. A label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog) describes them in the reader's language. A column takes `Alt` or `Decorative`, and the boot stops with both, as with neither.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/3]{meta='title="admin/products.go"'}

[`ImageColumn.Alt` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Alt)

### Decorative images [#decorative]

`Decorative` gives the images an empty text alternative, for a column whose row already says what they show, such as a product's cover beside its name.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/4]{meta='title="admin/products.go"'}

[`ImageColumn.Decorative` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Decorative)

## Where the images come from

### Storage disk [#disk]

`Disk` reads the values as paths on the named disk, and the list sends each image's URL in the path's place. The disk named `public` gives public URLs; any other disk gives signed URLs that last 30 minutes, and only for a record that the user may view, unless `Visibility` says otherwise. Without `Disk` or `Visibility`, the values are the images' URLs.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/5]{meta='title="admin/products.go"'}

[`ImageColumn.Disk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Disk)

### File visibility [#visibility]

`Visibility` chooses public URLs with `schema.FileVisibilityPublic`, or signed ones with `schema.FileVisibilityPrivate`, whatever the disk; the file upload field takes the same `schema.FileVisibility`. Without `Disk`, the application's default disk holds the paths.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/6]{meta='title="admin/products.go"'}

[`ImageColumn.Visibility` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Visibility)

### Fallback image [#default_url]

`DefaultURL` shows the image at its URL for a record without one. Without it, the cell shows the column's empty state.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/7]{meta='title="admin/products.go"'}

[`ImageColumn.DefaultURL` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.DefaultURL)

## Size and shape

### Image height [#image_height]

`ImageHeight` sets each image's height in CSS pixels, 40 by default.

[`ImageColumn.ImageHeight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageHeight)

### Image width [#image_width]

`ImageWidth` sets each image's width in CSS pixels. Without it, an image that isn't cropped keeps its proportions at the column's height.

[`ImageColumn.ImageWidth` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageWidth)

### Image dimensions [#image_size]

`ImageSize` sets the width and the height to the same number of CSS pixels, which gives images of different shapes one box.

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/8]{meta='title="admin/products.go"'}

[`ImageColumn.ImageSize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.ImageSize)

### Circular crop [#circular]

`Circular` crops each image to a circle as it shows. The stored image stays as it is.

[`ImageColumn.Circular` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Circular)

### Square crop [#square]

`Square` crops each image to a square, which lines up photos of different proportions in a row or a list.

[`ImageColumn.Square` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Square)

## Several images

The setters of this section apply to a list column alone. On a column of one image, the boot stops:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: the manual column shows one image, a *string, which Stacked, Limit, Ring, Overlap and Wrap don't apply to: use a list column
```

### Image stack [#stacked]

`Stacked` overlaps the images of a list, each with a ring of the background's color that keeps their edges apart.

[`ImageColumn.Stacked` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Stacked)

### Stack overlap [#overlap]

`Overlap` sets how far each stacked image overlaps the one before it, in CSS pixels, 8 by default.

[`ImageColumn.Overlap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Overlap)

### Stack ring [#ring]

`Ring` sets the width of the ring around each stacked image, from 0 to 8 CSS pixels, 2 by default. A wider ring stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: the images column's ring is 9 pixels wide: a stacked image's ring is at most 8
```

::include[../../../go/examples/shop/docs/tables/image-column/admin/columns.go#tables/image-column/9]{meta='title="admin/products.go"'}

[`ImageColumn.Ring` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Ring)

### Visible value limit [#limit]

`Limit` shows the first images of a list and the count of the others. The record keeps every path.

[`ImageColumn.Limit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Limit)

### Wrapping [#wrap]

`Wrap` lets a list's images continue on more lines where the cell is narrow, rather than keeping them on one.

[`ImageColumn.Wrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Wrap)

## Sorting

### Sorting [#sortable]

`Sortable` lets the header and the **Sort by** menu sort the list by the stored value. The server takes only the sorts that the table declares.

[`Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ImageColumn.Sortable)

## Testing

Read an image's URL from the list's `records` prop, which holds the URL that the disk gives in place of the stored path. A private image's URL is signed for each request, so check its path rather than the whole URL. Shop's products list shows their photos as the Usage sample does, and the test searches for its product to keep it on the first page.

::include[../../../go/examples/shop/docs/tables/image-column/tests/products_test.go#tables/image-column/10]{meta='title="tests/products_test.go"'}

## See also

- Reference: [FileUpload](../forms/file-upload.md)
- How-to: [Add tabs to a list](tabs.md)
