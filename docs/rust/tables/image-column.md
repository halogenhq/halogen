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

Describe the product photos, resolve their disk paths and limit the visible stack.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{ImageColumn, Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            ImageColumn::new(Product::images)
                .label("Photos")
                .alt("Product photo")
                .disk("public")
                .square()
                .stacked()
                .limit(3),
            TextColumn::new(Product::name).searchable(),
        ))
    }
}
# fn main() {}
```

**Binds to:** `String`, `Json<Vec<String>>` and nullable equivalents. An image implements the table-column trait only after `alt` or `decorative` supplies its accessibility state.

**Compiles only on:** supported file-path types in the `Described` state established by `alt` or `decorative`.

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
| [Text alternative](#alt) | `alt` | `impl Into<String>` | Describes the images for screen readers. |
| [Decorative images](#decorative) | `decorative` | — | Marks the images as adding nothing to the row. |
| [Storage disk](#disk) | `disk` | a disk's name | Reads the images from files on a disk. |
| [File visibility](#visibility) | `visibility` | `FileVisibility` | Serves the files at public or signed URLs. |
| [Fallback image](#default_url) | `default_url` | a URL | Shows an image for records without one. |
| [Image height](#image_height) | `image_height` | `u16` pixels | Sets the images' height, 40 by default. |
| [Image width](#image_width) | `image_width` | `u16` | Sets the images' width. |
| [Image dimensions](#image_size) | `image_size` | `u16` pixels | Sets both. |
| [Circular crop](#circular) | `circular` | — | Crops the images round. |
| [Square crop](#square) | `square` | — | Crops the images square. |
| [Image stack](#stacked) | `stacked` | — | Overlaps a list's images. |
| [Stack overlap](#overlap) | `overlap` | `u8` | How far each stacked image overlaps the last. |
| [Stack ring](#ring) | `ring` | `u8` | The ring that sets stacked images apart. |
| [Visible value limit](#limit) | `limit` | `u32` | Shows that many images, then the count of the others. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list's images onto more lines. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |

Also use the shared [column options](column-basics.md).

## Describing the images

### Text alternative [#alt]

Call `alt` with text describing the image’s role. The text applies to every image in this declaration, including list items. It completes the image’s required accessibility state.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.alt)

### Decorative images [#decorative]

Call `decorative()` when adjacent content already supplies the image’s meaning. It emits an empty text alternative and completes the required accessibility state.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .decorative()
    .disk("public")
    .limit(1);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.decorative)

## Where the images come from

### Storage disk [#disk]

Set `disk` when values contain storage paths. The `public` disk produces public URLs; other disks produce signed URLs lasting 30 minutes unless `visibility` overrides that choice. Without storage options, values are direct URLs.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.disk)

### File visibility [#visibility]

Set `FileVisibility::Public` or `Private` to choose public or signed URLs explicitly. If you omit `disk`, the application’s default disk resolves the paths.

```rust,standalone_crate
# use app::models::Product;
# use halogen::form::FileVisibility;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("s3")
    .visibility(FileVisibility::Public);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.visibility)

### Fallback image [#default_url]

Set `default_url` to show a fallback image when the record has none. Without a fallback, the control uses its ordinary empty display.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .default_url("/images/no-photo.svg");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.default_url)

## Size and shape

### Image height [#image_height]

Set the image height in CSS pixels with `image_height`. Table images default to 40 pixels high.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_height)

### Image width [#image_width]

Set a fixed width in CSS pixels with `image_width`. Without an explicit width, uncropped images retain their proportions at the configured height.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_width)

### Image dimensions [#image_size]

Set both image dimensions to the same CSS pixel count with `image_size`. This gives differing source images a consistent box.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .decorative()
    .disk("public")
    .image_size(32)
    .limit(1);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_size)

### Circular crop [#circular]

Call `circular()` to crop each image to a circle. The original stored image remains unchanged.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.circular)

### Square crop [#square]

Call `square()` to crop each image to a square. This aligns differently proportioned photos in a row or list.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.square)

## Several images

### Image stack [#stacked]

Call `stacked()` on an image list to overlap adjacent images. A background-colored ring keeps their boundaries visible.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.stacked)

### Stack overlap [#overlap]

Set the overlap between stacked images in CSS pixels. The default is 8 pixels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.overlap)

### Stack ring [#ring]

Set the ring around stacked images from 0 to 8 CSS pixels. It defaults to 2. Values above 8 panic with `a stacked image's ring is at most 8 pixels wide`.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .circular()
    .stacked()
    .overlap(12)
    .ring(3);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.ring)

### Visible value limit [#limit]

Show the first `limit` images and a count of the rest. This requires a list value and does not remove the remaining image paths from storage.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.limit)

### Wrapping [#wrap]

Call `wrap()` to let the list continue on additional lines when the available width is narrow. The original values remain complete.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.wrap)

## Sorting

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.sortable)

## Testing

Assert resolved image URLs in the records prop, rather than their original disk paths. A private URL varies per request, so assert its presence instead of an exact signature. [Test tables](../testing/tables.md) covers response assertions.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_shows_a_products_photos(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let photos = Json(vec!["products/aria-front.jpg".to_owned()]);
    create!(Product::factory() { images: Some(photos) }).await?;

    let page = app
        .halogen()
        .index::<ProductResource>()
        .acting_as(&admin)
        .await;
    let url = page
        .assert_halogen()
        .prop("records.data.0.images.0")
        .cloned();
    assert!(url.is_some_and(|url| {
        url.as_str()
            .is_some_and(|url| url.ends_with("/products/aria-front.jpg"))
    }));
    Ok(())
}
```

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
