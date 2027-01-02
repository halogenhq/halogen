# File Upload

Let your team upload files and images, and choose where to keep them.

## Introduction

A file upload lets your team drop a file on the form or browse for one. You may add it for a text column:

```rs title="src/admin/resources/products.rs" preview="A Manual field holding aria-manual.pdf, with a button to replace it."
use halogen::form::{FileUpload, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([FileUpload::new(Product::manual)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

The column holds the file's path. The file itself goes to one of your application's [disks](#choosing-where-files-go).

A file uploads as soon as someone chooses it, but it isn't part of the record yet. When they save the form, Halogen moves the file to its place and writes the path. The server checks each file twice, on upload and on save.

The form only accepts two kinds of files: those already on the record, and those uploaded in this field during the same session in the last day.

Like every field, a file upload has methods for its [label, help and required mark](fields.md).

The file belongs to its record. To use one file in many records, build a [file library](../resources/file-library.md).

To attach files through Spatie's media library, use the [Media Library plugin](https://halogenhq.dev/plugins/media-library).

## Uploading several files

To accept several files, use a column that holds a list. Its type is `Json<Vec<String>>`, or an `Option` of it:

```rs title="src/admin/resources/products.rs" preview="An Images field holding three files, with room to drop more."
FileUpload::new(Product::images),
```

You don't need to call a method for this.

### Limiting the number of files

You may set the lowest and highest number of files using `min_files` and `max_files`:

```rs title="src/admin/resources/products.rs" preview="An empty Images field that says how many files it takes."
FileUpload::new(Product::images).min_files(1).max_files(8),
```

The field tells your team both numbers before they upload anything.

### Reordering files

The files are saved in the order they appear, so your store may use the first photo as the cover. You may let your team move the files using the `reorderable` method:

```rs title="src/admin/resources/products.rs" preview="Three images, each with a handle and buttons to move it up or down."
FileUpload::new(Product::images).reorderable(),
```

Each file gets a handle to drag it by, and buttons that move it up or down. In a [grid](#panel_layout), the buttons move a picture back or forward. The handles also work from the keyboard. Press Space to pick up a file, move it with the arrow keys and press Space again.

You may leave out the buttons using `without_reordering_buttons`. Some people can't drag, so only do this if the order hardly matters:

```rs title="src/admin/resources/products.rs" preview="Three images, each with a handle and no buttons to move it."
FileUpload::new(Product::images)
    .reorderable()
    .without_reordering_buttons(),
```

### Adding files to the end

By default, the latest files go to the start of the list. If the first one is your cover, you may add them to the end using `append_files`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images).append_files(),
```

### Uploading a few at a time

By default, the browser uploads all the chosen files at once. For a slow connection, you may limit how many files upload together using `max_parallel_uploads`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images).max_parallel_uploads(2),
```

You may use `max_parallel_uploads` on any upload. The other methods of this section need a list, and the code doesn't compile on a single file.

## Choosing where files go

By default, files go to the root of your application's default disk. You may choose another disk using `disk` and a folder using `directory`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images)
    .disk("public")
    .directory("products"),
```

Each file gets a random name, so two uploads never replace each other. To keep the original name, see [file names](#keeping-file-names).

### Public and private files

Files on the disk named `public` have public URLs. On any other disk, the form shows them with signed URLs that work for at least 30 minutes. If another disk is public, such as an S3 bucket, you may say so using `visibility`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images)
    .disk("s3")
    .directory("products")
    .visibility(FileVisibility::Public),
