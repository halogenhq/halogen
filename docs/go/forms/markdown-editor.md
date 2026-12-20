---
title: MarkdownEditor
description: Write notes in Markdown and attach images.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: MarkdownEditor
---

Use `MarkdownEditor` for notes that users edit as plain text with Markdown syntax. Toolbar commands insert the markup at the cursor.

## Usage

`form.NewMarkdownEditor` takes a pointer to a text field of the model that the resource's form function receives. Shop keeps the team's notes on each order as Markdown:

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/orders.go#forms/markdown-editor/1]{meta='title="admin/orders.go"'}

**Binds to:** a `string` field, or a `*string` field for a nullable column.

**Compiles only on:** a text field, since `form.NewMarkdownEditor` takes a pointer to a `string` or a `*string`. The column holds the Markdown as the user wrote it, never rendered HTML, and raw HTML in it stays text until a page renders it. Show it on a View page with `entries.NewTextEntry(&o.Notes).Markdown()`, or in a list with `table.NewTextColumn(&o.Notes).Markdown()`: both render the Markdown on the server and sanitize the HTML before the page receives it.

<details>
<summary>Compiler rejection</summary>

`go build` refuses Shop's orders with an editor over an order's total:

```text
admin/orders.go:35:27: numeric.Decimal does not satisfy form.Textual (numeric.Decimal missing in ~string | *string)
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Toolbar commands](#toolbar_buttons) | `ToolbarButtons` | Groups of `schema.MarkdownEditorTool` | Choose grouped editing commands and their order. |
| [Removed commands](#without_toolbar_buttons) | `WithoutToolbarButtons` | `schema.MarkdownEditorTool` values | Remove tools from the toolbar, and a group that holds no other. |
| [Minimum editor height](#min_height) | `MinHeight` | A CSS length | Set the editor's least height. |
| [Maximum editor height](#max_height) | `MaxHeight` | A CSS length | Cap the editor's height and scroll its text inside it. |
| [Attachment disk](#file_attachments_disk) | `FileAttachmentsDisk` | A disk's name | Store images on a configured disk. |
| [Attachment directory](#file_attachments_directory) | `FileAttachmentsDirectory` | `string` | Store images under the directory on their disk. |
| [Attachment types](#file_attachments_accepted_file_types) | `FileAttachmentsAcceptedFileTypes` | MIME types | Restrict images by MIME type, checked from the file's content. |
| [Attachment size](#file_attachments_max_size) | `FileAttachmentsMaxSize` | `int` | Limit each image in kilobytes of 1,024 bytes. |
| [Images of a deleted record](#without_deleting_files_with_record) | `WithoutDeletingFilesWithRecord` | None | Keep the images when their record is deleted. |
| [Initial value](#default) | `Default` | `string` | Seed the editor on Create. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (string, error)` | Compute the Create value for the request. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `VisibleFor`. `MaxLength` and `MinLength` limit the text's length in the browser and on the server, with the messages that [Validation rules](validation-rules.md#text-rules) gives. `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Toolbar

The default toolbar holds every command but the image attachments: bold, italic, strike and links; headings; blockquotes, fenced code and lists; tables; then undo and redo. A command inserts Markdown syntax around the selection or at the start of the current line.

### Toolbar commands [#toolbar_buttons]

`ToolbarButtons` takes the toolbar's groups, each a `[]schema.MarkdownEditorTool`, in the order the toolbar shows them. The Usage sample keeps the notes to emphasis, links and lists.

[`MarkdownEditor.ToolbarButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.ToolbarButtons)

### Removed commands [#without_toolbar_buttons]

`WithoutToolbarButtons` takes tools off the toolbar that the editor has so far, and drops a group that holds nothing else. Called after `ToolbarButtons`, it trims those groups:

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/notes.go#forms/markdown-editor/3]{meta='title="admin/orders.go"'}

[`MarkdownEditor.WithoutToolbarButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.WithoutToolbarButtons)

## Size

These options set the editor's height within its place in the form's grid, each a CSS length such as `"8rem"`. An empty value, or one that could end the CSS declaration, such as `"8rem; color: red"`, stops the boot.

