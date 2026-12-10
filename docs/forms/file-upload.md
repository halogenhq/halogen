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

`FileUpload` takes the files a user drops, pastes or browses for, uploads each one as it arrives, and stores their paths when the form saves.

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

The field is a drop zone with a **browse** button that the field's label names, so a press on the label opens the file picker too. Under its call to drop, the zone states what the field takes before the user picks anything: "Up to 20480 KB." for the manual, "Up to 8 files." for the photos, and an image's shape and bounds, such as "An aspect ratio of 16:9." and "At least 640 px wide.". A file of a type the field doesn't take, or one past the number it has room for, is refused in the browser with its name, as in "spec.docx isn't a type that this field takes.", and screen readers hear how many files the zone took.

Each file uploads on its own as it arrives, with its progress bar, while the field holds a temporary token for it. Saving copies the file to storage under a generated name that keeps its extension. A single-file column receives a path; a multiple-file column receives a JSON list of paths.

A single-file field that holds a file keeps a smaller zone with a **Replace** button, which its label names, and a file dropped there or picked through it takes the place of the first once the form saves.

**Binds to:** `String`, `Json<Vec<String>>` and nullable versions of either.

**Compiles only on:** file-path columns. File-count limits, reordering and `append_files` also require a list column.

<details>
<summary>Compiler rejection</summary>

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

Use the shared [field options](field-basics.md) for labels, visibility and access restrictions.

## How uploads work

Resource forms, [action modals](../actions/modals.md), [schema pages](../panels/schema-pages.md), JSON [`Repeater`](repeater.md) items and [`Builder`](builder.md) blocks upload to `POST {panel}/uploads`. The route validates each file and holds it on the panel's files disk for one day. The form waits for its pending uploads before it submits.

An encrypted token ties each upload to the session's CSRF token, the form it belongs to and the field's path, such as `items.photo`. Who may upload, and what spends the token, depends on where the field sits:

| The field belongs to | Who may upload for it | What takes its token |
|---|---|---|
| A resource's create or edit form | A user whom the policy lets `create`, or `update` the record that the upload names | The form's save |
| The modal of a record action or a resource action | A user to whom the record offers the action, and whom its `authorize` admits | The action's run |
| A schema page's form | A user who may open the page | The page's submit |
| The modal of a page's header action | A user who may open the page and run the action | The action's run |

The user must also pass [field authorization](field-authorization.md) to see and edit the field. A denied upload answers `403`, and an unknown file field's path `404`.

A save accepts a matching token, `null` or a stored path that already belongs to that record and field. Any other value answers `422`, such as "The selected manual is invalid." The save's transaction copies the uploads to storage, and once it commits, the temporary uploads and the files they replaced are deleted. An action whose handler fails removes the copies it stored and keeps the temporary uploads for a retry. Deleting a record leaves its files in storage.

[`halogen:prune`](../production/workers.md) removes temporary files that nothing used. A user may upload 60 files a minute, and the 61st answers `429`. [`max_pending_upload_bytes`](../production/files.md) bounds the bytes that wait for a save. A request must also fit the 16 MB request limit unless `LimitUploads` raises it.

The boot check refuses a file field in a bulk action's modal, a user-menu action's modal and a has-many repeater's items. [Relation manager](../resources/relation-managers.md) forms show the field locked.

## Storage

### `disk`

`FileUpload::disk` picks a configured disk. Without it, files go to the private default disk.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### `directory`

`FileUpload::directory` stores the files under a directory of the disk, such as `products`.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### `visibility`

`FileUpload::visibility` chooses public or signed URLs. The disk named `public` serves public URLs unless told otherwise, and every other disk signed ones. A signed preview lasts 30 minutes:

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

