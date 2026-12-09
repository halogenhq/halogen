---
title: ImageColumn
description: Display images from URLs or disk paths with accessible descriptions, sizing and list layouts.
type: reference
related:
  - tables/column-basics
  - forms/file-upload
  - production/files
  - infolists/image-entry
  - testing/tables
prerequisites:
  - tables
filament: ImageColumn
---

`ImageColumn` displays a single image or a list of images from stored URLs or file paths.

## Usage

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

The product cell displays up to three square, overlapping photos, followed by a remaining count. [`FileUpload`](../forms/file-upload.md) stores the paths on the `public` disk; the server replaces them with URLs in the records prop. Empty image values display a dash unless a fallback URL is set.

**Binds to:** `String`, `Json<Vec<String>>`, or their nullable forms.

**Compiles only on:** supported file-path types after [`alt`](#alt) or [`decorative`](#decorative) establishes an accessible description. Omitting both fails to compile.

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

| Method | Takes | Does |
|---|---|---|
| [`alt`](#alt) | `impl Into<String>` | Describes the images for screen readers |
| [`decorative`](#decorative) | | Marks the images as adding nothing to the row |
| [`disk`](#disk) | a disk's name | Reads the images from files on a disk |
| [`visibility`](#visibility) | `FileVisibility` | Serves the files at public or signed URLs |
| [`default_url`](#default_url) | a URL | Shows an image for records without one |
| [`image_height`](#image_height) | `u16` pixels | Sets the images' height, 40 by default |
| [`image_width`](#image_width) | `u16` pixels | Sets the images' width |
| [`image_size`](#image_size) | `u16` pixels | Sets both |
| [`circular`](#circular) | | Crops the images round |
| [`square`](#square) | | Crops the images square |
| [`stacked`](#stacked) | | Overlaps a list's images |
| [`overlap`](#overlap) | `u8` pixels | How far each stacked image overlaps the last |
| [`ring`](#ring) | `u8` pixels, 0 to 8 | The ring that sets stacked images apart |
| [`limit`](#limit) | `u32` | Shows that many images, then the count of the others |
| [`wrap`](#wrap) | | Wraps a list's images onto more lines |
| [`sortable`](#sortable) | | Lets users sort by the column |

`ImageColumn` also accepts the shared [column options](column-basics.md).

## Describing the images

### `alt`

Supplies alternative text for every image in the column. Use a description of the image's role, such as "Product photo", because the text is shared across rows.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.alt)

### `decorative`

Uses empty alternative text so assistive technology skips images that repeat adjacent information. Choose this when the row's text already conveys the image's meaning.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.decorative)

## Where the images come from

### `disk`

Resolves stored file paths through the named filesystem disk. Without a disk or visibility setting, values are URLs loaded directly by the browser.

The `public` disk uses public URLs. Other disks use signed URLs lasting 30 minutes, issued only for records the user can view. See [Store uploads and files](../production/files.md).

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::ImageColumn;
# fn main() {
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.disk)

### `visibility`

Explicitly selects `FileVisibility::Public` or `Private`. With no named disk, the application's default disk supplies the files.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.visibility)

### `default_url`

Displays a fallback image when the record has no image value.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.default_url)

## Size and shape

### `image_height`

Sets image height in CSS pixels; the default is 40. Without [`image_width`](#image_width), the image keeps its aspect ratio unless cropping makes it square.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_height)

### `image_width`

Sets the image box width in CSS pixels. The image fills and crops to that box while preserving its proportions.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_width)

### `image_size`

Sets both dimensions to the same pixel count.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_size)

### `circular`

Crops images to circles.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.circular)

### `square`

Crops images to squares, aligning photos with different original proportions.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.square)

## Several images

List values display images side by side. The following methods require a list column.

### `stacked`

Overlaps neighboring images and separates them with background-colored rings.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.stacked)

### `overlap`

Sets the overlap between stacked images in pixels. The default is 8.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.overlap)

### `ring`

Sets the stacked-image ring width from 0 to 8 pixels. The default is 2. Values above 8 panic with "a stacked image's ring is at most 8 pixels wide".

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.ring)

### `limit`

Restricts the displayed images and reports the remainder, for example "and 2 more".

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.limit)

### `wrap`

Allows images to continue onto additional lines when they exceed the cell width.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.wrap)

## Sorting

### `sortable`

Sorts by the stored URL or path. This suits single-image columns whose filenames convey an order. [Sort a table](sort.md) covers sort levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.sortable)

## Testing

Inspect the record values in the response to check resolved image URLs rather than disk paths. [Test tables](../testing/tables.md) explains the surrounding props.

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

- Reference: [`FileUpload`](../forms/file-upload.md), which stores the files the column shows
- How-to: [Store uploads and files](../production/files.md)
- Reference: [`ImageEntry`](../infolists/image-entry.md), the same images on a View page
- Testing: [Test tables](../testing/tables.md)
- [`ImageColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html)
