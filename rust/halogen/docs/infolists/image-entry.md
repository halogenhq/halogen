# Image Entry

Show a record's photos from a disk, a URL or a plugin's table, size, crop and stack them, and open them over the page.

## Introduction

An image entry shows a photo or a list of photos. Pass the field that holds them to `ImageEntry::new` and name the files' disk using `disk`:

```rs title="src/admin/resources/products.rs" preview="A photo of headphones."
use halogen::entries::{ImageEntry, Infolist};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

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

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([ImageEntry::new(Product::images)
            .alt("Photo of the product")
            .disk("public")])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

If the field already holds URLs, leave out the disk. If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value).

An image entry only works in an infolist. In a form, a [file upload](../forms/file-upload.md) shows the photos your team has uploaded.

## Describing the photos

A screen reader can't see a photo. It announces the text you pass to `alt` instead. If the text around a photo already says what it shows, use `decorative` to let screen readers skip it:

```rs title="src/admin/resources/products.rs" preview="One photo of headphones followed by a count of two more."
ImageEntry::new(Product::images)
    .decorative()
    .disk("public")
    .limit(1),
```

Every image entry over a field of the model needs one of the two.

Until you call one, the compiler won't accept the entry:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::entries::{ImageEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([ImageEntry::new(Product::images).disk("public")])
}
```

The compiler reports:

```text
error[E0277]: `halogen::entries::ImageEntry<app::models::Product, Option<laravel::db::json::Json<Vec<String>>>>` isn't a component of an `Infolist<app::models::Product>`
```

## Choosing the kind of URL

A file upload saves a path, and Halogen turns it into a URL. Use the same disk as the upload. By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes.

If you keep public photos on another disk, you may ask for public URLs using `visibility`:

```rs title="src/admin/resources/products.rs"
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("s3")
    .visibility(FileVisibility::Public),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

### Skipping missing files

A photo may be gone from the disk while its path is still on the record. You may leave such photos out using `check_file_existence`:

```rs title="src/admin/resources/products.rs"
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .check_file_existence(),
```

Halogen looks up each path on the disk every time the page opens, which takes time on a remote disk. The check needs a disk or a visibility, and the panel fails to start without one.

### Showing a fallback image

If there's no photo to show, you may show a stand-in using `default_url`. Here, `NO_PHOTO_URL` holds a URL such as `/images/no-photo.svg`:

```rs title="src/admin/resources/products.rs" preview="A gray picture of mountains in place of the photos."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .default_url(NO_PHOTO_URL),
```

## Showing photos that a plugin stores

A [plugin](../plugins/index.md) or a [field of your own](../customization/custom-components.md#storing-a-value-in-another-table) may keep the photos in another table. Pass the type of the field's value and the field's name to `ImageEntry::related`, such as `ImageEntry::related::<MediaCollection<Product>>("photos")`.

The entry shows the photos to a user who may see the field. Each photo brings its own name and URL, so you don't need `alt` or a disk. A file without a URL, such as a PDF, shows as an icon.

A photo may also have a caption, such as who took it. Set the `caption` of its `NamedImage`, and the entry shows it under the photo. Photos that you [stack](#showing-several-photos) show no captions.

## Sizing the photos

By default, photos are 128 pixels tall and keep their proportions. You may set another height using `size`:

```rs title="src/admin/resources/products.rs" preview="Three small photos, each 64 pixels tall."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .size(64),
```

To give every photo the same width too, use `image_width`. Halogen crops a photo that doesn't fit:

```rs title="src/admin/resources/products.rs" preview="Two wide photos, each 128 by 64 pixels, cropped at the top and bottom."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .size(64)
    .image_width(128),
```

### Cropping to a shape

You may crop each photo to a square using `square`:

```rs title="src/admin/resources/products.rs" preview="Two square photos."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .size(96)
    .square(),
```

To crop them to circles, use `circular`:

```rs title="src/admin/resources/products.rs" preview="Two round photos."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .size(96)
    .circular(),
```

## Showing several photos

If a product has many photos, you may overlap them using `stacked`. To show the first few and count the others, use `limit`:

```rs title="src/admin/resources/products.rs" preview="Two overlapping photos followed by a count of one more."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .size(96)
    .stacked()
    .limit(2),
```

Both methods need a list. The compiler rejects them on a column that holds one photo.

By default, each photo overlaps the last by 8 pixels and has a 2-pixel ring around it. You may change both using `overlap` and `ring`. The ring may be between 0 and 8 pixels wide:

```rs title="src/admin/resources/products.rs" preview="Two round photos overlapping by 12 pixels, each with a 3-pixel ring."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .circular()
    .stacked()
    .ring(3)
    .overlap(12),
```

### Wrapping onto another line

By default, photos stay on one line. If you want to see each of them in full, use `wrap`:

```rs title="src/admin/resources/products.rs" preview="Three photos that continue on another line in a narrow container."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .wrap(),
```

## Opening the photos

You may let your team open a photo in full size over the page using `openable`:

```rs title="src/admin/resources/products.rs" preview="A photo of headphones open in a viewer over the page, with buttons to zoom, download it and go to the next of three photos."
ImageEntry::new(Product::images)
    .alt("Photo of the product")
    .disk("public")
    .openable(),
```

In the viewer, they may zoom in, download the photo and walk through the others with the arrow keys. A stack of photos opens at the first one. If the entry has a limit, the viewer also shows the photos beyond it. The [file entry](file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. An SVG shows in the entry as usual, but doesn't open.

This method needs a disk or a visibility, and the panel won't start without one.

It works on the View page only. The panel won't start if you use it in a table row's infolist or an action's modal, or on an entry that is also a link.

## Available methods

An image entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Photos | `ImageEntry::new` | Read one image or a list. |
| Photos of a plugin | `ImageEntry::related` | Show photos that another table or service holds. |
| Description | `alt`, `decorative` | Describe the photos or let screen readers skip them. |
| Storage | `disk`, `visibility` | Choose a disk and public or signed URLs. |
| Missing files | `check_file_existence` | Leave out photos that aren't on the disk. |
| Fallback | `default_url` | Show an image when there's no photo. |
| Dimensions | `size`, `image_width` | Set the height and width in pixels. |
| Shape | `square`, `circular` | Crop the photos to squares or circles. |
| Stack | `stacked`, `overlap`, `ring` | Overlap the photos and set the space around each. |
| Limit | `limit` | Show the first photos and count the others. |
| Wrapping | `wrap` | Let the photos continue on another line. |
| Viewer | `openable` | Open a photo over the page. |