[`visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.visibility)

[Store uploads and files](../production/files.md) covers the disks in production.

## Images

### `image`

`FileUpload::image` previews the files and takes only JPEG, PNG, GIF, BMP and WebP, refusing SVG. Every image-preparation option below takes only images too.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### `avatar`

`FileUpload::avatar` shows one image as a round portrait. Before it uploads, the browser crops a square around the image's center and scales it to 500 pixels.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### `image_editor`

`FileUpload::image_editor` opens crop, rotate and flip controls before each image uploads, and Cancel skips the image. The crop keeps to `image_aspect_ratio` and to the minimum `image_dimensions`. The editor loads from a chunk of its own, and the file's row says **Cropping** beside its name while it's open:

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

`FileUpload::image_editor_aspect_ratios` offers the editor's crop shapes, such as `[AspectRatio::new(16, 9), AspectRatio::SQUARE]`, and opens on the first.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### `circle_cropper`

`FileUpload::circle_cropper` gives the editor a round frame that the user pans and zooms under. It writes a square PNG with transparent corners.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### `automatically_crop_to`

`FileUpload::automatically_crop_to` crops each image around its center to the ratio you give. A crop the user makes in the image editor wins over it.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### `automatically_resize_to_width`

`FileUpload::automatically_resize_to_width` scales an image wider than the width you give down to it before it uploads.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

A field that prepares images or checks their size or shape turns each image upright by its EXIF orientation before it uploads, so the server reads the dimensions the user sees. The browser writes JPEG, PNG and WebP, and uploads GIF and BMP as they are.

## Rules of each file

The upload route checks each file against the field's rules as it arrives, and the save checks the waiting files' sizes and image shapes again. The browser's checks of type, count and size answer first, and the server's decide. Every message names the field by its label, the upload's as the save's, so the banner's reads "The banner field", never the request's `file`.

### `accepted_file_types`

`FileUpload::accepted_file_types` takes MIME types, wildcard groups and extensions, such as `application/pdf`, `image/*` and `pdf`. The browser refuses a file of another type by its name, and the server checks the file's content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### `min_size_kb`

`FileUpload::min_size_kb` sets the smallest size in kilobytes of 1,024 bytes. A smaller file reports "The manual field must be at least 10 kilobytes."

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### `max_size_kb`

`FileUpload::max_size_kb` sets the largest size of each file, which the zone's hint states: "Up to 20480 KB." for one file, "Up to 20480 KB each." for a list. A larger file reports "The manual field must not be greater than 20480 kilobytes." The request limit applies on its own.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### `image_dimensions`

`FileUpload::image_dimensions` takes pixel bounds built from `ImageDimensions::new()` with `min_width`, `max_width`, `min_height` or `max_height`, and the hint states each, as "At least 1200 px wide.". An image outside them reports, for example, "The banner field must be at least 1200 pixels wide."

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### `image_aspect_ratio`

`FileUpload::image_aspect_ratio` requires the ratio you give, within a pixel of rounding, states it in the hint as "An aspect ratio of 16:9.", and shapes the image editor's crop. Another shape reports "The banner field must have an aspect ratio of 16:9."

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### `min_files`

`FileUpload::min_files` requires at least that many files in a list.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### `max_files`

`FileUpload::max_files` caps a list's length, which the hint states as "Up to 8 files.". The zone takes files only while the list has room, and refuses the rest by name.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

### `reorderable`

`FileUpload::reorderable` gives each file a handle and saves the files in the order they show. A pointer drags a file by its handle. On a focused handle, Space or Enter picks the file up, the arrow keys move it and Space or Enter drops it, while Escape puts it back, and screen readers hear each step.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### `reorderable_with_buttons`

`FileUpload::reorderable_with_buttons` adds up and down buttons beside the handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### `append_files`

`FileUpload::append_files` puts the files the user adds after the list rather than before it.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### `max_parallel_uploads`

`FileUpload::max_parallel_uploads` caps how many files upload at once, and the others wait their turn. This chain adds photos after the cover and uploads two at a time:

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

The Edit and View pages show each image's thumbnail or each file's name. These options choose the links beside them and the names that stay.

### `downloadable`

`FileUpload::downloadable` adds a download link to each stored file, under its original name when the form keeps one. A private file's link is signed and needs the right to view the record.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### `openable`

`FileUpload::openable` adds a link that opens the stored file in another tab, signed as a download is.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### `without_previews`

`FileUpload::without_previews` shows the files' names where their thumbnails would be.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### `without_deleting`

`FileUpload::without_deleting` takes away each file's remove button. The user can still replace a single file through **Replace**, or add files to a list.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### `without_pasting`

`FileUpload::without_pasting` stops the zone from taking files pasted while it has the focus.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### `panel_layout`

`FileUpload::panel_layout` shows the files as rows with `PanelLayout::List`, or as square tiles side by side with `PanelLayout::Grid`.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### `store_file_names_in`

`FileUpload::store_file_names_in` saves the files' original names in another field of the same form, often a hidden one. One file takes an `Option<String>` column, and a list a `Json<BTreeMap<String, String>>` keyed by stored path. The names come from the uploads, whatever the form submits for that field, and storage keeps its generated names.

The boot check refuses shapes that don't match, such as "`images` holds a list of files but `manual_name` one name".

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### `file_name_using`

`FileUpload::file_name_using` derives each file's stored name from the last segment of its original name, and keeps only the last segment of what you return. Each file goes into a random directory of its own, so two files of one name don't collide:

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

Submit a path that the product doesn't own and assert the field's error. [Test forms](../testing/forms.md) covers uploading files and submitting their tokens.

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
