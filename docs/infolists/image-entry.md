---
title: ImageEntry
description: An entry that shows an image, or a list of them, from a URL or a disk's files, with a required text alternative.
type: reference
related:
  - infolists/entry-basics
  - tables/image-column
  - forms/file-upload
  - production/files
  - testing/resources
prerequisites:
  - infolists
filament: ImageEntry
roadmap: [P33]
---

`ImageEntry` shows the image at a URL or a path in the record, or the images of a list of them.

## Usage

A product's View page in Shop shows the photos that its form uploads to the `public` disk:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ImageEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ImageEntry::new(Product::images)
        .alt("Photo of the product")
        .disk("public")
        .stacked()
        .limit(4)
        .size(96)
        .placeholder("No photos")
        .column_span_full(),))
}
# fn main() {}
```

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)).

**Binds to:** a `String` that holds an image's URL or path, a `Json<Vec<String>>` of them, or an `Option` of either, as a [`FileUpload`](../forms/file-upload.md) writes them. The list options take a list.

**Compiles only with a text alternative.** Every image needs one, so an image entry is a component of an infolist only once [`alt`](#alt) describes its images or [`decorative`](#decorative) says they need none. Leaving both out doesn't compile:

<details>
<summary>An image entry without <code>alt</code> or <code>decorative</code></summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ImageEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ImageEntry::new(Product::images).disk("public"),))
}
# fn main() {}
```

```text
error[E0277]: `ImageEntry<Product, Option<Json<Vec<String>>>>` isn't a component of an `Infolist<app::models::Product>`
```

</details>

An image entry shows what the View page loads with the record, so only an infolist holds one: in a form, the [`FileUpload`](../forms/file-upload.md) shows the images.

## Options

| Method | Takes | Does |
|---|---|---|
| [`alt`](#alt) | `impl Into<String>` | Describes each image |
| [`decorative`](#decorative) | | Marks the images as saying nothing the page doesn't |
| [`disk`](#disk) | a disk's name | Reads the images from a disk's files |
| [`visibility`](#visibility) | `FileVisibility` | Public or signed URLs |
| [`check_file_existence`](#check_file_existence) | | Leaves out a file the disk lacks |
| [`default_url`](#default_url) | `impl Into<String>` | The image of a record without one |
| [`size`](#size), [`image_width`](#image_width) | `u16` pixels | The images' height and width |
| [`circular`](#circular), [`square`](#square) | | Crops the images |
| [`stacked`](#stacked) | | Overlaps a list's images |
| [`limit`](#limit) | `u32` | Shows a list's first images |
| [`ring`](#ring), [`overlap`](#overlap) | `u8` pixels | Sets the stacked images apart |
| [`wrap`](#wrap) | | Lets a list's images run onto more lines |

`ImageEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder`, `column_span_full` and `visible_to`.

## Text alternatives

### `alt`

Describes each image with text that assistive technology reads in its place, as "Photo of the product". It is the same text for every image of a list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.alt)

### `decorative`

Marks the images as decorative: they add nothing that the page doesn't already say, so assistive technology skips them.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images).decorative().disk("public").limit(1)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.decorative)

## Files on a disk

Without `disk`, the column holds the images' URLs, which the page shows as they are.

### `disk`

Reads image paths from an application storage disk and resolves them to URLs. The disk named `public` uses public URLs. Other disks use signed URLs that expire after 30 minutes. Use `visibility` to override this choice.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images).alt("Photo of the product").disk("public")
# ,)) }
# fn main() {}
```

[Store uploads and files](../production/files.md) sets up the disks. [docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.disk)

### `visibility`

Chooses public URLs, `FileVisibility::Public`, or signed ones, `FileVisibility::Private`, whatever the disk's name. An entry with a visibility and no `disk` reads the default disk. `FileVisibility` comes from `halogen::form`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.visibility)

### `check_file_existence`

Asks the disk whether each file is there before the page receives its URL, using `FileStorage::exists`.

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::entries::ImageEntry;

use crate::models::Product;

ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .check_file_existence()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.check_file_existence)

### `default_url`

Shows the image at a URL when the record has none, as the shop's "No photo yet" picture.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .default_url("/images/no-photo.svg")
# ,)) }
# fn main() {}
```

Without one, an empty entry shows its placeholder, or a dash. [docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.default_url)

## Size and shape

### `size`

Sets each image's height in CSS pixels, 128 unless set.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.size)

### `image_width`

Sets each image's width in CSS pixels. Without one, an image keeps its proportions unless `circular`, `square` or `stacked` crops it to its height.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.image_width)

### `circular`

Crops each image to a circle, as for an avatar.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.circular)

### `square`

Crops each image to a square.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.square)

## Lists

### `stacked`

Overlaps the images of a list, each over the one before it.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.stacked)

### `limit`

Shows a list's first images, followed by how many more there are, as "and 2 more".

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.limit)

### `ring`

Sets the width of the ring, in the page's background color, that sets each stacked image apart from the one it overlaps: 0 to 8 pixels, 2 unless set. A wider ring panics when the panel boots with `a stacked image's ring is at most 8 pixels wide`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .circular()
    .stacked()
    .ring(3)
    .overlap(12)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.ring)

### `overlap`

Sets how far each stacked image overlaps the one before it, in pixels, 8 unless set.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.overlap)

### `wrap`

Lets the images of a list run onto more lines when they don't fit on one.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.wrap)

## Testing

The page receives each image's URL in place of its path, so `assert_infolist_entry_state("images", ..)` compares URLs: the public disk's as they are, and a private disk's signed URLs, which change with each request, are better checked with `has("record.images.0")`. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_images(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        images: Some(Json(vec!["products/headphones.jpg".into()])),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .has("record.images.0");
    Ok(())
}
```

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`ImageColumn`](../tables/image-column.md), the same images on a list
- Reference: [`FileUpload`](../forms/file-upload.md), which stores them
- Guide: [Store uploads and files](../production/files.md)
