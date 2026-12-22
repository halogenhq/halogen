---
title: File Upload
description: Let your team upload files and images, and choose where to keep them.
type: reference
related:
  - forms/hidden
  - forms/rich-editor
  - forms/validation
  - production/queues-and-files
filament: FileUpload
api:
  rust: halogen::form::FileUpload
  go: halogenhq.dev/halogen/form.FileUpload
---

## Introduction

A file upload lets your team drop a file on the form or browse for one. :rust[Bind it to a text column:]:go[Bind it to a string field:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/1]{meta='title="src/admin/resources/products.rs" preview="A Manual field holding aria-manual.pdf, with a button to replace it."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/1]{meta='title="admin/products.go"'}

The column holds the file's path. The file itself goes to one of your application's [disks](#choosing-where-files-go).

A file uploads as soon as the user chooses it, but it isn't part of the record yet. When they save the form, Halogen moves it to its place and writes the path. It accepts files already on the record, and files uploaded in this field during the same session in the last day. The server checks each file on upload and again on save.

Like every field, a file upload has methods for its [label, help and required mark](fields.md).

## Uploading several files [#multiple]

To accept several files, bind the field to a list. :rust[The column's type is `Json<Vec<String>>`, or an `Option` of it:]:go[The field's type is `db.JSON[[]string]`, or a pointer to it:]

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/list]{meta='title="src/admin/resources/products.rs" preview="An Images field holding three files, with room to drop more."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/list]{meta='title="admin/products.go"'}

There's no method to call because Halogen reads the type.

### Limiting the number of files

You may set how few and how many files the list takes using :rust[`min_files` and `max_files`]:go[`MinFiles` and `MaxFiles`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/count]{meta='title="src/admin/resources/products.rs" preview="An empty Images field that says it takes up to 8 files."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/count]{meta='title="admin/products.go"'}

### Reordering files

The list keeps the files in the order they appear, so you may treat the first photo as the cover. Your team may drag them into place with the :rust[`reorderable`]:go[`Reorderable`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/reorderable]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/reorderable]{meta='title="admin/products.go"'}

The handles also work from the keyboard. Press Space to pick up a file, move it with the arrow keys and press Space again.

To add buttons that move a file up or down, use :rust[`reorderable_with_buttons`]:go[`ReorderableWithButtons`]. It turns on the handles as well:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/5]{meta='title="src/admin/resources/products.rs" preview="Three images, each with a handle and buttons to move it up or down."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/5]{meta='title="admin/products.go"'}

### Adding files to the end

By default, the latest files go to the start of the list. If the first one is your cover, you may add them to the end using :rust[`append_files`]:go[`AppendFiles`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/append-files]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/append-files]{meta='title="admin/products.go"'}

### Uploading a few at a time

The browser uploads all the chosen files at once. On a slow connection, you may limit how many files upload together using :rust[`max_parallel_uploads`]:go[`MaxParallelUploads`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/parallel]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/parallel]{meta='title="admin/products.go"'}

:::rust
The compiler accepts `max_parallel_uploads` on any upload. The other methods of this section need a list.
:::

:::go
You may use `MaxParallelUploads` on any upload. The other methods of this section need a list, and on a single file they stop the panel from starting.
:::

## Choosing where files go

By default, files go to the root of your application's default disk. You may choose another using :rust[`disk`]:go[`Disk`] and a folder using :rust[`directory`]:go[`Directory`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/disk]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/disk]{meta='title="admin/products.go"'}

Each file gets a random name, so two uploads never replace each other. To keep the original name, see [file names](#keeping-file-names).

### Public and private files [#visibility]

Files on the disk named `public` have public URLs. On any other disk, the form shows them with signed URLs that expire after 30 minutes. If a disk such as an S3 bucket is public, you may say so using :rust[`visibility`]:go[`Visibility`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/3]{meta='title="admin/products.go"'}

This method chooses the kind of URL. It doesn't change the bucket's own permissions.

## Limiting what your team may upload

### File types

You may limit the types using :rust[`accepted_file_types`]:go[`AcceptedFileTypes`]. Pass MIME types such as `application/pdf`, groups such as `image/*` or extensions such as `pdf`:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/types]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/types]{meta='title="admin/products.go"'}

The server looks at the file's content, so renaming a file doesn't get it through.

### File sizes

The :rust[`min_size` and `max_size`]:go[`MinSize` and `MaxSize`] methods take a number of kilobytes, each of 1,024 bytes. This manual may be as large as 20 MB:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/sizes]{meta='title="src/admin/resources/products.rs" preview="An empty Manual field that says it takes a file of up to 20 MB."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/sizes]{meta='title="admin/products.go"'}

:::rust
The upload also has to fit your server's own limit. In Laravel, this is 16 MB unless you raise it with `LimitUploads`.
:::

:::go
Without a maximum, an upload may not exceed 16 MB. A larger `MaxSize` raises this limit for you, but a proxy in front of your application may have one of its own.
:::

### Uploads waiting to be saved

Each user may send 60 uploads per minute. By default, there is no limit on how much they may have waiting to be saved. You may set one in bytes, across all forms, using the panel's :rust[`max_pending_upload_bytes`]:go[`MaxPendingUploadBytes`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-5]{meta='title="admin/panel.go"'}

An upload that goes over it gets a `422` response, and the form shows the error on the file.

## Uploading images

The :rust[`image`]:go[`Image`] method accepts only images and shows a preview of each one:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/image]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/image]{meta='title="admin/products.go"'}