```

This only chooses the kind of URL. It doesn't change the permissions of the bucket. To show the bucket's images in the form, allow the disk in your [content security policy](../production/security.md#allowing-the-files-of-a-disk).

The form shows a private file only to a user who may view the record that holds it. For [related records](repeater.md#editing-related-records) that the form edits, the policy of each one decides.

## Limiting what your team may upload

### File types

You may limit the types using `accepted_file_types`. Pass MIME types such as `application/pdf`, groups such as `image/*` or extensions such as `pdf`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::manual).accepted_file_types(["application/pdf"]),
```

The server looks at the content of the file, not only at its name.

### File sizes

The `min_size` and `max_size` methods take a number of kilobytes, each of 1,024 bytes. This manual may be as large as 20 MB:

```rs title="src/admin/resources/products.rs" preview="An empty Manual field that says it takes a file of up to 20 MB."
FileUpload::new(Product::manual)
    .min_size(10)
    .max_size(20_480),
```

The upload also has to fit your server's own limit. In Laravel, this is 16 MB unless you raise it with `LimitUploads`.

### Uploads waiting to be saved

Each user may send 60 uploads per minute. By default, there is no limit on the total size of the files they have waiting to be saved. You may set one in bytes, for all forms together, using the panel's `max_pending_upload_bytes` method:

```rs title="src/admin/mod.rs"
.max_pending_upload_bytes(200 * 1024 * 1024)
```

An upload that goes over it gets a `422` response, and the form shows the error on the file.

## Uploading images

The `image` method only accepts images, and shows a preview of each one:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images).image(),
```

### Checking the shape and size

If a photo has to fit a place on your site, you may check its proportions using `image_aspect_ratio`. The `image_dimensions` method checks its width and height in pixels:

```rs title="src/admin/resources/categories.rs" preview="An empty Image field that asks for an aspect ratio of 16:9 and at least 1200 pixels of width."
FileUpload::new(Category::image)
    .image()
    .image_aspect_ratio(AspectRatio::new(16, 9))
    .image_dimensions(ImageDimensions::new().min_width(1200)),
```

The width and the height each take a minimum and a maximum, and you may set any of the four. This photo must have between 800 and 4,000 pixels on each side:

```rs title="src/admin/resources/categories.rs" preview="An empty Image field that asks for 800 to 4000 pixels of width and of height."
FileUpload::new(Category::image).image().image_dimensions(
    ImageDimensions::new()
        .min_width(800)
        .max_width(4000)
        .min_height(800)
        .max_height(4000),
),
```

The server checks the image after any cropping. The proportions may be off by one pixel, since cropping rounds the size.

### Cropping before the upload

You may let your team crop a photo of the wrong shape instead of refusing it. The `image_editor` method opens each photo in an editor, where they may also turn and flip it:

```rs title="src/admin/resources/categories.rs"
FileUpload::new(Category::image).image_editor(),
```

If you set an aspect ratio, the crop keeps it. Otherwise, your team crops as they like. If they close the editor, the photo isn't added.

To offer a few shapes to choose from, use `image_editor_aspect_ratios`. The editor opens with the first one, even if the field has an aspect ratio of its own:

```rs title="src/admin/resources/categories.rs"
FileUpload::new(Category::image).image_editor_aspect_ratios([
    AspectRatio::new(16, 9),
    AspectRatio::SQUARE,
]),
```

For a round logo or portrait, use `circle_cropper`. The corners of the saved image are transparent:

```rs title="src/admin/resources/categories.rs"
FileUpload::new(Category::image).circle_cropper(),
```

Both methods also turn on the editor. The server still checks the aspect ratio that you require, so only offer shapes that pass.

### Cropping and resizing automatically

You may also prepare photos without asking. The `automatically_crop_to` method crops each one around its center. The `automatically_resize_to_width` method makes wide photos smaller:

```rs title="src/admin/resources/categories.rs"
FileUpload::new(Category::image)
    .image()
    .automatically_crop_to(AspectRatio::new(16, 9))
    .automatically_resize_to_width(2400),
```

A photo that is already narrower keeps its size.

The browser does this for JPEG, PNG and WebP images. Other images, such as GIFs, upload as they are. If your site depends on the result, also [check the shape and size](#checking-the-shape-and-size).

### Uploading an avatar

For a profile picture, you may use the `avatar` method. It crops the image to a square of at most 500 pixels and shows it in a circle. The column must hold one file:

```rs title="src/admin/resources/categories.rs" preview="An empty Image field with a round placeholder beside the place to drop an image."
FileUpload::new(Category::image).avatar(),
```

## Changing how files appear

### Showing images in a grid

By default, each file has a row. You may show photos side by side using `panel_layout`:

```rs title="src/admin/resources/products.rs" preview="Three pictures side by side in a grid, each with its name and a delete button."
FileUpload::new(Product::images)
    .image()
    .panel_layout(PanelLayout::Grid),
```

To go back to rows, pass `PanelLayout::List`.

### Hiding the previews

If the names are enough, you may leave out the previews using `without_previews`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::images).image().without_previews(),
```

### Opening and downloading files

You may let your team look at a stored file over the form using `openable`. The `downloadable` method adds a button that downloads it:

```rs title="src/admin/resources/products.rs" preview="A Manual field holding aria-manual.pdf, with buttons to open, download and remove it."
FileUpload::new(Product::manual).openable().downloadable(),
```

Images, PDFs, audio and video open in the same [viewer as on a View page](../infolists/file-entry.md#opening-a-file), so nobody loses what they have typed. The server finds out the type from the content of the file. For any other type, a download button takes the place of the one that opens it.

For a private file, the buttons only appear if the user may view the record that holds it.

## Limiting what the form offers

If your team should replace a file rather than remove it, you may hide the delete button using `without_deleting`:

```rs title="src/admin/resources/products.rs" preview="A Manual field holding a file without a button to remove it."
FileUpload::new(Product::manual).without_deleting(),
```

They may still replace the file, or add others to a list. The field may also stay empty. If a product must have a manual, use `required` as on [any field](fields.md#requiring-a-value).

By default, your team may also paste a file from the clipboard. You may turn this off using `without_pasting`:

```rs title="src/admin/resources/products.rs"
FileUpload::new(Product::manual).without_pasting(),
```

## Keeping file names

Since each file gets a random name, you may want to keep the name it had. The `store_file_names_in` method saves it in a second column. That column needs a field of its own in the form, such as a [hidden field](hidden.md):

```rs title="src/admin/resources/products.rs" preview="A Manual field showing the original name, Aria Headphones Manual.pdf."
FileUpload::new(Product::manual).store_file_names_in(Product::manual_name),
Hidden::new(Product::manual_name),
```

The form shows the file under this name and uses it for downloads. The second column's type is `Option<String>`. For a list of files, use `Json<BTreeMap<String, String>>`, which holds each name by its path.

### Choosing the stored name

If the name on the disk matters, pass a function to `file_name_with`. It receives the original name and returns the one to store:

```rs title="src/admin/resources/products.rs"
// "Aria Headphones Manual.PDF" becomes "aria-headphones-manual.pdf".
FileUpload::new(Product::manual)
    .file_name_with(|name: &str| name.to_lowercase().replace(' ', "-")),
```

Halogen puts each of these files in a random folder of its own, so two files may have the same name.

## Keeping or removing stored files

When someone replaces or removes a file and saves, Halogen deletes the old file from the disk. When a record is permanently deleted, its files are deleted too. If the save or the delete fails, the record keeps its files.

Halogen also deletes files that were uploaded but never saved, after a day. This needs the [scheduled cleanup](../production/queues-and-files.md#schedule-halogenprune).

Before it deletes a file, Halogen searches the forms of the resources in the same panel, and keeps a file that another record still uses. It doesn't search other panels, custom pages, other relation managers or your own tables. If one of them uses the same files, you may keep the files of a deleted record using `without_deleting_files_with_record`:

```rs title="src/admin/resources/products.rs"
// The confirmation emails of past orders link to the manual.
FileUpload::new(Product::manual).without_deleting_files_with_record(),
```

## Available methods

A file upload also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Upload | `FileUpload::new` | Upload one file, or several into a list. |
| Count | `min_files`, `max_files` | Limit the number of files. |
| Order | `reorderable`, `without_reordering_buttons` | Move the files in a list, or by their handles alone. |
| Position | `append_files` | Add the latest files to the end. |
| Simultaneous uploads | `max_parallel_uploads` | Upload a few files at a time. |
| Place | `disk`, `directory` | Choose the disk and folder. |
| URLs | `visibility` | Use public or signed URLs. |
| Types | `accepted_file_types` | Limit the types of file. |
| Size | `min_size`, `max_size` | Limit each file's size in kilobytes. |
| Waiting uploads | `max_pending_upload_bytes` | Limit each user's unsaved uploads, on the panel. |
| Images | `image` | Accept images and preview them. |
| Shape | `image_aspect_ratio`, `image_dimensions` | Check an image's proportions and pixels. |
| Proportions | `AspectRatio::new`, `AspectRatio::SQUARE` | Give a width and a height, such as 16 and 9. |
| Pixels | `ImageDimensions::new`, `min_width`, `max_width`, `min_height`, `max_height` | Limit the width and height. |
| Editor | `image_editor`, `image_editor_aspect_ratios`, `circle_cropper` | Crop, turn and flip an image first. |
| Preparation | `automatically_crop_to`, `automatically_resize_to_width` | Crop or scale images in the browser. |
| Avatar | `avatar` | Take one square image and show it round. |
| Layout | `panel_layout` | Show files in rows or a grid. |
| Previews | `without_previews` | Show names without previews. |
| Viewing | `openable`, `downloadable` | Open a stored file over the form, or download it. |
| Removing | `without_deleting` | Hide the delete button. |
| Pasting | `without_pasting` | Ignore pasted files. |
| Original name | `store_file_names_in` | Save the name in another column. |
| Stored name | `file_name_with` | Choose the name on the disk. |
| Deleted records | `without_deleting_files_with_record` | Keep files after their record. |