### Minimum editor height [#min_height]

`MinHeight` sets the editor's least height. Without it, the editor starts `10rem` tall.

[`MarkdownEditor.MinHeight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.MinHeight)

### Maximum editor height [#max_height]

`MaxHeight` caps the editor's height, past which its text scrolls inside it:

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/notes.go#forms/markdown-editor/4]{meta='title="admin/orders.go"'}

[`MarkdownEditor.MaxHeight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.MaxHeight)

## Images

Add `schema.MarkdownEditorToolAttachFiles` to the toolbar to let the user attach images. Each image goes through the panel's upload route as a [FileUpload](file-upload.md)'s files do, with its token and the same checks, and the editor inserts it as `![name](token)` with a temporary preview. The save stores the file and writes its URL in the token's place.

An image whose URL is on the attachments' disk must be one that the record already holds: another record's path, or a token from another session, fails the save with `422`. An image at any other URL stays Markdown as written. Once the save commits, the stored images that the saved text leaves out are deleted. Without the attachment tool, image syntax is ordinary text.

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/notes.go#forms/markdown-editor/5]{meta='title="admin/orders.go"'}

### Attachment disk [#file_attachments_disk]

`FileAttachmentsDisk` stores the images on the disk it names, `public` unless set. Markdown keeps each image's URL, so the disk serves public URLs.

[`MarkdownEditor.FileAttachmentsDisk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.FileAttachmentsDisk)

### Attachment directory [#file_attachments_directory]

`FileAttachmentsDirectory` stores the images under the directory on their disk, such as `orders/notes`. Without it, they go at the disk's root.

[`MarkdownEditor.FileAttachmentsDirectory` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.FileAttachmentsDirectory)

### Attachment types [#file_attachments_accepted_file_types]

`FileAttachmentsAcceptedFileTypes` takes only images of the MIME types it lists, which the upload checks from the file's content rather than its name. The default is PNG, JPEG, GIF and WebP.

[`MarkdownEditor.FileAttachmentsAcceptedFileTypes` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.FileAttachmentsAcceptedFileTypes)

### Attachment size [#file_attachments_max_size]

`FileAttachmentsMaxSize` limits each image in units of 1,024 bytes, 12,288 by default, which is 12 MiB. The upload must also fit the server's request limit.

[`MarkdownEditor.FileAttachmentsMaxSize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.FileAttachmentsMaxSize)

### Images of a deleted record [#without_deleting_files_with_record]

The attached images go with their record once its delete for good commits, unless another record holds them, as [a file field's files](file-upload.md#without_deleting_files_with_record) do. `WithoutDeletingFilesWithRecord` keeps them on their disk, such as when the application publishes the content elsewhere.

[`MarkdownEditor.WithoutDeletingFilesWithRecord` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.WithoutDeletingFilesWithRecord)

## Defaults

A default starts the Create form and fills a writable field that a create request leaves out. It never replaces a value that the Edit page shows.

### Initial value [#default]

`Default` sets the Markdown that the Create page starts with, which a create also writes when the request leaves the field out. The Edit page shows the stored value.

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/notes.go#forms/markdown-editor/6]{meta='title="admin/orders.go"'}

[`MarkdownEditor.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.Default)

### Initial value from the user [#default_with]

`DefaultFunc` computes the Create value for each request from its context, where `auth.User[models.User](ctx)` reads the signed-in user. An error that it returns fails the request. Its result type must be one that the field's column takes, and a field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/markdown-editor/admin/notes.go#forms/markdown-editor/7]{meta='title="admin/orders.go"'}

[`MarkdownEditor.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#MarkdownEditor.DefaultFunc)

## Testing

Submit an accepted value and a rejected value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. `PatchJSON` answers invalid input with `422` and the errors by field, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertInvalid`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/markdown-editor/tests/orders_test.go#forms/markdown-editor/8]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Reference: [Uploads](../../shared/uploads.md)
- Testing: [Test forms](../testing/forms.md)