### Checking the shape and size

If a photo has to fit a place on your site, you may check its proportions using :rust[`image_aspect_ratio`]:go[`ImageAspectRatio`]. The :rust[`image_dimensions`]:go[`ImageDimensions`] method checks its width and height in pixels:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/4]{meta='title="src/admin/resources/categories.rs" preview="An empty Image field that asks for an aspect ratio of 16:9 and at least 1200 pixels of width."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/4]{meta='title="admin/categories.go"'}

You may set any of the four limits on the width and height. This photo must have between 800 and 4,000 pixels on each side:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/image-dimensions]{meta='title="src/admin/resources/categories.rs" preview="An empty Image field that asks for 800 to 4000 pixels of width and of height."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/image-dimensions]{meta='title="admin/categories.go"'}

The server checks the image after any cropping, and allows a pixel for rounding in the proportions.

### Cropping before the upload

Rather than reject a photo of the wrong shape, you may let the user crop it. The :rust[`image_editor`]:go[`ImageEditor`] method opens each photo in an editor, where they may also turn and flip it:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/image-editor]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/image-editor]{meta='title="admin/categories.go"'}

If you set an aspect ratio, the crop keeps it. Otherwise, the user crops freely. Closing the editor leaves the photo out.

To let the user choose between a few shapes, use :rust[`image_editor_aspect_ratios`]:go[`ImageEditorAspectRatios`]. The editor opens with the first, whatever the field's own aspect ratio:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/editor-ratios]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/editor-ratios]{meta='title="admin/categories.go"'}

For a round logo or portrait, use :rust[`circle_cropper`]:go[`CircleCropper`]. The corners of the saved image are transparent:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/circle-cropper]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/circle-cropper]{meta='title="admin/categories.go"'}

Both methods also turn on the editor. The server still checks the aspect ratio you require, so offer only shapes that pass.

### Cropping and resizing automatically

You may also prepare photos without asking. The :rust[`automatically_crop_to`]:go[`AutomaticallyCropTo`] method crops each one around its center, and :rust[`automatically_resize_to_width`]:go[`AutomaticallyResizeToWidth`] scales down those that are too wide:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/crop-and-resize]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/crop-and-resize]{meta='title="admin/categories.go"'}

A photo that is already narrower keeps its size.

The browser does this work for JPEG, PNG and WebP images. Other images, such as GIFs, upload as they are. Keep the checks above if your site depends on the result.

### Uploading an avatar

For a profile picture, you may use the :rust[`avatar`]:go[`Avatar`] method. It crops the image to a square, scales it down to at most 500 pixels and shows it in a circle. Use it on a column that holds one file:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/avatar]{meta='title="src/admin/resources/categories.rs" preview="An empty Image field with a round placeholder beside the place to drop an image."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/avatar]{meta='title="admin/categories.go"'}

## Changing how files appear

### Showing images in a grid [#panel_layout]

By default, each file has a row. If you upload photos, you may show them side by side using :rust[`panel_layout`]:go[`PanelLayout`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/grid]{meta='title="src/admin/resources/products.rs" preview="Three pictures side by side in a grid, each with its name and a delete button."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/grid]{meta='title="admin/products.go"'}

To go back to rows, pass :rust[`PanelLayout::List`]:go[`schema.PanelLayoutList`].

### Hiding the previews

If the names are enough, you may leave out the previews using :rust[`without_previews`]:go[`WithoutPreviews`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/without-previews]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/without-previews]{meta='title="admin/products.go"'}

### Opening and downloading files

You may let your team look at a stored file over the form using :rust[`openable`]:go[`Openable`]. The :rust[`downloadable`]:go[`Downloadable`] method adds a button that downloads it:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/links]{meta='title="src/admin/resources/products.rs" preview="A Manual field holding aria-manual.pdf, with buttons to open, download and remove it."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/links]{meta='title="admin/products.go"'}

Images, PDFs, audio and video open in the [viewer that a file entry uses](../infolists/file-entry.md#opening-a-file), so nobody loses what they have typed. The server checks each file's first bytes, and any other type of file has a download button in place of the one that opens it.

For a private file, the URLs are signed. The buttons only appear if the user is allowed to view the record.

## Limiting what the form offers

If your team should replace a file rather than remove it, you may hide the delete button using :rust[`without_deleting`]:go[`WithoutDeleting`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/without-deleting]{meta='title="src/admin/resources/products.rs" preview="A Manual field holding a file without a button to remove it."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/without-deleting]{meta='title="admin/products.go"'}

The user may still replace the file, or add others to a list. This doesn't make the field mandatory. If a product must have a manual, use :rust[`required`]:go[`Required`] as on [any field](fields.md#requiring-a-value).

By default, your team may also paste a file from the clipboard. You may turn this off using :rust[`without_pasting`]:go[`WithoutPasting`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/without-pasting]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/without-pasting]{meta='title="admin/products.go"'}

## Keeping file names

Since each file gets a random name, you may want to remember what it was called. The :rust[`store_file_names_in`]:go[`StoreFileNamesIn`] method saves the original name in a second column. That column needs a field of its own in the form, and a [hidden field](hidden.md) will do:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/file-names]{meta='title="src/admin/resources/products.rs" preview="A Manual field showing the original name, Aria Headphones Manual.pdf."'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/file-names]{meta='title="admin/products.go"'}

The form shows the file under this name and uses it for downloads. :rust[The second column's type is `Option<String>`. For a list of files, use `Json<BTreeMap<String, String>>`, which holds each name by its path.]:go[The second field's type is `string` or `*string`. For a list of files, use `db.JSON[map[string]string]`, which holds each name by its path.]

### Choosing the stored name

If the name on the disk matters, pass a function to :rust[`file_name_with`]:go[`FileNameFunc`]. It receives the original name and returns the one to store:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/6]{meta='title="admin/products.go"'}

