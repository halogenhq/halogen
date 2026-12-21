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

`ImageColumn` shows one image or a list of photos using direct URLs or paths on a storage disk.

## Usage

In `ProductResource::table`, put the photos before the searchable name. `Product::images` holds a list of paths on the public disk. The **Photos** column stacks up to three square images and describes each as **Product photo**.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** `String`, `Json<Vec<String>>` and their nullable forms.

**Compiles only on:** a `FilePath` value with a column in the `Described` state. Call `alt` or `decorative` before adding it to the table.

<details>
<summary>An <code>ImageColumn</code> without <code>alt</code> or <code>decorative</code></summary>

```text
error[E0277]: `ImageColumn<Product, Option<Json<Vec<String>>>>` isn't a column of a `Table<app::models::Product>`
  --> src/admin/resources/products.rs:16:24
   |
16 |         table.columns((ImageColumn::new(Product::images).disk("public"),))
   |               -------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't bound to a column of `app::models::Product`
   |               |
   |               required by a bound introduced by this call
   |
   = note: a table's columns take its own model's columns, as in `TextColumn::new(Post::title)` in a `Table<Post>`
   = note: an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no description
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Text alternative](#alt) | `alt` | `impl Into<Label>` | Describes each image. |
| [Decorative images](#decorative) | `decorative` | None | Supplies an empty alternative. |
| [Storage disk](#disk) | `disk` | a disk's name | Resolves stored paths on a named disk. |
| [File visibility](#visibility) | `visibility` | `FileVisibility` | Chooses public or signed URLs. |
| [Fallback image](#default_url) | `default_url` | a URL | Fills an empty cell with an image. |
| [Image height](#image_height) | `image_height` | `u16` pixels | Sets the height in pixels. |
| [Image width](#image_width) | `image_width` | `u16` | Sets a fixed width in pixels. |
| [Image dimensions](#image_size) | `image_size` | `u16` pixels | Sets both dimensions together. |
| [Circular crop](#circular) | `circular` | None | Crops each image to a circle. |
| [Square crop](#square) | `square` | None | Crops each image to a square. |
| [Image stack](#stacked) | `stacked` | None | Overlaps adjacent photos. |
| [Stack overlap](#overlap) | `overlap` | `u8` | Sets how many pixels overlap. |
| [Stack ring](#ring) | `ring` | `u8` | Separates stacked photos with a ring. |
| [Visible value limit](#limit) | `limit` | `u32` | Caps the visible images and counts the rest. |
| [Wrapping](#wrap) | `wrap` | None | Allows multiple lines of images. |
| [Card image](#card_image) | `card_image` | None | Leads a phone's card with the first image. |
| [Sorting](#sortable) | `sortable` | None | Orders rows by stored value. |

See [Column basics](column-basics.md) for the width of the whole cell and its label.

## Describing the images

### Text alternative [#alt]

Use `ImageColumn::alt` when the photos convey information. In the products column tuple, the same description applies to every photo in each list. A [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog) describes them in the reader's language.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/3]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.alt)

### Decorative images [#decorative]

When adjacent text already conveys the image's meaning, use `decorative()`. This declaration supplies an empty text alternative and shows a single thumbnail.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.decorative)

## Where the images come from

### Storage disk [#disk]

With no storage settings, the values are URLs. For paths, name the disk with `disk`. The disk named `public` produces public URLs.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/5]

Other disks default to signed URLs valid for 30 minutes. Halogen resolves them for records the user can view.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.disk)

### File visibility [#visibility]

Import `FileVisibility` from `halogen::form`. This declaration requests public URLs for the `s3` disk.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/6]

Choose `FileVisibility::Private` for signed URLs. Setting visibility alone resolves paths on the application's default disk.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.visibility)

### Fallback image [#default_url]

Use `default_url` for a product without a photo. The fallback here is the site's `/images/no-photo.svg`. Omit it for the usual empty cell.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/7]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.default_url)

## Size and shape

### Image height [#image_height]

`image_height` sets the height of each photo in CSS pixels. The default is 40.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_height)

### Image width [#image_width]

Use `image_width` for a fixed width in CSS pixels. Without a width, an uncropped image keeps its proportions at the chosen height.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_width)

### Image dimensions [#image_size]

`image_size` sets both dimensions. This decorative thumbnail occupies a 32 by 32 pixel box, regardless of the source dimensions.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/8]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_size)

### Circular crop [#circular]

`circular()` clips each displayed photo to a circle. The original file stays intact.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.circular)

### Square crop [#square]

Use `square()` for a consistent crop across portrait and landscape photos, as in the **Photos** column.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.square)

## Several images

### Image stack [#stacked]

`stacked()` overlaps neighboring images in a list. A ring in the background color separates their edges.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.stacked)

### Stack overlap [#overlap]

`overlap` sets how far each photo covers the preceding one. The default is 8 CSS pixels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.overlap)

### Stack ring [#ring]

`ring` accepts 0 to 8 CSS pixels and defaults to 2. Larger values panic with `a stacked image's ring is at most 8 pixels wide`. These circular photos overlap by 12 pixels with a 3-pixel ring.

::include[../../../rust/examples/shop/docs/tables-columns/src/image_column.rs#tables/image-column/9]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.ring)

### Visible value limit [#limit]

`limit` requires a list. The products resource shows the first three photos and gives the number remaining. All paths stay in storage.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.limit)

### Wrapping [#wrap]

Use `wrap()` to continue a list of photos on another line when the column runs out of room.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.wrap)

## On a phone

### Card image [#card_image]

`card_image()` shows the column's first image at the start of the record's card, which a phone shows in place of the row. The image sits in a box of the column's size, which keeps its place where a record has no image or its image fails to load, so the lines of every card start together. Without a role on any column, the first image column that isn't hidden at first takes this place. [Lay out a table on every screen](layout.md#choose-what-a-card-shows) covers the card's other places.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.card_image)

## Sorting

### Sorting [#sortable]

`sortable()` exposes the stored value in the header and **Sort by** menu. [Sort a table](sort.md) covers defaults and tie-breaking.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.sortable)

## Testing

The test stores `products/aria-front.jpg` in a JSON list and reads `records.data.0.images.0` from the admin's response. It expects a resolved URL ending in `/products/aria-front.jpg`. Put the fixture first or narrow the list before using that path.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/image_column.rs#tables/image-column/10]{meta='title="tests/products.rs"'}

For signed files, [check the URL's presence](../testing/tables.md). The signature can vary between requests.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
