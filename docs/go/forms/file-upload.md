---
title: FileUpload
description: Store a path for each file in a record.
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

A `FileUpload` field transfers files as the user selects them. The form waits for each upload to finish before it sends the paths for storage.

## Usage

`form.NewFileUpload` takes a pointer to the probe's field that holds a file's path, or a list of paths:

::include[../../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, or a `*string` for a nullable column, which holds one file's path, and a list field, such as a `db.JSON[[]string]` or a pointer to one, which holds the paths of several files.

**Checked at boot:** the column's type, the setters of a list on a field that holds one file, and the field that keeps the files' names. The drop zone takes files that the user browses for, drops or pastes, shows each file's progress and holds the save until every upload ends. A stored path names a file, and submitting it doesn't let a user claim another record's file.

<details>
<summary>Boot error</summary>

For Shop with a file upload on a product's stock, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 2: the stock file upload writes a file's path, which its column, whose type is int, can't hold: use a string column, or a list column for several files
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Storage disk](#disk) | `Disk` | `string` | Stores files on the named disk. |
| [Storage directory](#directory) | `Directory` | `string` | Stores files below the directory on the disk. |
| [File URLs](#visibility) | `Visibility` | `schema.FileVisibility` | Chooses public or signed URLs for the previews. |
| [Image-only uploads](#image) | `Image` | None | Takes images, checked by their content, and shows thumbnails. |
| [Portrait uploads](#avatar) | `Avatar` | None | Takes one round portrait. |
| [Editing before upload](#image_editor) | `ImageEditor` | None | Opens crop, turn and flip controls before an image uploads. |
| [Available crop shapes](#image_editor_aspect_ratios) | `ImageEditorAspectRatios` | `...form.AspectRatio` | Offers these shapes in the image editor, which opens with the first. |
| [Circular crop](#circle_cropper) | `CircleCropper` | None | Crops through a circle in the image editor. |
| [Automatic crop](#automatically_crop_to) | `AutomaticallyCropTo` | `form.AspectRatio` | Crops images about their middle to the shape before they upload. |
| [Automatic resize](#automatically_resize_to_width) | `AutomaticallyResizeToWidth` | `int64` pixels | Scales wider images down to the width before they upload. |
| [Accepted file types](#accepted_file_types) | `AcceptedFileTypes` | `...string`, MIME types or extensions | Takes only files of these types. |
| [Minimum file size](#min_size) | `MinSize` | `int64` kilobytes | Requires each file to hold at least this many kilobytes of 1,024 bytes. |
| [Maximum file size](#max_size) | `MaxSize` | `int64` kilobytes | Caps each file at this many kilobytes of 1,024 bytes. |
| [Image dimensions](#image_dimensions) | `ImageDimensions` | `form.ImageDimensions` | Requires an image's width and height within bounds, in pixels. |
| [Image shape](#image_aspect_ratio) | `ImageAspectRatio` | `form.AspectRatio` | Requires an image of the shape, within a pixel of rounding. |
| [Minimum file count](#min_files) | `MinFiles` | `int64` | Requires at least this many files in a list. |
| [Maximum file count](#max_files) | `MaxFiles` | `int64` | Caps a list's files. |
| [Stored order](#reorderable) | `Reorderable` | None | Lets the user reorder a list, which the column holds in that order. |
| [Movement buttons](#reorderable_with_buttons) | `ReorderableWithButtons` | None | Adds up and down buttons beside each file's handle. |
| [Append order](#append_files) | `AppendFiles` | None | Adds new files at the end of a list rather than its start. |
| [Concurrent uploads](#max_parallel_uploads) | `MaxParallelUploads` | `int64` | Uploads at most this many files at once. |
| [Download links](#downloadable) | `Downloadable` | None | Offers a link that downloads each stored file. |
| [Open links](#openable) | `Openable` | None | Offers a link that opens each stored file in a new tab. |
| [File names without thumbnails](#without_previews) | `WithoutPreviews` | None | Shows the files by name, without an image's preview. |
| [Removal controls](#without_deleting) | `WithoutDeleting` | None | Takes away the buttons that remove a chosen file. |
| [Files of a deleted record](#without_deleting_files_with_record) | `WithoutDeletingFilesWithRecord` | None | Keeps the files when their record is deleted. |
| [Pasted files](#without_pasting) | `WithoutPasting` | None | Leaves a file pasted into the drop zone alone. |
| [File arrangement](#panel_layout) | `PanelLayout` | `schema.PanelLayout` | Lays the files out as rows or as square tiles. |
| [Original file names](#store_file_names_in) | `StoreFileNamesIn` | A pointer to another field | Keeps the names that the files had on the user's computer. |
| [Stored file names](#file_name_with) | `FileNameFunc` | `func(original string) string` | Stores each file under a name worked out from its own. |

[Field basics](field-basics.md) covers access and placement, and [Validation rules](validation-rules.md#files-and-specialized-fields) the files' errors.

## How uploads work

Each file uploads on its own to `POST {panel}/uploads`, under the tenant's path in a panel with tenants, as the user picks it. The multipart form holds the file alone, and the query string names the field and the form that it belongs to, as [Upload requests, tokens and values](../../shared/uploads.md) lists. The panel authorizes that target before it reads the file: the user must be allowed to create a record, or update the record they edit, and to change the field. The route takes a request as large as the largest `MaxSize` of the panel's file fields, with a mebibyte more. It runs the field's rules over the file, with the field's label in their messages, keeps the file on the panel's files disk for a day and answers a token, which the form submits in the file's place. A user uploads 60 files a minute, and the panel's `MaxPendingUploadBytes` caps the bytes that each user keeps waiting for a save.

A resource's Create and Edit forms, schema pages, record pages, and the modals of record and header actions take uploads. A bulk action's modal, a queued action's, a relation manager action's, a dashboard's filters and an extra input refuse file fields at boot. A field inside a [repeater](repeater.md)'s items or a [builder](builder.md)'s blocks uploads under the item's field path, such as `products.manual`, which every item of the list shares.

The token binds to the session, the form and the field. A save takes only the tokens that the session uploaded for that field within their day, and the paths that the record being edited holds already. Any other value, such as another record's path, fails with a `422` and "The selected manual is invalid." The save checks each upload against the field's rules again and copies it to the field's disk and directory under a name of its own. A save with file fields runs in a transaction, whatever the panel's [`DatabaseTransactions`](../../panels/configuration.md) sets. Once it commits, Halogen deletes the uploads it took and the stored files that it replaced or removed. Once it rolls back, Halogen deletes its copies, and the uploads wait for the user to save again. When the commit's answer is lost, every file stays. A listener that fails after the commit leaves the save and its files in place, and the user reads that it saved.

## Storage

Choose the disk and the directory that hold the stored paths. [Store uploads and generated files](../deployment/files.md) covers the disks in production, and Laravel Go's [file storage guide](https://laravel.com/go/docs/0.x/filesystem) configures them.

### Storage disk [#disk]

`Disk` stores the files on the named disk, the application's default disk without it. The files of the disk named `public` have public URLs, and any other disk's previews use signed URLs.

[`FileUpload.Disk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Disk)

### Storage directory [#directory]

`Directory` stores the files below the directory of the disk, such as `products`.

[`FileUpload.Directory` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Directory)

### File URLs [#visibility]

`Visibility` takes a `schema.FileVisibility` in place of the disk's own choice: `schema.FileVisibilityPublic` for public URLs, or `schema.FileVisibilityPrivate` for signed URLs that last 30 minutes. The table's [image column](../../tables/icon-column.md#image-column) and the infolist's [image entry](../infolists/image-entry.md) take the same type.

::include[../../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/3]{meta='title="admin/products.go"'}

[`FileUpload.Visibility` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Visibility)

## Images

The browser prepares an image before it uploads. A field that crops, scales or checks the size or shape of its images turns each one upright by its EXIF orientation first, so the server measures the image that the user sees. JPEG, PNG and WebP images are written again, while GIF and BMP images upload as they are.

### Image-only uploads [#image]

`Image` takes only images, which Laravel Go's image rule recognizes by their content: JPEG, PNG, GIF, BMP and WebP. It refuses SVG, and shows a thumbnail of each image. The setters below that crop, scale or measure an image turn it on.

[`FileUpload.Image` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Image)

### Portrait uploads [#avatar]

`Avatar` takes one round portrait: the browser crops a square about the image's middle and scales it to 500 pixels before it uploads.

[`FileUpload.Avatar` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Avatar)

### Editing before upload [#image_editor]

`ImageEditor` opens each image that the user picks in an editor, where they crop, turn and flip it before it uploads. Cancelling the editor skips that file. The field's shape and dimensions bound the crop.

::include[../../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/4]{meta='title="admin/categories.go"'}

[`FileUpload.ImageEditor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.ImageEditor)

### Available crop shapes [#image_editor_aspect_ratios]

`ImageEditorAspectRatios` offers its `form.AspectRatio` shapes in the image editor, which opens with the first.

[`FileUpload.ImageEditorAspectRatios` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.ImageEditorAspectRatios)

### Circular crop [#circle_cropper]

`CircleCropper` crops through a circle in the image editor, and stores a square PNG whose corners are transparent.

[`FileUpload.CircleCropper` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.CircleCropper)

### Automatic crop [#automatically_crop_to]

`AutomaticallyCropTo` crops each image about its middle to the shape before it uploads. A crop that the user makes in the image editor comes first.

[`FileUpload.AutomaticallyCropTo` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.AutomaticallyCropTo)

### Automatic resize [#automatically_resize_to_width]

`AutomaticallyResizeToWidth` scales each image wider than the width down to it before it uploads. A narrower image keeps its size.

[`FileUpload.AutomaticallyResizeToWidth` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.AutomaticallyResizeToWidth)

## Rules of each file

These rules check each file apart from how many there are. The drop zone states the types, the count, the sizes and the image bounds before the user picks a file, and the upload route and the save decide.

### Accepted file types [#accepted_file_types]

`AcceptedFileTypes` takes MIME types such as `application/pdf`, groups such as `image/*`, and extensions such as `pdf`. The browser refuses another file early, and the server checks the file's content.

[`FileUpload.AcceptedFileTypes` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.AcceptedFileTypes)

### Minimum file size [#min_size]

`MinSize` requires each file to hold at least that many kilobytes of 1,024 bytes.

[`FileUpload.MinSize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.MinSize)

### Maximum file size [#max_size]

`MaxSize` caps each file at that many kilobytes of 1,024 bytes. The upload route takes a request as large as the largest `MaxSize` of the panel's file fields and their actions' modals, with a mebibyte for the request's other fields, or Laravel Go's 16 MiB for a request with files when that's more, as it is for a field without a `MaxSize`. A larger request is a `413` before the field's rules run.

[`FileUpload.MaxSize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.MaxSize)

### Image dimensions [#image_dimensions]

`ImageDimensions` takes a `form.ImageDimensions` with a minimum and a maximum width and height in pixels, each 0 for none. The upload route and the save both check them, with messages such as "The banner field must be at least 1200 pixels wide."

[`FileUpload.ImageDimensions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.ImageDimensions)

### Image shape [#image_aspect_ratio]

`ImageAspectRatio` requires the shape, such as `form.AspectRatio{Width: 16, Height: 9}`, within a pixel of rounding. The image editor crops to it.

[`FileUpload.ImageAspectRatio` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.ImageAspectRatio)

### Minimum file count [#min_files]

`MinFiles` requires at least that many files in a list.

[`FileUpload.MinFiles` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.MinFiles)

### Maximum file count [#max_files]

`MaxFiles` caps a list's files. Once the list is full, the drop zone refuses another file by its name. On a field that holds one file, `MinFiles`, `MaxFiles`, `Reorderable` and `AppendFiles` stop the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 2: the manual file upload holds one file, which takes no MinFiles, MaxFiles, Reorderable or AppendFiles
```

[`FileUpload.MaxFiles` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.MaxFiles)

## Lists of files

A list holds its paths in the order that the field shows them, which the movement controls and the append order decide.

### Stored order [#reorderable]

`Reorderable` lets the user drag a file by its handle, or move it with the handle's keys, and the column holds the paths in that order.

[`FileUpload.Reorderable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Reorderable)

### Movement buttons [#reorderable_with_buttons]

`ReorderableWithButtons` adds up and down buttons beside each file's handle, and makes the list reorderable.

[`FileUpload.ReorderableWithButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.ReorderableWithButtons)

### Append order [#append_files]

`AppendFiles` adds new files at the end of the list rather than its start.

[`FileUpload.AppendFiles` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.AppendFiles)

### Concurrent uploads [#max_parallel_uploads]

`MaxParallelUploads` uploads at most that many of the files that the user picks at once, and the others wait until one ends.

::include[../../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/5]{meta='title="admin/products.go"'}

[`FileUpload.MaxParallelUploads` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.MaxParallelUploads)

## Showing and keeping files

The edit and View pages show the stored files. Taking a control away doesn't make a submitted path trusted: the save's checks hold whatever the field shows. A single file can still be replaced when its remove button is hidden.

### Download links [#downloadable]

`Downloadable` offers a link that downloads each stored file under its original name, which [`StoreFileNamesIn`](#store_file_names_in) keeps, or else under its stored name. The link is signed with the name and lasts 30 minutes. A private file's link shows only to a user whom the policy lets view the record.

[`FileUpload.Downloadable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Downloadable)

### Open links [#openable]

`Openable` offers a link that opens each stored file in a new tab, at the URL that previews it, which is signed for a private file.

[`FileUpload.Openable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.Openable)

### File names without thumbnails [#without_previews]

`WithoutPreviews` shows the files by name, without an image's preview.

[`FileUpload.WithoutPreviews` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.WithoutPreviews)

### Removal controls [#without_deleting]

`WithoutDeleting` takes away the buttons that remove a chosen file. It changes what the field shows, never the count rules or who may write the field.

[`FileUpload.WithoutDeleting` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.WithoutDeleting)

### Files of a deleted record [#without_deleting_files_with_record]

Deleting a product for good deletes its photos and its manual too, once the delete commits. A move to the [trash](../../resources/soft-deletes.md) keeps them until the permanent delete, and a delete that rolls back keeps them all. The rule covers single and bulk deletes, a relation manager's, and those through the HTTP API and the MCP server. It also covers the files in a [repeater](repeater.md)'s items and a [builder](builder.md)'s blocks, and the images attached in a [rich](rich-editor.md) or [Markdown](markdown-editor.md) editor.

Halogen deletes a file only when it can tell that the file belongs to the record. A file stays when:

- another row holds it in a column that a file field of the panel's resources writes, whatever its tenant and even in the trash.
- its path isn't one that this field gives a file, such as a default image, a seeded photo or a file under another directory.
- a file field over the same column sets `WithoutDeletingFilesWithRecord`.

Set it on files that something outside the panel's file fields uses, such as a table without a file field, a published page or another panel:

::include[../../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/8]{meta='title="admin/products.go"'}

The panel also keeps the files of a [record store](../../resources/record-stores.md)'s records, whose `Delete` removes what the store holds, of a field that only a [record page](../../resources/record-pages.md) has, of related rows that the database's cascade deletes and no form of the record edits, and of a row that the application deletes itself, such as an action that calls `model.Delete`.

When the disk refuses to delete a file, Halogen reports the error and dispatches [`FilesNotDeleted`](../reference/events.md#write-events), and the [activity log](../../resources/activity-log.md) names the file under the record.

[`FileUpload.WithoutDeletingFilesWithRecord` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.WithoutDeletingFilesWithRecord)

### Pasted files [#without_pasting]

`WithoutPasting` leaves a file pasted into the focused drop zone alone, rather than uploading it.

[`FileUpload.WithoutPasting` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.WithoutPasting)

### File arrangement [#panel_layout]

`PanelLayout` lays the files out as rows with `schema.PanelLayoutList`, or as square tiles with `schema.PanelLayoutGrid`.

[`FileUpload.PanelLayout` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.PanelLayout)

### Original file names [#store_file_names_in]

`StoreFileNamesIn` keeps the names that the files had on the user's computer in another field of the same form, such as a `form.NewHidden`: one file's name in a `string` or `*string` column, or a list's names by path in a `map[string]string`, a pointer to one or a `db.JSON` of one. The save writes the names from the uploads it takes, whatever the input holds for that column. A names column of another type, or one that no field of the form writes, stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the manual file upload keeps its files' names in manual_name, which no field of the form writes
```

[`FileUpload.StoreFileNamesIn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.StoreFileNamesIn)

### Stored file names [#file_name_with]

`FileNameFunc` stores each file under the name that its function gives it from the last segment of the name it had, rather than a random name. Each file goes in a random directory of its own within `Directory`, so two files of one name never meet.

::include[../../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/6]{meta='title="admin/products.go"'}

[`FileUpload.FileNameFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#FileUpload.FileNameFunc)

## Testing

Submit a value that the field refuses, then read the record again to check that nothing changed. A form post from the edit page goes back with the field's error, which [Laravel Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectBackWithErrors`. Uploading a file in a test takes the session's token from `POST /admin/uploads` first, which the save then takes in the file's place.

::include[../../../go/examples/shop/docs/forms/file-upload/tests/products_test.go#forms/file-upload/7]{meta='title="tests/products_test.go"'}

For schema and record pages, see [Test pages, dashboards and widgets](../testing/pages-and-widgets.md#uploads).

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Store uploads and generated files](../deployment/files.md)
- Testing: [Test forms](../testing/forms.md)