Halogen puts each of these files in a random folder of its own, so two files with the same name don't collide.

## Keeping or removing stored files [#keep-or-remove-stored-files]

You don't need to clean up after your team. When someone replaces or removes a file and saves, Halogen deletes the old one from the disk. If the save fails, the old file stays.

A file that was uploaded but never saved is deleted after a day. You need the [scheduled cleanup](../production/queues-and-files.md) for this.

Halogen also deletes the files when their record is permanently deleted. Before it does, it searches the forms of the resources in the same panel, and keeps a file that another record still uses.

It doesn't search other panels, custom pages, other relation managers or your own tables. If one of them uses the same files, you may keep them using :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/8]{meta='title="admin/products.go"'}

## Available methods

A file upload also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Upload | `FileUpload::new` | `NewFileUpload` | Upload one file, or several into a list. |
| Count | `min_files`, `max_files` | `MinFiles`, `MaxFiles` | Limit the number of files. |
| Order | `reorderable`, `reorderable_with_buttons` | `Reorderable`, `ReorderableWithButtons` | Move the files in a list. |
| Position | `append_files` | `AppendFiles` | Add the latest files to the end. |
| Simultaneous uploads | `max_parallel_uploads` | `MaxParallelUploads` | Upload a few files at a time. |
| Place | `disk`, `directory` | `Disk`, `Directory` | Choose the disk and folder. |
| URLs | `visibility` | `Visibility` | Use public or signed URLs. |
| Types | `accepted_file_types` | `AcceptedFileTypes` | Limit the types of file. |
| Size | `min_size`, `max_size` | `MinSize`, `MaxSize` | Limit each file's size in kilobytes. |
| Waiting uploads | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | Limit each user's unsaved uploads, on the panel. |
| Images | `image` | `Image` | Accept images and preview them. |
| Shape | `image_aspect_ratio`, `image_dimensions` | `ImageAspectRatio`, `ImageDimensions` | Check an image's proportions and pixels. |
| Proportions | `AspectRatio::new`, `AspectRatio::SQUARE` | `form.AspectRatio` | Give a width and a height, such as 16 and 9. |
| Pixels | `ImageDimensions::new`, `min_width`, `max_width`, `min_height`, `max_height` | `form.ImageDimensions` | Limit the width and height. |
| Editor | `image_editor`, `image_editor_aspect_ratios`, `circle_cropper` | `ImageEditor`, `ImageEditorAspectRatios`, `CircleCropper` | Crop, turn and flip an image first. |
| Preparation | `automatically_crop_to`, `automatically_resize_to_width` | `AutomaticallyCropTo`, `AutomaticallyResizeToWidth` | Crop or scale images in the browser. |
| Avatar | `avatar` | `Avatar` | Take one square image and show it round. |
| Layout | `panel_layout` | `PanelLayout` | Show files in rows or a grid. |
| Previews | `without_previews` | `WithoutPreviews` | Show names without previews. |
| Viewing | `openable`, `downloadable` | `Openable`, `Downloadable` | Open a stored file over the form, or download it. |
| Removing | `without_deleting` | `WithoutDeleting` | Hide the delete button. |
| Pasting | `without_pasting` | `WithoutPasting` | Ignore pasted files. |
| Original name | `store_file_names_in` | `StoreFileNamesIn` | Save the name in another column. |
| Stored name | `file_name_with` | `FileNameFunc` | Choose the name on the disk. |
| Deleted records | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Keep files after their record. |
