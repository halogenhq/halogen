---
title: Markdown Editor
description: Let your team write Markdown with a toolbar and a preview.
type: reference
related:
  - forms/rich-editor
  - forms/textarea
  - forms/code-editor
  - infolists/text-entry
filament: MarkdownEditor
api:
  rust: halogen::form::MarkdownEditor
  go: halogenhq.dev/halogen/form.MarkdownEditor
---

## Introduction

A Markdown editor lets your team write Markdown, with buttons for the common formatting. You may add it for a :rust[text column]:go[string field]:php[text column]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-1]{meta='title="src/admin/resources/orders.rs" preview="A Notes editor holding Markdown with bold words and a list, with Write and Preview tabs above its toolbar."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/resource.go#forms/rich-editor/markdown-editor-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/MarkdownEditor/OrderResource.php#forms/rich-editor/markdown-editor-1]{meta='title="app/Admin/OrderResource.php"'}

Your team writes in the **Write** tab and sees the result in the **Preview** tab. They may press Ctrl+B for bold, Ctrl+I for italic and Ctrl+K for a link, or use the Command key on a Mac. A shortcut only works if its button is in the toolbar.

If your team would rather see the formatting as they type, use a [rich editor](rich-editor.md). Like every field, a Markdown editor has methods for its [label, help and required mark](fields.md).

## Showing the Markdown

In the panel, a [text entry](../infolists/text-entry.md) or a [text column](../tables/text-column.md) shows the formatted text when you call its :rust[`markdown`]:go[`Markdown`]:php[`markdown`] method. The column holds the text as your team wrote it, and Markdown may contain HTML. This method removes unsafe HTML before it shows the text.

:::warning
On your own site, remove unsafe HTML after you turn the Markdown into HTML.
:::

## Customizing the toolbar

You may choose the buttons using the :rust[`toolbar_buttons`]:go[`ToolbarButtons`]:php[`toolbarButtons`] method. Each list is a group, and a line separates it from the next:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-toolbar]{meta='title="src/admin/resources/orders.rs" preview="An editor with five buttons, for bold, italic, links and two kinds of list."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-toolbar]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-toolbar]{meta='title="app/Admin/OrderResource.php"'}

The buttons are :rust[the variants of `MarkdownEditorTool`, such as `MarkdownEditorTool::Bold`]:go[the `schema.MarkdownEditorTool` constants, such as `schema.MarkdownEditorToolBold`]:php[the cases of `MarkdownEditorTool`, such as `MarkdownEditorTool::Bold`]. Their names are `Bold`, `Italic`, `Strike`, `Link`, `Heading`, `Blockquote`, `CodeBlock`, `BulletList`, `OrderedList`, `Table`, `AttachFiles`, `Undo` and `Redo`. By default, the toolbar has all of them except `AttachFiles`.

To keep the default toolbar without a few buttons, use :rust[`without_toolbar_buttons`]:go[`WithoutToolbarButtons`]:php[`withoutToolbarButtons`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-3]{meta='title="src/admin/resources/orders.rs" preview="The default toolbar without the table and code block buttons."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-3]{meta='title="app/Admin/OrderResource.php"'}

## Setting the height

By default, the editor starts 10rem tall. You may change this height using :rust[`min_height`]:go[`MinHeight`]:php[`minHeight`]. To set the height where the text starts to scroll, use :rust[`max_height`]:go[`MaxHeight`]:php[`maxHeight`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-4]{meta='title="src/admin/resources/orders.rs" preview="A shorter Notes editor."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-4]{meta='title="app/Admin/OrderResource.php"'}

Both methods take a CSS length, such as `16rem` or `400px`.

## Limiting the length

You may limit how much your team writes using the :rust[`max_length`]:go[`MaxLength`]:php[`maxLength`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-length]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-length]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-length]{meta='title="app/Admin/OrderResource.php"'}

The limit counts the characters of the Markdown, including its symbols. You may also use the other [validation rules](validation.md) for text.

## Setting a default value

You may start the create page with some text using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-6]{meta='title="src/admin/resources/orders.rs" preview="A Notes editor on a Create form, starting with a line about gift wrap."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-6]{meta='title="app/Admin/OrderResource.php"'}

If the text depends on the user, return it from a function with :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-7]{meta='title="app/Admin/OrderResource.php"'}

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Adding images

By default, your team can't upload images. You may allow it by adding the `AttachFiles` button to the toolbar:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-5]{meta='title="src/admin/resources/orders.rs" preview="An editor with a button to attach images."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-5]{meta='title="app/Admin/OrderResource.php"'}

The editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. When someone saves the form, Halogen stores the images on the disk named `public` and writes their URLs into the Markdown.

Your team may also type the URL of an image on another site. The server refuses a URL on your own disk, unless the image already belongs to this text.

You may choose another disk using :rust[`file_attachments_disk`]:go[`FileAttachmentsDisk`]:php[`fileAttachmentsDisk`] and a folder using :rust[`file_attachments_directory`]:go[`FileAttachmentsDirectory`]:php[`fileAttachmentsDirectory`]. To limit the images themselves, use :rust[`file_attachments_accepted_file_types`]:go[`FileAttachmentsAcceptedFileTypes`]:php[`fileAttachmentsAcceptedFileTypes`] for their types and :rust[`file_attachments_max_size`]:go[`FileAttachmentsMaxSize`]:php[`fileAttachmentsMaxSize`] for their size:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-images]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-images]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/markdown-editor.php#forms/rich-editor/markdown-editor-images]{meta='title="app/Admin/OrderResource.php"'}

The size is a number of kilobytes, each of 1,024 bytes. The image also has to fit your server's own limit on uploads.

:::note
Markdown holds the image's URL, so the disk must serve public URLs. :php[The panel doesn't start unless `config/filesystems.php` sets the disk's `visibility` to `public`.] If your images are private, use a [rich editor](rich-editor.md#choosing-where-images-go).
:::

When someone removes an image from the text and saves, Halogen deletes its file. It also deletes the files when the record is permanently deleted. To keep them, call :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`]:php[`withoutDeletingFilesWithRecord`], as this example does.

## Available methods

A Markdown editor also has the [methods fields share](fields.md) and the [validation rules](validation.md) for text.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Editor | `MarkdownEditor::new` | `NewMarkdownEditor` | `MarkdownEditor::make` | Edit Markdown with a preview. |
| Toolbar | `toolbar_buttons` | `ToolbarButtons` | `toolbarButtons` | Choose the buttons. |
| Fewer buttons | `without_toolbar_buttons` | `WithoutToolbarButtons` | `withoutToolbarButtons` | Remove buttons from the toolbar. |
| Height | `min_height`, `max_height` | `MinHeight`, `MaxHeight` | `minHeight`, `maxHeight` | Set the height and where the text scrolls. |
| Length | `max_length` | `MaxLength` | `maxLength` | Limit the number of characters. |
| Default | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Start a new record with some text. |
| Image storage | `file_attachments_disk`, `file_attachments_directory` | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | `fileAttachmentsDisk`, `fileAttachmentsDirectory` | Choose the disk and folder. |
| Image types | `file_attachments_accepted_file_types` | `FileAttachmentsAcceptedFileTypes` | `fileAttachmentsAcceptedFileTypes` | Limit the types of image. |
| Image size | `file_attachments_max_size` | `FileAttachmentsMaxSize` | `fileAttachmentsMaxSize` | Limit the size in kilobytes. |
| Deleted records | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | `withoutDeletingFilesWithRecord` | Keep images after their record. |
