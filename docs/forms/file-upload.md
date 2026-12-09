---
title: FileUpload
description: A drop zone that uploads files as the user picks them, checks each against its rules, prepares images in the browser and stores them.
type: reference
related:
  - production/files
  - production/security
  - tables/image-column
  - infolists/image-entry
  - testing/forms
prerequisites:
  - forms
  - core-concepts/writes
filament: FileUpload
---

`FileUpload` is a drop zone that uploads files as the user picks, drops or pastes them, for a column that holds a file's path, or a list column that holds several.

![A product's "Media" section: four photos in a grid, the first marked as the cover, a fifth uploading at 60 percent, and a drop zone reading "Drag and drop files or browse"](/previews/forms/file-upload.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{
    Derive, FileUpload, Form, Hidden, PanelLayout, Section, Select, TextInput,
};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .unique(),
            TextInput::new(Product::sku).label("SKU").required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .required(),
            Section::new("Media").schema((
                // The first photo is the cover on the store's pages.
                FileUpload::new(Product::images)
                    .image()
                    .disk("public")
                    .directory("products")
                    .reorderable()
                    .max_files(8)
                    .panel_layout(PanelLayout::Grid),
                FileUpload::new(Product::manual)
                    .disk("public")
                    .directory("manuals")
                    .accepted_file_types(["application/pdf"])
                    .max_size_kb(20_480)
                    .store_file_names_in(Product::manual_name)
                    .downloadable(),
                Hidden::new(Product::manual_name),
            )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Each file uploads on its own the moment it arrives, with its progress, and the field holds a token in its place until the form saves. The save stores each file on the field's disk under a random name that keeps its extension, and writes its path to the column: one path for `manual`, a JSON list of paths for `images`.

**Binds to:** a `String` or `Json<Vec<String>>` column of paths, or an `Option` of one. A list column takes several files.

**Compiles only on a column of paths:**

<details>
<summary><code>FileUpload::new</code> on a number column</summary>

```text
error[E0277]: a file component can't take a column of type `i32`
   --> src/admin/resources/products.rs:6:9
    |
  6 |         FileUpload::new(Product::stock),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column doesn't hold file paths
    |
    = help: the trait `FilePath` is not implemented for `i32`
    = note: `FileUpload` and `ImageColumn` take a `String` or `Json<Vec<String>>` column of paths or URLs, or an `Option` of one
```

</details>

`min_files`, `max_files`, `reorderable`, `reorderable_with_buttons` and `append_files` exist on a list column alone.

## Options

| Method | Takes | Does |
|---|---|---|
| [`disk`](#disk), [`directory`](#directory) | `impl Into<String>`, `&str` | Where the files are stored |
| [`visibility`](#visibility) | `FileVisibility` | Whether the files' URLs are public or signed |
| [`image`](#image) | | Takes only images, and previews them |
| [`avatar`](#avatar) | | One round portrait |
| [`image_editor`](#image_editor), [`image_editor_aspect_ratios`](#image_editor_aspect_ratios), [`circle_cropper`](#circle_cropper) | | Crops, turns and flips images before they upload |
| [`automatically_crop_to`](#automatically_crop_to), [`automatically_resize_to_width`](#automatically_resize_to_width) | `AspectRatio`, `u32` | Prepares images in the browser |
| [`accepted_file_types`](#accepted_file_types) | MIME types or extensions | The types of file it takes |
| [`min_size_kb`](#min_size_kb), [`max_size_kb`](#max_size_kb) | `u32` | Bounds each file's size |
| [`image_dimensions`](#image_dimensions), [`image_aspect_ratio`](#image_aspect_ratio) | `ImageDimensions`, `AspectRatio` | Bounds each image's size and shape |
| [`min_files`](#min_files), [`max_files`](#max_files) | `u32` | Bounds how many files a list holds |
| [`reorderable`](#reorderable), [`reorderable_with_buttons`](#reorderable_with_buttons), [`append_files`](#append_files) | | Orders a list's files |
| [`max_parallel_uploads`](#max_parallel_uploads) | `u32` | How many files upload at once |
| [`downloadable`](#downloadable), [`openable`](#openable) | | Links that download or open each file |
| [`without_previews`](#without_previews), [`without_deleting`](#without_deleting), [`without_pasting`](#without_pasting) | | Turns off previews, removal or pasting |
| [`panel_layout`](#panel_layout) | `PanelLayout` | Lays the files out as a list or a grid |
| [`store_file_names_in`](#store_file_names_in) | a column | Keeps the files' original names |
| [`file_name_using`](#file_name_using) | `Fn(&str) -> String` | Stores each file under a name of your own |

`FileUpload` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## How uploads work

A file field works in a resource's form, in an [action's modal](../actions/modals.md), on a [schema page](../panels/schema-pages.md), and in the items of a [`Repeater`](repeater.md) or the blocks of a [`Builder`](builder.md) over a JSON list. Each file uploads to `POST {panel}/uploads`, which checks it against the field's rules, keeps it on the panel's files disk for a day, and answers a token that the form submits in the file's place. A save waits for every upload to end.

The token is encrypted with the application's key. It is bound to the session, through its CSRF token, to the form or modal the field belongs to, and to the field's path in it, such as `manual`, or `items.photo` in a repeater's items. A target takes only the tokens uploaded for it:

| The field belongs to | Who may upload for it | What takes its token |
|---|---|---|
| A resource's create or edit form | A user whom the policy lets `create`, or `update` the record that the upload names | The form's save |
| The modal of a record action or a resource action | A user to whom the record offers the action, and whom its `authorize` admits | The action's run |
| A schema page's form | A user who may open the page | The page's submit |
| The modal of a page's header action | A user who may open the page and run the action | The action's run |

The user must also see the field and be able to change it, through its [`visible_to` and `editable_by`](field-authorization.md), or the upload is a `403`; a path that names no file field is a `404`.

A save takes, for each file field, a token this session uploaded for it, `null`, or a path that the record already holds in that field. Anything else, such as another product's path, is a `422` under the field's path: "The selected manual is invalid." The save copies each upload to the field's disk inside its transaction and, once the transaction commits, deletes the uploads and every file it took off the record. An action's run keeps its copies once `handle` succeeds and deletes them when it fails, so the user can send the same uploads again. An upload nothing takes within a day stays on the files disk until [`halogen:prune`](../production/workers.md) deletes it. Deleting a record leaves its files in place.

Each user uploads at most 60 files a minute, and a `429` answers beyond that. [`Panel::max_pending_upload_bytes`](../production/files.md) caps the bytes of a user's uploads that may wait for a save at once. An upload request stays under the server's 16 MB limit unless `LimitUploads` raises it.

Some places take no uploads, and the panel fails to boot when a file field sits in one: a bulk action's modal, a user menu action's modal, and the items of a `Repeater::has_many`, whose items are records of their own. A [relation manager](../resources/relation-managers.md)'s forms show their file fields locked.

## Storage

### `disk`

Stores the files on the disk of this name, as `config/filesystems` configures it, rather than the default disk. The default disk is private.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### `directory`

Stores the files in this directory of the disk, such as `"products"`.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### `visibility`

Whether the files have public URLs or signed ones. The disk named `public` is public and every other disk private, unless `FileVisibility::Public` or `FileVisibility::Private` says otherwise. A private file's preview goes through a signed URL that lasts 30 minutes.

```rust,standalone_crate
# use app::*;
# use halogen::form::{FileUpload, FileVisibility, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// The bucket serves the photos to the store, so the previews need no signature.
FileUpload::new(Product::images)
    .image()
    .disk("s3")
    .directory("products")
    .visibility(FileVisibility::Public)
#     ,))
# }
# fn main() {}
```

[Store uploads and files](../production/files.md) covers disks in production.

[`visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.visibility)

## Images

### `image`

Takes only JPEG, PNG, GIF, BMP and WebP images, which the server recognizes by their content, and previews each one. It refuses an SVG, which can carry scripts. Each option below that prepares images implies `image()`.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### `avatar`

A round portrait, such as a person's photo: one square image, which the browser crops about its middle and scales to 500 pixels before it uploads, shown in a circle.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### `image_editor`

Opens each image the user picks in an editor, where they crop, rotate and flip it, then save it to upload it. Cancelling the editor leaves that image out. The crop keeps the field's [`image_aspect_ratio`](#image_aspect_ratio), or else is free, and never shrinks below the minimum width and height of its [`image_dimensions`](#image_dimensions). The editor loads in a chunk of its own the first time it opens, and while the user crops an image, its row reads **Cropping** followed by its name.

```rust,standalone_crate
# use app::*;
# use halogen::form::{AspectRatio, FileUpload, Form, ImageDimensions};
# use crate::models::Category;
# fn form(form: Form<Category>) -> Form<Category> {
#     form.components((
// A shelf's banner fills the store's 16:9 header, 1,200 pixels wide or more.
FileUpload::new(Category::image)
    .label("Banner")
    .disk("public")
    .directory("categories")
    .image_editor()
    .image_aspect_ratio(AspectRatio::new(16, 9))
    .image_dimensions(ImageDimensions::new().min_width(1200))
    .automatically_resize_to_width(2400)
#     ,))
# }
# fn main() {}
```

[`image_editor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor)

### `image_editor_aspect_ratios`

Offers these shapes in the editor, which opens on the first, as `[AspectRatio::new(16, 9), AspectRatio::SQUARE]`.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### `circle_cropper`

Has the user pan and zoom the image under a round frame in the editor, and keeps a square image whose corners are transparent, as a PNG.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### `automatically_crop_to`

Crops each image to this shape about its middle, in the browser, unless the user cropped it in the editor.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### `automatically_resize_to_width`

Scales an image wider than this many pixels down to that width, in the browser, before it uploads.

When a field prepares images, or checks their dimensions or shape, the browser also turns each image upright by its EXIF orientation. The server reads the width and height from the image's header, so it checks the image as the user sees it. A GIF or a BMP, which the browser doesn't write, uploads as it is.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

## Rules of each file

The upload request checks each file against these rules, and the save checks a waiting file's size and image shape again, in case the rules changed after it uploaded. The drop zone turns away a file of the wrong type or size before it uploads, so the user learns at once; the check that counts stays the server's.

### `accepted_file_types`

Takes only files of these types: MIME types such as `application/pdf` or `image/*`, or extensions such as `pdf`, checked by the file's content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### `min_size_kb`

Takes files of at least this many kilobytes of 1,024 bytes: "The manual field must be at least 10 kilobytes."

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### `max_size_kb`

Takes files of at most this many kilobytes: "The manual field must not be greater than 20480 kilobytes." An upload request also stays under the server's 16 MB limit.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### `image_dimensions`

Takes only images within these bounds, in pixels, from `ImageDimensions::new()` with `min_width`, `max_width`, `min_height` and `max_height`: "The banner field must be at least 1200 pixels wide."

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### `image_aspect_ratio`

Takes only images of this shape, within a pixel of rounding: "The banner field must have an aspect ratio of 16:9." The image editor keeps the shape as the user crops.

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### `min_files`

Requires at least this many files in the list.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### `max_files`

Takes at most this many files in the list; the drop zone takes no more once it holds them.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

### `reorderable`

Lets the user put the files in an order, which the column keeps, by dragging a file's handle or from the keyboard: Space or Enter on the handle picks the file up, the arrow keys move it, Space or Enter drops it, and Escape puts it back. Screen readers hear each step.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### `reorderable_with_buttons`

Adds buttons beside each file's handle that move it up and down.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### `append_files`

Adds the files the user picks at the end of the list rather than at its start.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### `max_parallel_uploads`

Uploads at most this many of the files picked together at a time, and the rest as those end.

```rust,standalone_crate
# use app::*;
# use halogen::form::{FileUpload, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// New photos join the end, after the cover.
FileUpload::new(Product::images)
    .image()
    .reorderable_with_buttons()
    .append_files()
    .max_parallel_uploads(2)
#     ,))
# }
# fn main() {}
```

[`max_parallel_uploads` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_parallel_uploads)

## Showing and keeping files

The edit and View pages show each stored file with its preview: a thumbnail for an image, and its name for any other file.

### `downloadable`

Adds a link that downloads each stored file, under its original name when the field keeps names. A private file's link is signed, and shows only to a user whom the policy lets `view` the record.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### `openable`

Adds a link that opens each stored file in a new tab, signed as a download's link is.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### `without_previews`

Shows the files by name, without an image's thumbnail.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### `without_deleting`

Keeps the user from removing a chosen file: they replace it, or add others.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### `without_pasting`

Ignores a file pasted into the drop zone.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### `panel_layout`

Lays the files out as `PanelLayout::Grid`, large thumbnails side by side for photos, rather than `PanelLayout::List`, one file a row.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### `store_file_names_in`

Keeps the names the files had on the user's computer in another field of the same form, such as a `Hidden` one: one file's name in an `Option<String>`, or a list's names by path in a `Json<BTreeMap<String, String>>`. The save writes that field from the uploads it takes, whatever the input holds, and the field shows and downloads each file under its name; the stored file keeps its random name. A list's names on a single-file field, or the other way round, stop the panel's boot with a message such as "`images` holds a list of files but `manual_name` one name".

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### `file_name_using`

Stores each file under the name the closure makes of its original name, in a random directory of its own within the field's directory, so two files of one name never meet. The closure gets the original name's last segment, and only the last segment of what it returns counts.

```rust,standalone_crate
# use app::*;
# use halogen::form::{FileUpload, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// "Aria Headphones Manual.PDF" is stored as ".../aria-headphones-manual.pdf".
FileUpload::new(Product::manual)
    .file_name_using(|name: &str| name.to_lowercase().replace(' ', "-"))
#     ,))
# }
# fn main() {}
```

[`file_name_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.file_name_using)

## Testing

A save takes only tokens and the paths the record already holds. Send another record's path and assert the field's error. [Test forms](../testing/forms.md) covers the helpers.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_keeps_its_own_manual(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let stolen = FormData::new().set(Product::manual, "manuals/someone-elses.pdf");

    app.halogen()
        .update::<ProductResource>(&product.slug, stolen)
        .acting_as(&admin)
        .submitted_from(&app.halogen().edit_url::<ProductResource>(&product.slug))
        .await
        .assert_redirect_back_with_errors(&["manual"]);
    assert!(Product::find_or_fail(product.id).await?.manual.is_none());
    Ok(())
}
```

## See also

- How-to: [Store uploads and files](../production/files.md)
- Reference: [`ImageColumn`](../tables/image-column.md) and [`ImageEntry`](../infolists/image-entry.md), which show the files
- How-to: [Security](../production/security.md), on uploads and their limits
- Testing: [Test forms](../testing/forms.md)
- [`FileUpload` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html)
