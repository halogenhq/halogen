# Image Column

Show photos from URLs, a storage disk or another service, crop, stack and describe them, and open them over the list.

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field to `ImageColumn::new`, describe the photos using `alt` and name the storage disk that holds them using `disk`:

```rs preview="Two pairs of headphones side by side in the Images column."
use halogen::form::{Form, TextInput};
use halogen::table::{ImageColumn, Table};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([ImageColumn::new(Product::images)
            .alt("Product photo")
            .disk("public")])
    }
}
```

A screen reader announces the description in place of each photo. If the row already says what the photo shows, you may use `decorative` to let screen readers skip it:

```rs
ImageColumn::new(Product::images)
    .decorative()
    .disk("public")
    .limit(1),
```

Use either `alt` or `decorative`. Until you do, the compiler won't let you add the image column to a table.

To change the heading or choose who may see the photos, see [columns](columns.md).

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk, and Halogen turns it into a URL. Pass the same disk to `disk`. If the values are already URLs, leave it out.

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes, and only sends them for records the user may view.

If you keep public photos on another disk, you may ask for public URLs using `visibility`:

```rs
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("s3")
    .visibility(FileVisibility::Public),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

### Showing a fallback image

By default, a row without a photo shows a gray square with an image icon, and a row whose list is empty shows a dash. You may show a picture instead using `default_url`. Here, `PLACEHOLDER_URL` holds a URL such as `/images/no-photo.svg`:

```rs preview="An Images column with headphones in the first row and a gray placeholder picture in the second."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .default_url(PLACEHOLDER_URL),
```

The fallback is always a URL, even if the photos come from a disk.

## Loading photos from elsewhere

The photos may live outside the record's own columns, such as in the service of your photo studio or in the table of a [plugin](../plugins/index.md). You may load the photos of a whole page at once using `ImageColumn::related`:

```rs title="src/admin/resources/products.rs"
use std::collections::HashMap;

use halogen::NamedImage;
use halogen::form::{Change, Read, RelatedValue, Save};
use halogen::table::{ImageColumn, Table, TextColumn};
use laravel::http::client;

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name),
        ImageColumn::related("studio_photos", StudioPhotos)
            .square()
            .limit(3),
    ))
}

/// The photos that the studio keeps of each product.
pub struct StudioPhotos;

impl RelatedValue<Product> for StudioPhotos {
    type Value = Vec<NamedImage>;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<NamedImage>>> {
        let slugs: Vec<&str> = products
            .iter()
            .map(|product| product.slug.as_str())
            .collect();
        let mut photos: HashMap<String, Vec<NamedImage>> =
            client::post("https://api.studio.example/photos")
                .json(slugs)
                .ensure_successful()
                .await?
                .json()?;
        Ok(products
            .iter()
            .map(|product| photos.remove(&product.slug).unwrap_or_default())
            .collect())
    }

    // The studio changes the photos itself.
    async fn save(
        &self,
        _product: &Product,
        _photos: Vec<NamedImage>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}
```

The first argument names the column. The second is a [related value](../customization/custom-components.md#storing-a-value-in-another-table). Its `load` method receives the records of the page, and returns the photos of each record in the same order. The photos may be of any type that converts into a `NamedImage`.

Each photo has a name, which a screen reader announces, so you don't need `alt`. It also has the URL to show. A file without a URL, such as a PDF, shows as an icon.

The rows appear before the photos arrive. Since the photos have their own URLs, the methods that need a disk don't apply here. You also can't sort by this column. In a relation manager or a table widget, it stays empty.

The column loads the photos for everyone who sees the list. If only some users may see them, use `visible_for`.

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using `image_height` and `image_width`:

```rs preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .image_height(48)
    .image_width(72),
```

To give both sides the same length, use `image_size`. If the field holds a list, you may also show the first few photos and count the others using `limit`:

```rs preview="A 32-pixel thumbnail followed by a count of two more photos."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .image_size(32)
    .limit(1),
```

## Showing several photos

To stack, limit or wrap photos, the field must hold a list.

You may crop each photo to a square using `square`. If there are several photos, `stacked` overlaps them to save space:

```rs preview="A Photos column with two overlapping square thumbnails and a count of one more photo."
ImageColumn::new(Product::images)
    .label("Photos")
    .alt("Product photo")
    .disk("public")
    .square()
    .stacked()
    .limit(2),
```

### Overlapping round photos

To crop photos to circles, use `circular`. By default, each stacked photo overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both using `overlap` and `ring`. The ring may be between 0 and 8 pixels wide:

```rs preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .circular()
    .stacked()
    .overlap(12)
    .ring(3),
```

### Wrapping onto another line

If you want to see each photo in full, you may let them continue on another line using `wrap`:

```rs preview="Aria Wireless Headphones beside three square thumbnails, with two on the first line and one below."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .square()
    .width("8rem")
    .wrap(),
```

## Choosing the photo on a card

When the table shows [cards](columns.md#cards), a card uses the first image column that isn't hidden by default. If you choose which columns appear on the card, give the image a place too. The `card_image` method puts the first photo beside the title:

```rs preview="Photos and the name Aria Wireless Headphones. On a narrow screen, the first photo sits beside the name on a card."
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .card_image(),
TextColumn::new(Product::name).card_title(),
```

## Opening the photos

You may let your team open a photo in full size over the list using `openable`:

```rs title="src/admin/resources/products.rs"
ImageColumn::new(Product::images)
    .alt("Product photo")
    .disk("public")
    .openable(),
```

A click on a photo then opens the photo and not the record. In the viewer, your team may zoom in, download the photo and walk through the others of the same row with the arrow keys. A stack of photos opens at the first one. The [file entry](../infolists/file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. This costs one read from the disk for each photo in the list, so show fewer rows on a page if the disk is remote.

This method needs a disk or a visibility. The panel won't start without one.

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Images | `ImageColumn::new` | Read one image or a list. |
| Images from elsewhere | `ImageColumn::related` | Load the images of a page in one call. |
| Description | `alt`, `decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Fallback | `default_url` | Show an image when the field is empty. |
| Dimensions | `image_height`, `image_width`, `image_size` | Set one or both dimensions in pixels. |
| Shape | `square`, `circular` | Crop images to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | Overlap photos and set the space around each one. |
| Limit | `limit` | Show the first photos and count the rest. |
| Wrapping | `wrap` | Let images continue on another line. |
| Viewer | `openable` | Open a photo over the list. |
| Card | `card_image` | Use the first image beside the card title. |
