---
title: ImageEntry
description: Display images from URLs or storage disks, with text alternatives, sizing, crops and list layouts.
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

`ImageEntry` displays an image, or a list of images, from stored URLs or disk paths.

## Usage

Show a product's uploaded photos in its resource's `infolist`:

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

**Binds to:** `String`, `Json<Vec<String>>`, or an `Option` of either. Use strings for URLs or storage paths, as written by [`FileUpload`](../forms/file-upload.md). List options require a list column.

**Compiles only with:** an explicit text alternative. Call `alt` or `decorative` before adding the entry to an infolist.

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

Image entries belong in infolists; forms display images through `FileUpload`. [Infolists](index.md#an-infolist-in-a-resource) shows the surrounding resource declaration.

## Options

| Method | Takes | Does |
|---|---|---|
| [`alt`](#alt) | `impl Into<String>` | Describes the images |
| [`decorative`](#decorative) | — | Hides decorative images from assistive technology |
| [`disk`](#disk) | disk name | Resolves stored paths to URLs |
| [`visibility`](#visibility) | `FileVisibility` | Selects public or signed URLs |
| [`check_file_existence`](#check_file_existence) | — | Omits missing files |
| [`default_url`](#default_url) | `impl Into<String>` | Supplies a fallback image |
| [`size`](#size), [`image_width`](#image_width) | `u16` | Sets height and width in CSS pixels |
| [`circular`](#circular), [`square`](#square) | — | Crops the images |
| [`stacked`](#stacked) | — | Overlaps list images |
| [`limit`](#limit) | `u32` | Limits visible list images |
| [`ring`](#ring), [`overlap`](#overlap) | `u8` | Sets stack spacing in CSS pixels |
| [`wrap`](#wrap) | — | Wraps a list of images |

`ImageEntry` accepts the shared [entry options](entry-basics.md).

## Text alternatives

### `alt`

Describe the images for assistive technology. A list uses the same alternative text for each image.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.alt)

### `decorative`

Mark images that add no information beyond the surrounding page. They receive an empty text alternative and assistive technology skips them.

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

Without storage options, the renderer uses the URLs stored in the column.

### `disk`

Resolve stored paths through an application storage disk. The disk named `public` produces public URLs; other disks produce signed URLs valid for 30 minutes. [Store uploads and files](../production/files.md) covers disk setup.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images).alt("Photo of the product").disk("public")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.disk)

### `visibility`

Select `FileVisibility::Public` or `FileVisibility::Private` from `halogen::form` to override the URL visibility. With no explicit disk, this option uses the default disk.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.visibility)

### `check_file_existence`

Check each path with `FileStorage::exists` before sending its URL to the page. Files absent from the disk are omitted.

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

Supply a fallback URL for a record with no image. Without a fallback, the entry displays its placeholder, or a dash.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.default_url)

## Size and shape

### `size`

Set image height in CSS pixels. The default is 128.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.size)

### `image_width`

Set image width in CSS pixels. Without a width, images keep their proportions; circular, square and stacked images use a square crop based on their height.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.image_width)

### `circular`

Crop each image to a circle.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.circular)

### `square`

Crop each image to a square.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.square)

## Lists

### `stacked`

Overlap list images so that each sits over the preceding image.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.stacked)

### `limit`

Show the first specified number of images, followed by a count such as **and 2 more**.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.limit)

### `ring`

Set the background-colored ring around each stacked image, from 0 to 8 CSS pixels. The default is 2. A value above 8 panics while building the entry with `a stacked image's ring is at most 8 pixels wide`.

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

Set the overlap between stacked images in CSS pixels. The default is 8.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.overlap)

### `wrap`

Allow list images to continue onto another line when space runs out.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.wrap)

## Testing

Assert resolved URLs rather than stored paths. For a private disk, check that a URL exists with `has("record.images.0")`, because signed URLs vary between requests. [Entry basics](entry-basics.md#testing) explains entry assertions; [Test resource pages and writes](../testing/resources.md) covers the resource helpers.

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
