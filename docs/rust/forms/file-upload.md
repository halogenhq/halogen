---
title: FileUpload
description: Upload one file or a list and store the paths with a record.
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

A `FileUpload` field transfers a file as soon as the user picks, drops or pastes it. The form waits for the uploads before saving their paths.

## Usage

`ProductResource` groups photos and a manual in **Media**. The grid holds up to eight images. The team can drag a photo into first place to choose the cover. The second field accepts one PDF and keeps its original name in `Product::manual_name`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/1]{meta='title="src/admin/resources/products.rs"'}

The drop zone shows progress for each file. The form waits for uploads to finish before saving. The manual's 20,480 KB field limit also needs a [multipart request limit](#max_size) large enough for the file and form data.

**Binds to:** `String` for a single path or `Json<Vec<String>>` for a list. Both accept nullable forms.

**Compiles only on:** columns implementing `FilePath`. Use a path column in place of a numeric column such as `Product::stock`.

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
| [Storage disk](#disk) | `disk` | `impl Into<String>` | Choose a filesystem disk. |
| [Storage directory](#directory) | `directory` | `&str` | Set a path prefix. |
| [File URLs](#visibility) | `visibility` | `FileVisibility` | Choose public or signed links. |
| [Image-only uploads](#image) | `image` | | Accept supported images. |
| [Portrait uploads](#avatar) | `avatar` | | Prepare a portrait. |
| [Editing before upload](#image_editor) | `image_editor` | | Let the user adjust the image. |
| [Available crop shapes](#image_editor_aspect_ratios) | `image_editor_aspect_ratios` | `impl IntoIterator<Item = AspectRatio>` | Offer preset crop ratios. |
| [Circular crop](#circle_cropper) | `circle_cropper` | | Crop through a circle. |
| [Automatic crop](#automatically_crop_to) | `automatically_crop_to` | `AspectRatio` | Center a crop. |
| [Automatic resize](#automatically_resize_to_width) | `automatically_resize_to_width` | `u32` | Scale down wide images. |
| [Accepted file types](#accepted_file_types) | `accepted_file_types` | `impl IntoIterator<Item = impl Into<String>>` | Limit formats. |
| [Minimum file size](#min_size) | `min_size` | `u32` | Enforce a minimum size. |
| [Maximum file size](#max_size) | `max_size` | `u32` | Enforce a maximum size. |
| [Image dimensions](#image_dimensions) | `image_dimensions` | `ImageDimensions` | Check pixel dimensions. |
| [Image shape](#image_aspect_ratio) | `image_aspect_ratio` | `AspectRatio` | Require a ratio. |
| [Minimum file count](#min_files) | `min_files` | `u32` | Require a minimum count. |
| [Maximum file count](#max_files) | `max_files` | `u32` | Limit the list length. |
| [Stored order](#reorderable) | `reorderable` | | Allow movement by handle. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | | Add movement buttons. |
| [Append order](#append_files) | `append_files` | | Put additions last. |
| [Concurrent uploads](#max_parallel_uploads) | `max_parallel_uploads` | `u32` | Limit simultaneous transfers. |
| [Download links](#downloadable) | `downloadable` | | Offer downloads. |
| [Open links](#openable) | `openable` | | Open stored files separately. |
| [File names without thumbnails](#without_previews) | `without_previews` | | Show names alone. |
| [Removal controls](#without_deleting) | `without_deleting` | | Hide removal controls. |
| [Files of a deleted record](#without_deleting_files_with_record) | `without_deleting_files_with_record` | | Keep the files when their record is deleted. |
| [Pasted files](#without_pasting) | `without_pasting` | | Ignore clipboard files. |
| [File arrangement](#panel_layout) | `panel_layout` | `PanelLayout` | Choose rows or tiles. |
| [Original file names](#store_file_names_in) | `store_file_names_in` | a column | Retain original names. |
| [Stored file names](#file_name_with) | `file_name_with` | `Fn(&str) -> String` | Choose stored filenames. |

[Field basics](field-basics.md) covers access and placement. See [Validation rules](validation-rules.md) for file errors.

## How uploads work

Each file goes to `POST {panel}/uploads`. The endpoint checks authorization and the field's file rules. It holds the upload for a day and returns an encrypted token tied to the session, form and field path. A user can upload up to 60 files per minute.

Use uploads on resource Create and Edit forms, schema pages and record pages. Record actions, resource actions and page header actions can collect files in a modal. Bulk actions and user menu actions reject file fields at boot. Relation manager forms lock their file fields.

A [repeater](repeater.md) or [builder](builder.md) uses the item's field path. For example, all items in a list can share `variants.photo`. The target's policy or action authorization still applies.

A save accepts matching tokens and paths the record already holds in that field. Other values return `422`. A save with file fields runs in a transaction, whatever the panel's [`database_transactions`](../../panels/configuration.md) sets, and copies the uploads to their destination inside it. Once it commits, Halogen removes the uploads and the files the record dropped. Once it rolls back, Halogen removes the copies, and the uploads wait for the user to save again. When the commit's answer is lost, every file stays. A listener that fails after the commit leaves the save and its files in place, and the user reads that it saved.

## Storage

Choose where the disk stores files and how the panel links to them. [Store uploads and generated files](../deployment/files.md) covers disk configuration and cleanup.

### Storage disk [#disk]

`FileUpload::disk` takes a configured filesystem disk name. Omit it to use the application's default disk.

[`disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.disk)

### Storage directory [#directory]

`directory` sets the directory within the disk. The product form keeps photos under `products` and PDFs under `manuals`.

[`directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.directory)

### File URLs [#visibility]

The `public` disk uses public links by default. Set `FileVisibility::Public` explicitly for a bucket serving store images. `FileVisibility::Private` uses signed links that expire after 30 minutes.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/3]{meta='title="src/admin/resources/products.rs"'}

[`visibility` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.visibility)

## Images

The browser applies EXIF orientation before cropping and resizing JPEG, PNG and WebP images. It sends GIF and BMP files unchanged. The server checks the dimensions of the resulting upload.

### Image-only uploads [#image]

`image` shows thumbnails and checks file content for JPEG, PNG, GIF, BMP or WebP. SVG fails the image check.

[`image` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image)

### Portrait uploads [#avatar]

`avatar` displays one image in a circle. The browser centers a square crop and scales it down to at most 500 pixels wide.

[`avatar` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.avatar)

### Editing before upload [#image_editor]

In a category form, use `image_editor` for a banner. The user can crop, rotate or flip the image before upload. **Cancel** skips that file. This field requires a 16:9 crop at least 1,200 pixels wide and scales widths above 2,400 down to 2,400.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/4]{meta='title="src/admin/resources/products.rs"'}

[`image_editor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor)

### Available crop shapes [#image_editor_aspect_ratios]

`image_editor_aspect_ratios` takes a list of `AspectRatio` values. The first shape is selected when the editor opens.

[`image_editor_aspect_ratios` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_editor_aspect_ratios)

### Circular crop [#circle_cropper]

`circle_cropper` uses a circular frame. The resulting square PNG has transparent corners.

[`circle_cropper` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.circle_cropper)

### Automatic crop [#automatically_crop_to]

`automatically_crop_to` centers the crop at the given ratio. An explicit crop in the editor takes precedence.

[`automatically_crop_to` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_crop_to)

### Automatic resize [#automatically_resize_to_width]

`automatically_resize_to_width` takes pixels. Images narrower than the limit keep their width.

[`automatically_resize_to_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.automatically_resize_to_width)

## Rules of each file

The drop zone describes the constraints before selection. Halogen checks individual files on upload and again when the form saves. File counts apply to the list.

### Accepted file types [#accepted_file_types]

`accepted_file_types` accepts MIME types such as `application/pdf`, wildcards such as `image/*` and extensions such as `pdf`. The browser filters choices and the server checks the content.

[`accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.accepted_file_types)

### Minimum file size [#min_size]

Set `min_size` in units of 1,024 bytes. Each file must meet the minimum on its own.

[`min_size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_size)

### Maximum file size [#max_size]

Set `max_size` in the same units. Laravel Rust defaults to a 16 MB multipart request limit. Allow room in `LimitUploads` for the largest file plus the rest of the request. A request above that limit returns `413` before the field rules run.

[`max_size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_size)

### Image dimensions [#image_dimensions]

`image_dimensions` takes `ImageDimensions`. The banner's `min_width(1200)` rejects a narrower crop even when the original image was wide enough.

[`image_dimensions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_dimensions)

### Image shape [#image_aspect_ratio]

`image_aspect_ratio` constrains the editor and permits one pixel of rounding on the server.

[`image_aspect_ratio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.image_aspect_ratio)

### Minimum file count [#min_files]

`min_files` sets the least number of paths a list must contain.

[`min_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.min_files)

### Maximum file count [#max_files]

`max_files` bounds the list. After eight product photos, the drop zone names each further file it refuses.

[`max_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_files)

## Lists of files

The stored path list follows the order the user sees. Upload concurrency controls how many transfers run together.

### Stored order [#reorderable]

`reorderable` gives each file a handle for pointer or keyboard movement. Put the cover first before saving.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable)

### Movement buttons [#reorderable_with_buttons]

`reorderable_with_buttons` gives users up and down buttons next to the handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.reorderable_with_buttons)

### Append order [#append_files]

The field normally inserts a file first. Use `append_files` to keep the current cover in place.

[`append_files` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.append_files)

### Concurrent uploads [#max_parallel_uploads]

This product field appends photos and lets the team move them with buttons. `max_parallel_uploads(2)` runs two transfers at a time. The rest wait for a slot.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/5]{meta='title="src/admin/resources/products.rs"'}

[`max_parallel_uploads` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.max_parallel_uploads)

## Showing and keeping files

Edit and View display the record's files. Display settings don't expand the set of paths a save accepts. The files last as long as their record.

### Download links [#downloadable]

`downloadable` offers a link that downloads each stored file under its original name, which [`store_file_names_in`](#store_file_names_in) keeps, or else under its stored name. The link is signed with the name and lasts 30 minutes. A private file's link shows only to a user whom the policy lets view the record.

[`downloadable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.downloadable)

### Open links [#openable]

`openable` opens the file in another tab. Private links follow the same signing rules.

[`openable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.openable)

### File names without thumbnails [#without_previews]

`without_previews` replaces thumbnails with filenames.

[`without_previews` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_previews)

### Removal controls [#without_deleting]

`without_deleting` hides removal buttons. A single-file input can still accept a replacement. Use field access to prevent changes.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting)

### Files of a deleted record [#without_deleting_files_with_record]

Deleting a product for good deletes its photos and its manual too, once the delete commits. A move to the [trash](../../resources/soft-deletes.md) keeps them until the permanent delete, and a delete that rolls back keeps them all. The rule covers single and bulk deletes, a relation manager's, and those through the HTTP API and the MCP server. It also covers the files in a [repeater](repeater.md)'s items and a [builder](builder.md)'s blocks, and the images attached in a [rich](rich-editor.md) or [Markdown](markdown-editor.md) editor.

Halogen deletes a file only when it can tell that the file belongs to the record. A file stays when:

- another row holds it in a column that a file field of the panel's resources writes, whatever its tenant and even in the trash.
- its path isn't one that this field gives a file, such as a default image, a seeded photo or a file under another directory.
- a file field over the same column sets `without_deleting_files_with_record`.

Set it on files that something outside the panel's file fields uses, such as a table without a file field, a published page or another panel:

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/8]{meta='title="src/admin/resources/products.rs"'}

The panel also keeps the files of a [record store](../../resources/record-stores.md)'s records, whose `delete` removes what the store holds, of a field that only a [record page](../../resources/record-pages.md) has, of related rows that the database's cascade deletes and no form of the record edits, and of a row that the application deletes itself.

When the disk refuses to delete a file, Halogen reports the error and dispatches [`FilesNotDeleted`](../reference/events.md#write-events), and the [activity log](../../resources/activity-log.md) names the file under the record.

[`without_deleting_files_with_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_deleting_files_with_record)

### Pasted files [#without_pasting]

`without_pasting` keeps the focused drop zone from accepting clipboard files.

[`without_pasting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.without_pasting)

### File arrangement [#panel_layout]

`PanelLayout::List` places one file per row. `PanelLayout::Grid` uses square tiles for the photos in the example.

[`panel_layout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.panel_layout)

### Original file names [#store_file_names_in]

`store_file_names_in` needs a companion field in the form. Use `Option<String>` for a single name or a JSON map keyed by path for several. Boot rejects an incompatible shape. The save takes names from the uploads even if the request supplies other names.

[`store_file_names_in` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.store_file_names_in)

### Stored file names [#file_name_with]

`file_name_with` receives only the last segment of the original name. Halogen also keeps only the last segment of its result. A random directory per file prevents collisions. This manual field lowercases the name and replaces spaces with dashes.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/6]{meta='title="src/admin/resources/products.rs"'}

[`file_name_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FileUpload.html#method.file_name_with)

## Testing

With the manual upload registered, this [test](../testing/forms.md) submits a path the product never held. It checks the error on `manual`, reloads the product and verifies that the column remains empty.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/file_upload.rs#forms/file-upload/7]{meta='title="tests/products.rs"'}

For schema and record pages, see [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
