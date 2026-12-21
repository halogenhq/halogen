---
title: RichEditor, MarkdownEditor and CodeEditor
description: Edit HTML, a Tiptap document, Markdown, source code or JSON.
type: reference
related:
  - forms/file-upload
  - forms/drafts-and-autosave
  - forms/translatable-fields
---

Choose an editor that matches the format your application reads.

## RichEditor [#rich-editor]

`RichEditor` writes HTML to text or a Tiptap document to a JSON column.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in a rich text description, with bold text and a bulleted list under the editor’s toolbar."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/products.go#forms/rich-editor/1]{meta='title="admin/products.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Toolbar | `toolbar_buttons`, `without_toolbar_buttons` | `ToolbarButtons`, `ToolbarItems`, `WithoutToolbarButtons` | Replace groups, mix tools with dropdowns or remove buttons. |
| Dropdown | `ToolbarButtonGroup::new`, `icon`, `textual_buttons` | `NewToolbarButtonGroup`, `Icon`, `TextualButtons` | Group related tools behind a label or icon and show text on buttons. |
| Selection | `floating_toolbars` | `FloatingToolbar` | Offer contextual tools for selected content. |
| Scrolling | `without_sticky_toolbar` | `WithoutStickyToolbar` | Let the toolbar scroll with the document. |
| Palette | `text_colors`, `TextColor::new`, `dark` | `TextColors`, `richcontent.NewTextColor`, `Dark` | Set named colors and their dark variants. |
| Links | `link_protocols` | `LinkProtocols` | Allow additional URL schemes. |
| Height | `min_height`, `max_height` | `MinHeight`, `MaxHeight` | Set CSS lengths for the minimum and scrolling threshold. |
| Storage | `file_attachments_disk`, `file_attachments_directory` | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | Choose the disk and directory for images. |
| Visibility | `file_attachments_visibility` | `FileAttachmentsVisibility` | Choose public or signed image URLs. |
| Limits | `file_attachments_accepted_file_types`, `file_attachments_max_size` | `FileAttachmentsAcceptedFileTypes`, `FileAttachmentsMaxSize` | Restrict image MIME types and size in KiB. |
| Retention | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Keep attachments after permanent record deletion. |
| Images | `resizable_images` | `ResizableImages` | Let users resize images in the document. |
| Blocks | `custom_block` | `CustomBlock` | Register a block with its own configuration form. |
| Mentions | `mentions` | `Mentions` | Search records and insert references. |
| Personalization | `merge_tags` | `MergeTags` | Offer named tokens for substitution at render time. |
| Extensions | `extension` | `Extension` | Declare additional editor features and the markup they may store. |
| Collaboration | `collaborative` | `Collaborative` | Share an editing draft between participants. |

<details>
<summary>Toolbars, dropdowns, colors and height</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/4]{meta='preview="A Description rich editor over the Aria headphones’ text, its toolbar holding Bold, Italic and a heading dropdown."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/5]{meta='preview="A Description rich editor with the default toolbar, without subscript and superscript, over the Aria headphones’ text and bullet list."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/8]{meta='preview="A Description rich editor 16rem tall, with empty room under the Aria headphones’ text and bullet list."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/8]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Image storage and resizing</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/9]{meta='title="admin/products.go"'}

</details>

### Render stored content

The server filters markup on save. Register the elements and attributes an extension needs. For custom blocks, keep the stored configuration separate from the HTML you generate for a reader.

:::rust
Implement `CustomBlock` with `render` for the published content and `preview` for a different view inside the editor.
:::

:::go
Build a block with `form.NewCustomBlock`. Supply `RenderFunc` for published content and `PreviewFunc` for a different view inside the editor.
:::

Add the custom blocks and merge tags tools to the toolbar when you offer them. For shared drafts, configure :rust[`collaboration_drafts`]:go[`CollaborationDrafts`] on the panel.

<details>
<summary>Declare a product card and insert it into the document</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/10]{meta='title="src/admin/blocks/product_card.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/product_card.go#forms/rich-editor/10]{meta='title="admin/product_card.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/11]{meta='preview="A Description rich editor whose toolbar holds Bold, Italic, Link and an insert block menu, over the Aria headphones’ text."'}

::include[../../go/examples/shop/docs/forms/rich-editor/blocks/description.go#forms/rich-editor/11]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Mentions, merge tags, extensions and collaboration</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/12]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/13]{meta='preview="An empty order email form with a Subject input and a Message rich editor whose toolbar ends in a merge tags menu."'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/order_email.go#forms/rich-editor/13]{meta='title="admin/order_email.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/callouts.go#forms/rich-editor/14]{meta='title="admin/callouts.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/15]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/admin/description.go#forms/rich-editor/15]{meta='title="admin/products.go"'}

</details>

For a customer email, resolve merge tags for the recipient when rendering with :rust[`rich_content::render`]:go[`richcontent.NewRenderer`]. Supply the replacements through :rust[`merge_tags_with`]:go[`MergeTagsFunc`].

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor.rs#forms/rich-editor/16]{meta='title="src/store/emails.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/emails/order_email.go#forms/rich-editor/16]{meta='title="emails/order_email.go"'}

## MarkdownEditor [#markdown-editor]

`MarkdownEditor` stores Markdown source in text.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in a Notes Markdown editor on its Write tab, its toolbar over a delivery instruction."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/orders.go#forms/rich-editor/markdown-editor-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Toolbar | `toolbar_buttons`, `without_toolbar_buttons` | `ToolbarButtons`, `WithoutToolbarButtons` | Choose groups or remove tools. Include the image tool to attach files. |
| Height | `min_height`, `max_height` | `MinHeight`, `MaxHeight` | Set the minimum and maximum heights. |
| Storage | `file_attachments_disk`, `file_attachments_directory` | `FileAttachmentsDisk`, `FileAttachmentsDirectory` | Choose where uploaded images live. |
| Limits | `file_attachments_accepted_file_types`, `file_attachments_max_size` | `FileAttachmentsAcceptedFileTypes`, `FileAttachmentsMaxSize` | Restrict image types and size in KiB. |
| Retention | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Preserve images on permanent record deletion. |

To display the formatted source, use :rust[`markdown`]:go[`Markdown`] on a text column or text entry.

<details>
<summary>Toolbar, size, images and initial text</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-3]{meta='preview="A Notes Markdown editor on its Write tab, its default toolbar without the table and code block buttons, over the front-desk delivery note."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-5]{meta='preview="A Notes Markdown editor whose toolbar holds Bold, Link and an attach image button, over the front-desk delivery note."'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-6]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/markdown_editor.rs#forms/rich-editor/markdown-editor-7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/markdown-editor/admin/notes.go#forms/rich-editor/markdown-editor-7]{meta='title="admin/orders.go"'}

</details>

## CodeEditor [#code-editor]

Bind text for source code or a JSON column for structured data. On a JSON column, the editor formats stored data for editing and parses the submitted text.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/code_editor.rs#forms/rich-editor/code-editor-1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its structured data as highlighted JSON-LD in a code editor with numbered lines."'}

::include[../../go/examples/shop/docs/forms/rich-editor/code-editor/admin/products.go#forms/rich-editor/code-editor-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Highlighting | `language` | `Language` | Choose syntax highlighting. Selecting JSON also requires valid JSON text. |

<details>
<summary>Initial source</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/code_editor.rs#forms/rich-editor/code-editor-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/rich-editor/code-editor/admin/products.go#forms/rich-editor/code-editor-3]{meta='title="admin/products.go"'}

</details>
