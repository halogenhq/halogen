---
title: ImageColumn
description: A table column that shows an image, or a row of images, from URLs or from files on a disk, each with a text alternative.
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

`ImageColumn` is a table column that shows the image at a column's URL or file path, or a row of images from a list of them.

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

Each product shows up to three of its photos, square, each overlapping the one before it, followed by "and 2 more" when it has five. `Product::images` holds the paths that the product form's [`FileUpload`](../forms/file-upload.md) stored on the `public` disk, and the column turns them into URLs before the page receives them. A product without photos shows a dash.

**Binds to:** `String`, `Json<Vec<String>>`, or an `Option` of either, holding URLs or, with [`disk`](#disk), paths.

**Compiles only once its images are described.** An image column is a column of the table only after [`alt`](#alt) or [`decorative`](#decorative), so no list ships an image that a screen reader can't account for:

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

`ImageColumn` also takes every [column option](column-basics.md).

## Describing the images

### `alt`

The text that screen readers read in each image's place. It is the same for every image of the column, so it names what the images are, as "Product photo", rather than what one shows.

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

Marks the images as decorative: they add nothing that the row doesn't say in text, so screen readers skip them. A product's name beside its photo says what the photo shows, which makes a thumbnail decorative.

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

Reads the images from the files at the column's paths on a disk of your application's filesystem, as a `FileUpload` stores them. Without it, the column holds URLs and the browser loads them as they are.

Files on the `public` disk load from their public URLs. Files on any other disk load from signed URLs that last 30 minutes, which the panel signs only for the records that the user may view; any other record's cell shows no image. [Store uploads and files](../production/files.md) covers the disks.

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

Picks public or signed URLs outright, `FileVisibility::Public` or `FileVisibility::Private`, whatever the disk's name. A column with a visibility and no `disk` reads from the application's default disk.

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

Shows the image at a URL for the records that hold none, such as a placeholder for products still waiting for their photos.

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

The height of each image in CSS pixels, 40 unless set. Without [`image_width`](#image_width), an image keeps its proportions at that height, or is as wide as it is high once it is cropped. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_height)

### `image_width`

The width of each image in CSS pixels. The image fills the box and is cropped to it rather than stretched. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.image_width)

### `image_size`

Sets the height and the width to the same number of pixels.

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

Crops each image to a circle, as for a person's portrait. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.circular)

### `square`

Crops each image to a square, so photos of different proportions line up. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.square)

## Several images

A column that holds a list shows its images side by side. The options below take a list column alone.

### `stacked`

Lays each image over the one before it, inside a ring of the page's background that sets it apart from its neighbor. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.stacked)

### `overlap`

How far each stacked image overlaps the one before it, in pixels, 8 unless set. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.overlap)

### `ring`

The width of the ring around each stacked image, from 0 to 8 pixels, 2 unless set. A width above 8 panics as the panel builds the table, with "a stacked image's ring is at most 8 pixels wide".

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

Shows the first images of the list, followed by how many more there are, as "and 2 more". [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.limit)

### `wrap`

Wraps the images onto more lines when the column is narrower than they are, rather than keeping them on one. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.wrap)

## Sorting

### `sortable`

Lets users sort the list by the column's stored value, its URL or path, which suits a column of one image named by what it shows. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html#method.sortable)

## Testing

The list's page carries the images' URLs in the records, in place of their paths. A test reads them from the records prop:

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

[Test tables](../testing/tables.md) covers the list's other props.

## See also

- Reference: [`FileUpload`](../forms/file-upload.md), which stores the files the column shows
- How-to: [Store uploads and files](../production/files.md)
- Reference: [`ImageEntry`](../infolists/image-entry.md), the same images on a View page
- Testing: [Test tables](../testing/tables.md)
- [`ImageColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ImageColumn.html)
