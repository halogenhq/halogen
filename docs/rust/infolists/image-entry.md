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

`ImageEntry` displays an image or an image list on a View page.

## Usage

Resolve product photos from storage and supply an explicit text alternative.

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

**Binds to:** `String`, `Json<Vec<String>>` and nullable equivalents. The entry implements the infolist-component trait only after `alt` or `decorative`. It cannot appear as a form component.

**Compiles only on:** supported file-path types after `alt` or `decorative` establishes the `Described` state.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Text alternative](#alt) | `alt` | `impl Into<String>` | Describes the images. |
| [Decorative images](#decorative) | `decorative` | — | Hides decorative images from assistive technology. |
| [Storage disk](#disk) | `disk` | disk name | Resolves stored paths to URLs. |
| [File visibility](#visibility) | `visibility` | `FileVisibility` | Selects public or signed URLs. |
| [Missing file checks](#check_file_existence) | `check_file_existence` | — | Omits missing files. |
| [Fallback image](#default_url) | `default_url` | `impl Into<String>` | Supplies a fallback image. |
| [Size](#size) | `size` | `u16` | Sets height and width in CSS pixels. |
| [Image width](#image_width) | `image_width` | `u16` | Sets height and width in CSS pixels. |
| [Circular crop](#circular) | `circular` | — | Crops the images. |
| [Square crop](#square) | `square` | — | Crops the images. |
| [Image stack](#stacked) | `stacked` | — | Overlaps list images. |
| [Visible value limit](#limit) | `limit` | `u32` | Limits visible list images. |
| [Stack ring](#ring) | `ring` | `u8` | Sets stack spacing in CSS pixels. |
| [Stack overlap](#overlap) | `overlap` | `u8` | Sets stack spacing in CSS pixels. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list of images. |

Also use the shared [entry options](entry-basics.md).

## Text alternatives

### Text alternative [#alt]

Call `alt` with text describing the image’s role. The text applies to every image in this declaration, including list items. It completes the image’s required accessibility state.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.alt)

### Decorative images [#decorative]

Call `decorative()` when adjacent content already supplies the image’s meaning. It emits an empty text alternative and completes the required accessibility state.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images).decorative().disk("public").limit(1)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.decorative)

## Files on a disk

Choose between direct stored URLs and file paths resolved by the application. Disk resolution runs on the server so private files can receive authorized signed URLs.

### Storage disk [#disk]

Set `disk` when values contain storage paths. The `public` disk produces public URLs; other disks produce signed URLs lasting 30 minutes unless `visibility` overrides that choice. Without storage options, values are direct URLs.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images).alt("Photo of the product").disk("public")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.disk)

### File visibility [#visibility]

Set `FileVisibility::Public` or `Private` to choose public or signed URLs explicitly. If you omit `disk`, the application’s default disk resolves the paths.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.visibility)

### Missing file checks [#check_file_existence]

Call `check_file_existence()` to ask the disk for each file before the View page resolves its path. A list leaves a missing file out, and a single missing image shows the fallback image or the placeholder, rather than a broken image. Each check is one request to the disk, and an entry without storage options holds URLs, which it doesn't check.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .check_file_existence()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.check_file_existence)

### Fallback image [#default_url]

Set `default_url` to show a fallback image when the record has none. Without a fallback, the control uses its ordinary empty display.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.default_url)

## Size and shape

### Size

Set the image height in CSS pixels with `size`. It defaults to 128 pixels. Use `image_width` to set the other dimension.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.size)

### Image width [#image_width]

Set a fixed width in CSS pixels with `image_width`. Without an explicit width, uncropped images retain their proportions at the configured height.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.image_width)

### Circular crop [#circular]

Call `circular()` to crop each image to a circle. The original stored image remains unchanged.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.circular)

### Square crop [#square]

Call `square()` to crop each image to a square. This aligns differently proportioned photos in a row or list.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.square)

## Lists

### Image stack [#stacked]

Call `stacked()` on an image list to overlap adjacent images. A background-colored ring keeps their boundaries visible.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.stacked)

### Visible value limit [#limit]

Show the first `limit` images and a remaining-image count. This requires an image list.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.limit)

### Stack ring [#ring]

Set the ring around stacked images from 0 to 8 CSS pixels. It defaults to 2. Values above 8 panic with `a stacked image's ring is at most 8 pixels wide`.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.ring)

### Stack overlap [#overlap]

Set the overlap between stacked images in CSS pixels. The default is 8 pixels.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.overlap)

### Wrapping [#wrap]

Call `wrap()` to let the list continue on additional lines when the available width is narrow. The original values remain complete.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ImageEntry.html#method.wrap)

## Testing

Check resolved URLs rather than stored disk paths. For private files, assert that the URL exists because signatures vary per request. [Test resource pages and writes](../testing/resources.md) covers the View helpers.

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

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
