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

`FileUpload` accepts selected, dropped or pasted files and stores their paths when the form saves.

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

Files upload individually as they are chosen. Each row shows progress while the field holds a temporary token. Saving copies the file to storage under a generated name retaining its extension. A single-file column receives a path; a multiple-file column receives a JSON list of paths.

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

Resource forms, [action modals](../actions/modals.md), [schema pages](../panels/schema-pages.md), JSON [`Repeater`](repeater.md) items and [`Builder`](builder.md) blocks use `POST {panel}/uploads`. The route validates each file and holds it on the panel's files disk for one day. The form waits for pending uploads before submitting.

Encrypted tokens identify the session's CSRF token, form target and field path, such as `items.photo`. Authorization and token consumption depend on the target:

| The field belongs to | Who may upload for it | What takes its token |
|---|---|---|
| A resource's create or edit form | A user whom the policy lets `create`, or `update` the record that the upload names | The form's save |
| The modal of a record action or a resource action | A user to whom the record offers the action, and whom its `authorize` admits | The action's run |
| A schema page's form | A user who may open the page | The page's submit |
| The modal of a page's header action | A user who may open the page and run the action | The action's run |

The user must also pass [field authorization](field-authorization.md) to see and edit the upload field. Denial returns `403`; an unknown file-field path returns `404`.

A save accepts a matching token, `null` or a stored path already belonging to that record and field. Other values return `422`, for example "The selected manual is invalid." The transaction copies uploads to storage; after commit, temporary uploads and replaced files are deleted. Failed action handling removes its stored copies and retains temporary uploads for retry. Deleting a record leaves its files in storage.

[`halogen:prune`](../production/workers.md) removes unused temporary files. Uploads are limited to 60 files per user per minute; excess requests receive `429`. Configure [`max_pending_upload_bytes`](../production/files.md) to bound waiting bytes. A request must also fit the 16 MB limit unless `LimitUploads` raises it.

Bulk-action modals, user-menu action modals and has-many repeater items reject upload fields at boot. [Relation-manager](../resources/relation-managers.md) forms show them locked.

## Storage

### `disk`

`FileUpload::disk` selects a configured disk. Without it, files use the private default disk.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### `directory`

`FileUpload::directory` places files beneath a directory on the chosen disk, such as `products`.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### `visibility`

`FileUpload::visibility` chooses public or signed URLs. The disk named `public` defaults to public URLs; other disks default to private URLs. Signed previews last 30 minutes:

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

[Store uploads and files](../production/files.md) explains production storage configuration.

## Images

### `image`

`FileUpload::image` enables image previews and restricts content to JPEG, PNG, GIF, BMP and WebP. SVG is rejected. Image-preparation options enable the same restriction.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### `avatar`

`FileUpload::avatar` presents one image as a circular portrait. Before upload, the browser crops a square around its center and resizes it to 500 pixels.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### `image_editor`

`FileUpload::image_editor` opens crop, rotate and flip controls before upload. Cancelling skips the image. Crops follow `image_aspect_ratio` and minimum `image_dimensions`. The editor loads in a separate chunk; the row shows **Cropping** beside the file name while it is open:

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

`FileUpload::image_editor_aspect_ratios` offers crop ratios such as `[AspectRatio::new(16, 9), AspectRatio::SQUARE]`. The editor initially selects the first ratio.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### `circle_cropper`

`FileUpload::circle_cropper` gives the editor a circular pan-and-zoom frame. It writes a square PNG with transparent corners.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### `automatically_crop_to`

`FileUpload::automatically_crop_to` crops around the image center to the specified ratio. A crop selected in the image editor takes precedence.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### `automatically_resize_to_width`

`FileUpload::automatically_resize_to_width` shrinks images wider than the supplied pixel width before upload.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

Image preparation and dimension checks orient supported images using EXIF data before the server reads their header dimensions. Browser preparation writes JPEG, PNG and WebP; GIF and BMP upload unchanged.

## Rules of each file

The upload route checks file rules, and saving rechecks waiting files' sizes and image shapes. Browser type and size checks provide earlier feedback; the server still validates the files.

### `accepted_file_types`

`FileUpload::accepted_file_types` accepts MIME types, wildcard groups and extensions, such as `application/pdf`, `image/*` and `pdf`. Server validation checks content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### `min_size_kb`

`FileUpload::min_size_kb` sets a minimum in 1,024-byte kilobytes. A smaller file reports "The manual field must be at least 10 kilobytes."

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### `max_size_kb`

`FileUpload::max_size_kb` sets the per-file maximum. An oversized file reports "The manual field must not be greater than 20480 kilobytes." The request-size limit applies independently.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### `image_dimensions`

`FileUpload::image_dimensions` accepts pixel bounds built with `ImageDimensions::new()` and `min_width`, `max_width`, `min_height` or `max_height`. A failure reports, for example, "The banner field must be at least 1200 pixels wide."

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### `image_aspect_ratio`

`FileUpload::image_aspect_ratio` requires the supplied ratio within one pixel of rounding and uses it for the crop editor. A mismatch reports "The banner field must have an aspect ratio of 16:9."

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### `min_files`

`FileUpload::min_files` requires a minimum number of files on a list column.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### `max_files`

`FileUpload::max_files` limits list length and stops the browser accepting more files at that count.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

### `reorderable`

`FileUpload::reorderable` adds drag handles and writes files in their displayed order. With a handle focused, Space or Enter picks it up, arrows move it and Space or Enter drops it. Escape cancels. Screen readers announce the movement.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### `reorderable_with_buttons`

`FileUpload::reorderable_with_buttons` adds up and down buttons beside the reorder handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### `append_files`

`FileUpload::append_files` places selected files after the existing list rather than before it.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### `max_parallel_uploads`

`FileUpload::max_parallel_uploads` caps simultaneous requests. Queued files begin uploading as active requests finish. This chain appends photos after the cover and uploads at most two at once:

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

Edit and View show image thumbnails or file names. These options control the displayed links and retained names.

### `downloadable`

`FileUpload::downloadable` adds a download link for each stored file. Retained original names supply download names. A private link is signed and requires permission to view the record.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### `openable`

`FileUpload::openable` adds a link to open the stored file in another tab, using the same signing rules as downloads.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### `without_previews`

`FileUpload::without_previews` shows file names in place of image thumbnails.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### `without_deleting`

`FileUpload::without_deleting` removes the clear control. Users can still replace a single file or add files to a list.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### `without_pasting`

`FileUpload::without_pasting` stops the drop zone accepting files from the clipboard.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### `panel_layout`

`FileUpload::panel_layout` chooses rows with `PanelLayout::List` or larger thumbnails beside one another with `PanelLayout::Grid`.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### `store_file_names_in`

`FileUpload::store_file_names_in` saves original names in another field of the same form, often a hidden field. One file uses `Option<String>`; a list uses `Json<BTreeMap<String, String>>` keyed by stored path. Uploads determine these names regardless of submitted name values, while storage keeps generated names.

Incompatible shapes stop boot, for example "`images` holds a list of files but `manual_name` one name".

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### `file_name_using`

`FileUpload::file_name_using` derives a storage name from the original file name's last path segment. Only the returned name's last segment is used. A random subdirectory for each file prevents collisions:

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

Try submitting a path that the product does not own and assert its field error. [Test forms](../testing/forms.md) also covers uploading files and submitting their tokens.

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
