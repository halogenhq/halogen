---
title: FileUpload
description: FileUpload uploads selected files before saving the form and stores their paths with the record.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: FileUpload
---

`FileUpload` uploads selected files before saving the form and stores their paths with the record.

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

**Binds to:** single-file text columns or list-of-path columns, including nullable variants.

**Compiles only on:** the file-path column types accepted by the constructor. The drop zone accepts browse, drop and paste input, reports per-file progress and waits for uploads before saving. Stored paths identify files; they do not grant permission to submit another record’s files.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Storage disk](#disk) | `disk` | `impl Into<String>`, `&str` | Store files on the named configured disk. |
| [Storage directory](#directory) | `directory` | `impl Into<String>`, `&str` | Store files below the supplied directory on the selected disk. |
| [File URLs](#visibility) | `visibility` | `FileVisibility` | Choose public or signed URLs with `FileVisibility`. |
| [Image-only uploads](#image) | `image` | — | Accept images verified from file content and show thumbnails. |
| [Portrait uploads](#avatar) | `avatar` | — | Use one circular portrait. |
| [Editing before upload](#image_editor) | `image_editor` | — | Open crop, rotate and flip controls before uploading an image. |
| [Available crop shapes](#image_editor_aspect_ratios) | `image_editor_aspect_ratios` |  | Offer the supplied `AspectRatio` values in the image editor and start with the first shape. |
| [Circular crop](#circle_cropper) | `circle_cropper` | — | Crop through a circular frame and store a square PNG whose corners are transparent. |
| [Automatic crop](#automatically_crop_to) | `automatically_crop_to` | `AspectRatio`, `u32` | Crop images about their center to the supplied aspect ratio before upload. |
| [Automatic resize](#automatically_resize_to_width) | `automatically_resize_to_width` | `AspectRatio`, `u32` | Scale down images wider than the supplied pixel width before uploading. |
| [Accepted file types](#accepted_file_types) | `accepted_file_types` | MIME types or extensions | Allow the supplied MIME types, wildcard groups or extensions. |
| [Minimum file size](#min_size_kb) | `min_size_kb` | `u32` | Require each file to contain at least the configured number of 1,024-byte kilobytes. |
| [Maximum file size](#max_size_kb) | `max_size_kb` | `u32` | Cap each file in 1,024-byte kilobytes. |
| [Image dimensions](#image_dimensions) | `image_dimensions` | `ImageDimensions`, `AspectRatio` | Require pixel bounds built with `ImageDimensions`. |
| [Image shape](#image_aspect_ratio) | `image_aspect_ratio` | `ImageDimensions`, `AspectRatio` | Require the supplied aspect ratio within one pixel of rounding. |
| [Minimum file count](#min_files) | `min_files` | `u32` | Require at least the supplied number of files in a list-valued field. |
| [Maximum file count](#max_files) | `max_files` | `u32` | Cap a list’s file count. |
| [Stored order](#reorderable) | `reorderable` | — | Expose movement controls and save the chosen sequence in the list column. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | — | Add up and down buttons alongside the drag handles, providing another way to change list order. |
| [Append order](#append_files) | `append_files` | — | Append uploaded files after existing files instead of inserting them at the start. |
| [Concurrent uploads](#max_parallel_uploads) | `max_parallel_uploads` | `u32` | Limit the number of simultaneous file uploads. |
| [Download links](#downloadable) | `downloadable` | — | Offer links for stored files. |
| [Open links](#openable) | `openable` | — | Offer a link to open a stored file in another tab, using the same signed-link protection as downloads. |
| [File names without thumbnails](#without_previews) | `without_previews` | — | Display file names instead of image previews. |
| [Removal controls](#without_deleting) | `without_deleting` | — | Remove deletion controls. |
| [Pasted files](#without_pasting) | `without_pasting` | — | Stop the focused drop zone from accepting pasted files. |
| [File arrangement](#panel_layout) | `panel_layout` | `PanelLayout` | Use `PanelLayout::List` for rows or `PanelLayout::Grid` for square tiles. |
| [Original file names](#store_file_names_in) | `store_file_names_in` | a column | Save original names in another declared field: a single nullable string or a list’s JSON map keyed by path. |
| [Stored file names](#file_name_with) | `file_name_with` | `Fn(&str) -> String` | Compute a file name with `Fn(&str) -> String`. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## How uploads work

`POST {panel}/uploads` checks each file and retains it temporarily for one day. Encrypted tokens bind uploads to the session, form target and field path. Save accepts matching uploads and paths already belonging to that record and field. Foreign paths and tokens fail with `422`. Resource access, action authorization or schema-page access gates the corresponding target. Copies participate in save handling, and removed files are deleted after commit; a failed save does not authorize deleting stored files.

## Storage

Choose the disk and directory for stored paths. [File deployment](../deployment/files.md) covers production disks, temporary cleanup and private access.

### Storage disk [#disk]

Store files on the named configured disk. The default disk is private unless the configuration chooses otherwise.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### Storage directory [#directory]

Store files below the supplied directory on the selected disk.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### File URLs [#visibility]

Choose public or signed URLs with `FileVisibility`. The public disk defaults to public URLs; signed previews last 30 minutes.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

## Images

Image preparation happens before upload. Dimension-aware preparation accounts for EXIF orientation, so server dimensions match the displayed image. JPEG, PNG and WebP can be rewritten; GIF and BMP pass through without that rewrite.

### Image-only uploads [#image]

Accept images verified from file content and show thumbnails. Supported formats include JPEG, PNG, GIF, BMP and WebP; SVG is refused.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### Portrait uploads [#avatar]

Use one circular portrait. The browser crops about the image’s center and scales a square to 500 pixels before uploading.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### Editing before upload [#image_editor]

Open crop, rotate and flip controls before uploading an image. Cancel skips that file. Configured aspect ratio and dimension bounds constrain the crop.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Available crop shapes [#image_editor_aspect_ratios]

Offer the supplied `AspectRatio` values in the image editor and start with the first shape.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### Circular crop [#circle_cropper]

Crop through a circular frame and store a square PNG whose corners are transparent.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### Automatic crop [#automatically_crop_to]

Crop images about their center to the supplied aspect ratio before upload. An explicit image-editor crop takes precedence.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### Automatic resize [#automatically_resize_to_width]

Scale down images wider than the supplied pixel width before uploading. Smaller images are not enlarged.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

## Rules of each file

Validate individual files independently from the number of files. The drop zone states type, count, size and image constraints before selection; server checks decide acceptance at upload and save.

### Accepted file types [#accepted_file_types]

Allow the supplied MIME types, wildcard groups or extensions. The browser gives early feedback; the server checks the file’s content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### Minimum file size [#min_size_kb]

Require each file to contain at least the configured number of 1,024-byte kilobytes.

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### Maximum file size [#max_size_kb]

Cap each file in 1,024-byte kilobytes. Upload requests separately obey the server’s 16 MB limit unless `LimitUploads` raises it.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### Image dimensions [#image_dimensions]

Require pixel bounds built with `ImageDimensions`. The upload route and save enforce the dimensions.

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### Image shape [#image_aspect_ratio]

Require the supplied aspect ratio within one pixel of rounding. The image editor uses this crop shape.

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### Minimum file count [#min_files]

Require at least the supplied number of files in a list-valued field.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### Maximum file count [#max_files]

Cap a list’s file count. The drop zone refuses additional files by name when the list is full.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

A list stores file paths in the sequence shown. Movement controls and append order determine that sequence.

### Stored order [#reorderable]

Expose movement controls and save the chosen sequence in the list column.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### Movement buttons [#reorderable_with_buttons]

Add up and down buttons alongside the drag handles, providing another way to change list order.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### Append order [#append_files]

Append uploaded files after existing files instead of inserting them at the start.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### Concurrent uploads [#max_parallel_uploads]

Limit the number of simultaneous file uploads. Remaining files wait until a running upload finishes.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Edit and View show retained files. Removing a control does not turn a submitted path into trusted input. A single file can still be replaced when its remove button is hidden.

### Download links [#downloadable]

Offer links for stored files. Private links are signed and require record-view access; original names are used when retained.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### Open links [#openable]

Offer a link to open a stored file in another tab, using the same signed-link protection as downloads.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### File names without thumbnails [#without_previews]

Display file names instead of image previews.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### Removal controls [#without_deleting]

Remove deletion controls. This presentation option does not replace server count rules or field authorization.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### Pasted files [#without_pasting]

Stop the focused drop zone from accepting pasted files.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### File arrangement [#panel_layout]

Use `PanelLayout::List` for rows or `PanelLayout::Grid` for square tiles.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### Original file names [#store_file_names_in]

Save original names in another declared field: a single nullable string or a list’s JSON map keyed by path. Upload-derived names override submitted values; incompatible shapes stop boot.

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### Stored file names [#file_name_with]

Compute a file name with `Fn(&str) -> String`. Both input and output use only the last path segment; a random enclosing directory prevents collisions.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{FileUpload, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// "Aria Headphones Manual.PDF" is stored as ".../aria-headphones-manual.pdf".
FileUpload::new(Product::manual)
    .file_name_with(|name: &str| name.to_lowercase().replace(' ', "-"))
#     ,))
# }
# fn main() {}
```

[`file_name_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.file_name_with)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
