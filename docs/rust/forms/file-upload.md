---
title: FileUpload
description: FileUpload uploads the files a user picks before the form saves, and stores their paths in the record's column.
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

`FileUpload` uploads the files a user picks, drops or pastes before the form saves, and stores their paths in the record's column.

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

The product's photos are a list of up to eight images in a grid, and its manual is one PDF whose original name the hidden `manual_name` keeps. The drop zone takes files from the file browser, a drop or a paste, shows each file's progress, and holds the form's save until every upload has finished.

**Binds to:** a column of one path, `String` or `Option<String>`, or of a list of paths, `Json<Vec<String>>` or an `Option` of one.

**Compiles only on:** the column types above, which implement `FilePath`. Any other column fails to compile:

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
| [Storage disk](#disk) | `disk` | `impl Into<String>` | Stores the files on a configured disk. |
| [Storage directory](#directory) | `directory` | `&str` | Stores the files under a directory of the disk. |
| [File URLs](#visibility) | `visibility` | `FileVisibility` | Links the files through public or signed URLs. |
| [Image-only uploads](#image) | `image` | | Takes images alone, checked by their content, and shows thumbnails. |
| [Portrait uploads](#avatar) | `avatar` | | Takes one portrait, shown in a circle. |
| [Editing before upload](#image_editor) | `image_editor` | | Opens crop, rotate and flip controls before an image uploads. |
| [Available crop shapes](#image_editor_aspect_ratios) | `image_editor_aspect_ratios` | `impl IntoIterator<Item = AspectRatio>` | Offers these shapes in the image editor. |
| [Circular crop](#circle_cropper) | `circle_cropper` | | Crops through a circle into a square PNG with transparent corners. |
| [Automatic crop](#automatically_crop_to) | `automatically_crop_to` | `AspectRatio` | Crops each image about its center before it uploads. |
| [Automatic resize](#automatically_resize_to_width) | `automatically_resize_to_width` | `u32` | Scales each image down to a width in pixels before it uploads. |
| [Accepted file types](#accepted_file_types) | `accepted_file_types` | `impl IntoIterator<Item = impl Into<String>>` | Takes only these types. |
| [Minimum file size](#min_size_kb) | `min_size_kb` | `u32` | Refuses a file under this many kilobytes. |
| [Maximum file size](#max_size_kb) | `max_size_kb` | `u32` | Refuses a file over this many kilobytes. |
| [Image dimensions](#image_dimensions) | `image_dimensions` | `ImageDimensions` | Refuses an image outside these pixel bounds. |
| [Image shape](#image_aspect_ratio) | `image_aspect_ratio` | `AspectRatio` | Refuses an image of another shape. |
| [Minimum file count](#min_files) | `min_files` | `u32` | Requires at least this many files in a list. |
| [Maximum file count](#max_files) | `max_files` | `u32` | Takes at most this many files in a list. |
| [Stored order](#reorderable) | `reorderable` | | Lets the user reorder a list by its handles. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | | Adds up and down buttons beside the handles. |
| [Append order](#append_files) | `append_files` | | Adds uploads at the end of a list. |
| [Concurrent uploads](#max_parallel_uploads) | `max_parallel_uploads` | `u32` | Uploads at most this many files at once. |
| [Download links](#downloadable) | `downloadable` | | Links each stored file for download. |
| [Open links](#openable) | `openable` | | Links each stored file to open in a new tab. |
| [File names without thumbnails](#without_previews) | `without_previews` | | Shows file names in place of image thumbnails. |
| [Removal controls](#without_deleting) | `without_deleting` | | Hides the remove buttons. |
| [Pasted files](#without_pasting) | `without_pasting` | | Stops the drop zone from taking pasted files. |
| [File arrangement](#panel_layout) | `panel_layout` | `PanelLayout` | Lays the files out as rows or as a grid of tiles. |
| [Original file names](#store_file_names_in) | `store_file_names_in` | a column | Keeps each file's original name in another column. |
| [Stored file names](#file_name_with) | `file_name_with` | `Fn(&str) -> String` | Names each stored file from its original name. |

[Field basics](field-basics.md) describes the options that every field shares: its label, its access and its place in the grid. [Validation rules](validation-rules.md) lists the rules beside the file rules here.

## How uploads work

Each file uploads on its own, as the user picks it, to `POST {panel}/uploads`. The route checks the file against the field's rules and keeps it for a day, then answers an encrypted token that binds the upload to the user's session and to the field it is for. That field is one of a form that takes files:

- a resource's create or edit form;
- a schema page's form, or a record page's form on one record;
- the modal of a record or resource action, or of a page's header action.

A field in a repeater's items or a builder's blocks uploads under its path, such as `variants.photo`, which every item shares. A bulk action's modal and a user menu action's take no files, so the boot check refuses a file field in them, and a relation manager's forms show their file fields locked.

The save takes the tokens of its own target and field, and the paths that the record holds in that field already. A token of another form or field, or a path that the record never held, fails the save with a `422`. Each target keeps its own access: the resource's policy, the action's `authorize`, or the page's policy decides who may upload for it. A user uploads at most 60 files a minute. The save writes the paths in its transaction, and deletes the files that it replaced or removed once the transaction commits; a save that fails deletes nothing.

## Storage

The disk and the directory decide where a file's path points. [Store uploads and generated files](../deployment/files.md) covers the disks themselves, the cleanup of the day's uploads and private files.

### Storage disk [#disk]

`disk` names a disk of the application's filesystem configuration. Without it, the field uses the configuration's default disk, which keeps its files private unless the configuration says otherwise.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### Storage directory [#directory]

`directory` stores the files under a directory of the disk, such as `products`, so the column holds `products/...` paths.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### File URLs [#visibility]

`visibility` takes `FileVisibility::Public`, which links the files through the disk's public URLs, or `FileVisibility::Private`, which signs each link for 30 minutes. A field on the `public` disk is public unless it says otherwise:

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

The browser prepares an image before it uploads: it turns the image upright by its EXIF orientation, then crops and scales it as the options below ask, so the dimensions that the server checks are the ones the user sees. It rewrites a JPEG, PNG or WebP, and uploads a GIF or BMP as it is.

### Image-only uploads [#image]

`image` takes JPEG, PNG, GIF, BMP and WebP images, which the server recognizes by the file's content rather than its name, and refuses SVG. The field shows each image as a thumbnail.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### Portrait uploads [#avatar]

`avatar` takes one image, shown in a circle. The browser crops it to a square about its center and scales it to 500 pixels before it uploads.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### Editing before upload [#image_editor]

`image_editor` opens each picked image in an editor with crop, rotate and flip controls before it uploads, and Cancel leaves that file out. The field's shape and pixel bounds hold the crop to what the rules take:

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

`image_editor_aspect_ratios` offers its `AspectRatio`s as the editor's crop shapes, and the editor opens on the first.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### Circular crop [#circle_cropper]

`circle_cropper` crops through a circular frame and stores a square PNG whose corners are transparent.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### Automatic crop [#automatically_crop_to]

`automatically_crop_to` crops each image about its center to its `AspectRatio` before it uploads. A crop that the user made in the image editor wins over it.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### Automatic resize [#automatically_resize_to_width]

`automatically_resize_to_width` scales an image wider than its width in pixels down to it before it uploads, and leaves a narrower image as it is.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

## Rules of each file

These rules check each file on its own, as it uploads and again as the form saves. The drop zone names the types, sizes, counts and image bounds that it takes before the user picks a file, and the server's checks decide.

### Accepted file types [#accepted_file_types]

`accepted_file_types` takes MIME types such as `application/pdf`, groups such as `image/*`, or extensions such as `pdf`. The browser refuses another type at once, and the server checks the file's content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### Minimum file size [#min_size_kb]

`min_size_kb` refuses a file under its size, in kilobytes of 1,024 bytes.

[`min_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size_kb)

### Maximum file size [#max_size_kb]

`max_size_kb` refuses a file over its size, in kilobytes of 1,024 bytes. The upload route also refuses a request over the server's limit of 16 MB, which the application's `LimitUploads` middleware raises.

[`max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size_kb)

### Image dimensions [#image_dimensions]

`image_dimensions` takes `ImageDimensions` bounds, such as `ImageDimensions::new().min_width(1200)`, and refuses an image outside them, as it uploads and as the form saves.

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### Image shape [#image_aspect_ratio]

`image_aspect_ratio` refuses an image whose shape differs from its `AspectRatio` by more than a pixel of rounding. The image editor crops to that shape.

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### Minimum file count [#min_files]

`min_files` requires at least its count of files in a list's field.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### Maximum file count [#max_files]

`max_files` takes at most its count of files in a list's field. Once the list is full, the drop zone names each further file that it refuses.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

A list's column holds its paths in the order the field shows them, which the options below let the user change.

### Stored order [#reorderable]

`reorderable` gives each file a handle that moves it by pointer or by keyboard, and the save writes the order the user chose.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### Movement buttons [#reorderable_with_buttons]

`reorderable_with_buttons` adds up and down buttons beside the handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### Append order [#append_files]

`append_files` adds each upload at the end of the list, where it goes first without it.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### Concurrent uploads [#max_parallel_uploads]

`max_parallel_uploads` uploads at most its count of files at once, and the others wait for one to finish:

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

The edit and View pages show the files that the record holds. The options below change how they show; none of them lets the save take a path that the record didn't hold, and a field of one file can still be replaced when its remove button is hidden.

### Download links [#downloadable]

`downloadable` links each stored file for download, under its original name when the field keeps one. A private file's link is signed, and only a user whom the policy lets view the record may follow it.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### Open links [#openable]

`openable` links each stored file to open in a new tab, signed as a download link is.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### File names without thumbnails [#without_previews]

`without_previews` shows each file's name where an image would show a thumbnail.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### Removal controls [#without_deleting]

`without_deleting` hides the remove buttons. It changes what the field shows, while the count rules and the field's access still decide what the save takes.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### Pasted files [#without_pasting]

`without_pasting` stops the focused drop zone from taking files pasted from the clipboard.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### File arrangement [#panel_layout]

`panel_layout` takes `PanelLayout::List`, one file per row, or `PanelLayout::Grid`, square tiles.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### Original file names [#store_file_names_in]

`store_file_names_in` keeps each file's original name in another column of the form: an `Option<String>` for a field of one file, or a JSON map from path to name for a list. The save writes the names that the uploads carried, whatever the input says for that column, and the boot check refuses a column of another shape.

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### Stored file names [#file_name_with]

`file_name_with` names each stored file from the last segment of its original name, and keeps only the last segment of what the closure returns. Each file sits in a random directory of its own, so two files of one name never collide:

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

Submit a path that the record never held, and check that the save refuses it and leaves the column as it was. [Test forms](../testing/forms.md) shows typed input and the field-error assertions, and [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) the uploads of a schema or record page's form.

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
