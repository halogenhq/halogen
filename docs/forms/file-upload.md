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

`FileUpload` uploads selected, dropped or pasted files and stores their paths when the form saves.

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

Each file uploads immediately with its own progress. The field holds a temporary token until saving copies the file to storage under a generated name that retains its extension. The column receives one path for a single file or a JSON list for multiple files.

**Binds to:** `String`, `Json<Vec<String>>` and their `Option` equivalents.

**Compiles only on:** path columns. File-count limits, reordering and `append_files` require a list column.

<details>
<summary>An upload field bound to a numeric column</summary>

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

`FileUpload` also takes every [field option](field-basics.md).

## How uploads work

Resource forms, [action modals](../actions/modals.md), [schema pages](../panels/schema-pages.md), JSON [`Repeater`](repeater.md) items and [`Builder`](builder.md) blocks upload through `POST {panel}/uploads`. The route validates files and keeps them temporarily on the panel's files disk for one day. Form submission waits for pending uploads.

Encrypted tokens bind to the session's CSRF token, the form target and the field path, such as `items.photo`. Their targets determine authorization and consumption:

| The field belongs to | Who may upload for it | What takes its token |
|---|---|---|
| A resource's create or edit form | A user whom the policy lets `create`, or `update` the record that the upload names | The form's save |
| The modal of a record action or a resource action | A user to whom the record offers the action, and whom its `authorize` admits | The action's run |
| A schema page's form | A user who may open the page | The page's submit |
| The modal of a page's header action | A user who may open the page and run the action | The action's run |

The user must also be able to see and edit the field through [field authorization](field-authorization.md). Denial returns `403`; an unknown file-field path returns `404`.

A save accepts a matching token, `null` or a path already held by the record in that field. Other values fail with `422`, for example "The selected manual is invalid." Saving copies uploads within the transaction and deletes temporary and replaced files after commit. Failed action handling deletes its copies and retains uploads for retry. Deleting a record does not delete its files.

Unused temporary files are removed by [`halogen:prune`](../production/workers.md). Users may upload 60 files per minute before receiving `429`; [`max_pending_upload_bytes`](../production/files.md) limits waiting bytes. Requests also have a 16 MB limit unless raised with `LimitUploads`.

Bulk-action modals, user-menu action modals and has-many repeater items reject file fields at boot. [Relation-manager](../resources/relation-managers.md) forms display them locked.

## Storage

### `disk`

Chooses a configured disk instead of the private default disk.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### `directory`

Sets the storage directory, such as `products`.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### `visibility`

Chooses public or signed URLs with `FileVisibility`. The disk named `public` defaults to public visibility; other disks default to private. Signed preview URLs expire after 30 minutes.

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

[Store uploads and files](../production/files.md) covers production storage.

[`visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.visibility)

## Images

### `image`

Restricts files to JPEG, PNG, GIF, BMP and WebP, recognized from content, and enables previews. SVG is rejected. Image-preparation options also enable this restriction.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### `avatar`

Produces a circular portrait preview from a single square image, cropped centrally and resized to 500 pixels before upload.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### `image_editor`

Opens crop, rotate and flip controls before upload. Cancelling omits that image. Crops respect `image_aspect_ratio` and minimum `image_dimensions`. The editor loads in a separate chunk, and the row displays **Cropping** with the file name while open.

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

Offers crop shapes, such as `[AspectRatio::new(16, 9), AspectRatio::SQUARE]`. The first is selected initially.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### `circle_cropper`

Adds pan and zoom beneath a circular frame. The output is a square PNG with transparent corners.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### `automatically_crop_to`

Crops centrally to the supplied ratio unless the user already cropped in the editor.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### `automatically_resize_to_width`

Shrinks images wider than the supplied pixel width before upload.

Image preparation and dimension checks first orient supported images using EXIF data. The server checks the resulting header dimensions. GIF and BMP files upload unchanged because browser preparation does not write those formats.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

## Rules of each file

Upload requests validate file rules. Saving rechecks waiting files' sizes and image shapes against the field's rules. Browser type and size checks provide earlier feedback without replacing server checks.

### `accepted_file_types`

Accepts MIME types, wildcard MIME groups or extensions, such as `application/pdf`, `image/*` or `pdf`. The server checks content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### `min_size_kb`

Sets the minimum in 1,024-byte kilobytes. Smaller files produce "The manual field must be at least 10 kilobytes."

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### `max_size_kb`

Sets the maximum size. Oversized files produce "The manual field must not be greater than 20480 kilobytes." The request-size limit still applies.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### `image_dimensions`

Sets pixel bounds with `ImageDimensions::new()` and `min_width`, `max_width`, `min_height` or `max_height`. A failing bound reports, for example, "The banner field must be at least 1200 pixels wide."

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### `image_aspect_ratio`

Requires the supplied ratio within one pixel of rounding. Failures report "The banner field must have an aspect ratio of 16:9." The crop editor uses the same shape.

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### `min_files`

Sets the minimum number of files for a list column.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### `max_files`

Sets the maximum list length and prevents adding files past it in the browser.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

### `reorderable`

Adds drag handles and preserves file order. Space or Enter picks up a focused handle; arrows move it; Space or Enter drops it; Escape cancels. Screen readers announce movement.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### `reorderable_with_buttons`

Adds up/down controls beside the handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### `append_files`

Adds selected files at the end instead of the start.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### `max_parallel_uploads`

Limits concurrent uploads. Waiting files start as active requests finish.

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

Edit and View display image thumbnails or file names.

### `downloadable`

Adds a download link, using the original name when names are retained. Private links are signed and require permission to view the record.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### `openable`

Adds an open-in-tab link with the same signing as downloads.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### `without_previews`

Displays image names without thumbnails.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### `without_deleting`

Removes the control for clearing a chosen file. Users can still replace a single file or add others.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### `without_pasting`

Disables file intake from the clipboard.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### `panel_layout`

Chooses `PanelLayout::List` for rows or `PanelLayout::Grid` for larger side-by-side thumbnails.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### `store_file_names_in`

Writes original names into another field in the same form, often a hidden field. A single file uses `Option<String>`; a file list uses `Json<BTreeMap<String, String>>` keyed by path. Saved uploads determine those names regardless of submitted name values. Storage retains generated file names.

Mismatched shapes stop boot, for example "`images` holds a list of files but `manual_name` one name".

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### `file_name_using`

Generates a storage name from the original file's last path segment. Only the last segment of the returned name is used. Each file gets a random subdirectory to prevent collisions.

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

Submit another record's stored path and assert that it is rejected. [Test forms](../testing/forms.md) also covers uploading files and using returned tokens.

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
