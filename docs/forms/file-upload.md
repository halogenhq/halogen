---
title: FileUpload
description: Store one file or an ordered list of files, constrain uploads and control retention.
type: reference
related:
  - forms/rich-editor
  - forms/validation
  - forms/field-basics
filament: FileUpload
api:
  rust: halogen::form::FileUpload
  go: halogenhq.dev/halogen/form.FileUpload
---

`FileUpload` stores a path in a text column or several paths in a list column.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/products.go#forms/file-upload/1]{meta='title="admin/products.go"'}

## Options

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Storage | `disk`, `directory` | `Disk`, `Directory` | Choose the destination. The default is the root of the default disk. |
| Access | `visibility` | `Visibility` | Use public URLs or private signed URLs valid for 30 minutes. |
| Images | `image`, `avatar` | `Image`, `Avatar` | Require an image or crop and resize a square avatar for circular display. |
| Editor | `image_editor`, `image_editor_aspect_ratios`, `circle_cropper` | `ImageEditor`, `ImageEditorAspectRatios`, `CircleCropper` | Enable cropping, offer ratios or use a round cropper. |
| Processing | `automatically_crop_to`, `automatically_resize_to_width` | `AutomaticallyCropTo`, `AutomaticallyResizeToWidth` | Crop or resize in the browser before upload. |
| Types | `accepted_file_types` | `AcceptedFileTypes` | Allow MIME types, wildcards such as `image/*` or extensions. |
| Size | `min_size`, `max_size` | `MinSize`, `MaxSize` | Limit each file in units of 1,024 bytes. |
| Shape | `image_dimensions`, `image_aspect_ratio` | `ImageDimensions`, `ImageAspectRatio` | Check pixel bounds and the required ratio. |
| Count | `min_files`, `max_files` | `MinFiles`, `MaxFiles` | Limit the number of files. |
| Order | `reorderable`, `reorderable_with_buttons`, `append_files` | `Reorderable`, `ReorderableWithButtons`, `AppendFiles` | Enable dragging, add move buttons or put incoming files last. |
| Concurrency | `max_parallel_uploads` | `MaxParallelUploads` | Limit simultaneous uploads. |
| Links | `downloadable`, `openable` | `Downloadable`, `Openable` | Offer download or open controls. |
| Panel | `panel_layout`, `without_previews` | `PanelLayout`, `WithoutPreviews` | Choose a layout or hide previews. |
| Interaction | `without_deleting`, `without_pasting` | `WithoutDeleting`, `WithoutPasting` | Remove the delete control or disable pasting. |
| Retention | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Keep files after permanent record deletion. |
| Names | `store_file_names_in`, `file_name_with` | `StoreFileNamesIn`, `FileNameFunc` | Save original names separately or choose the stored filename. |

## Validate the upload

A browser crop helps users frame an image. Check the resulting file on the server with the image and dimension rules. The request must also fit the server's upload limit. To cap the bytes one user can leave pending across forms, set the panel's :rust[`max_pending_upload_bytes`]:go[`MaxPendingUploadBytes`]. An upload over that limit fails with `422`. See [upload requests and tokens](../shared/uploads.md).

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/4]{meta='title="admin/categories.go"'}

<details>
<summary>Private access and parallel uploads</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/5]{meta='title="admin/products.go"'}

</details>

## Keep or remove stored files

A save accepts upload tokens from this session and field, plus paths already on the record. Submitting another record's path fails validation. The save copies uploads to their destination and cleans up removed files after commit.

For original filenames, add another field to the form. Store one name as text or map paths to names in a JSON object for multiple files.

Use the retention option for published files that must survive permanent deletion. Removing the delete button controls what the user can do in the form.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/8]{meta='title="admin/products.go"'}

:::warning
A filename based on user input can collide with an existing file. Keep generated names and store display names separately unless your naming function ensures uniqueness.
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/file_upload.rs#forms/file-upload/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/file-upload/admin/uploads.go#forms/file-upload/6]{meta='title="admin/products.go"'}
