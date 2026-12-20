---
title: MarkdownEditor
description: Edit Markdown with a toolbar and image uploads.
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

Use `MarkdownEditor` for a text column whose contents include Markdown. Users can type the syntax or insert it with the toolbar.

## Usage

`OrderResource::form` imports the `MarkdownEditorTool` variants and puts notes below the order details. One group formats text and links. The other inserts lists. Notes span the row and accept up to 5,000 characters.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in a Notes Markdown editor on its Write tab, its toolbar over a delivery instruction."'}

**Binds to:** `String`, `Option<String>` and supported text input members.

**Compiles only on:** columns implementing `Text`. The order keeps the Markdown source. Use `rich_content::markdown` to render it with HTML sanitation.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a text field can't edit a column of type `laravel::numeric::Decimal`
   |
   |     form.components((MarkdownEditor::new(Order::total),))
   |                      ------------------- ^^^^^^^^^^^^ this column isn't text
   |                      |
   |                      required by a bound introduced by this call
   |
   = help: the trait `halogen::Text` is not implemented for `laravel::numeric::Decimal`
   = note: text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Toolbar commands](#toolbar_buttons) | `toolbar_buttons` | groups of `MarkdownEditorTool` | Set groups and command order. |
| [Removed commands](#without_toolbar_buttons) | `without_toolbar_buttons` | None | Omit selected commands. |
| [Minimum editor height](#min_height) | `min_height` | a CSS length | Choose a starting height. |
| [Maximum editor height](#max_height) | `max_height` | a CSS length | Limit vertical growth. |
| [Attachment disk](#file_attachments_disk) | `file_attachments_disk` | a disk's name | Choose the image disk. |
| [Attachment directory](#file_attachments_directory) | `file_attachments_directory` | `&str` | Set the attachment directory. |
| [Attachment types](#file_attachments_accepted_file_types) | `file_attachments_accepted_file_types` | MIME types | Restrict accepted image types. |
| [Attachment size](#file_attachments_max_size) | `file_attachments_max_size` | `u32` | Limit each attachment. |
| [Images of a deleted record](#without_deleting_files_with_record) | `without_deleting_files_with_record` | None | Keep the images when their record is deleted. |
| [Initial value](#default) | `default` | `impl Into<String>` | Start with fixed Markdown. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Generate starting text per user. |

See [Field basics](field-basics.md) for layout and [Validation rules](validation-rules.md#text-rules) for text limits.

## Toolbar

Commands insert syntax at the current line or around a selection. The default toolbar includes emphasis, links, headings, quotes, fenced code, lists, tables, undo and redo. File attachment needs an explicit button.

### Toolbar commands [#toolbar_buttons]

`MarkdownEditor::toolbar_buttons` takes groups in display order. The opening form groups `Bold`, `Italic` and `Link` separately from `BulletList` and `OrderedList`.

[`toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.toolbar_buttons)

### Removed commands [#without_toolbar_buttons]

To keep the rest of the default toolbar, remove only the tools you don't want. This order field omits tables and code blocks.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/3]{meta='preview="A Notes Markdown editor on its Write tab, its default toolbar without the table and code block buttons, over the front-desk delivery note."'}

[`without_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.without_toolbar_buttons)

## Size

Use CSS lengths to fit the notes field into the order form.

### Minimum editor height [#min_height]

`min_height` sets the space reserved for short notes. The default is `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.min_height)

### Maximum editor height [#max_height]

At `max_height`, longer notes scroll inside the field. This variant grows between `8rem` and `24rem`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/4]{meta='title="src/admin/resources/products.rs"'}

[`max_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.max_height)

## Images

Add `MarkdownEditorTool::AttachFiles` to enable [uploads](file-upload.md). This order field keeps **Bold** and **Link** alongside an attachment group. It accepts JPEG and PNG images up to 8,192 KB.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/5]{meta='preview="A Notes Markdown editor whose toolbar holds Bold, Link and an attach image button, over the front-desk delivery note."'}

Pending images use temporary previews. Saving exchanges tokens for public URLs. An image on the attachment disk must belong to the record or carry a valid upload token. Foreign paths and tokens from other sessions return `422`. Halogen removes discarded attachments after commit.

External image URLs stay in the Markdown. Without the tool, image syntax remains ordinary source text.

### Attachment disk [#file_attachments_disk]

`file_attachments_disk` defaults to `public`. Choose a disk that can serve the URLs saved in the Markdown.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_disk)

### Attachment directory [#file_attachments_directory]

`file_attachments_directory` puts files under a directory on that disk. The order example uses `orders/notes`.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_directory)

### Attachment types [#file_attachments_accepted_file_types]

`file_attachments_accepted_file_types` restricts MIME types by content. The default accepts PNG, JPEG, GIF and WebP.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_accepted_file_types)

### Attachment size [#file_attachments_max_size]

Set `file_attachments_max_size` in units of 1,024 bytes. Each image has its own limit, which defaults to 12,288 units (12 MiB). The upload must also fit the server’s request limit.

[`file_attachments_max_size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_max_size)

### Images of a deleted record [#without_deleting_files_with_record]

The attached images go with their record once its delete for good commits, unless another record holds them, as [a file field's files](file-upload.md#without_deleting_files_with_record) do. `without_deleting_files_with_record` keeps them on their disk, such as when the application publishes the content elsewhere.

[`without_deleting_files_with_record` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.without_deleting_files_with_record)

## Defaults

Defaults fill an empty Create form and supply missing writable input on Create. Edit loads saved notes.

### Initial value [#default]

Seed the order notes with a bold gift-wrap prompt and an initial answer of **no**.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/6]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default)

### Initial value from the user [#default_with]

Import `User` from `crate::models`. The callback uses the team member's name to start a sentence recording who took the order.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/markdown_editor.rs#forms/markdown-editor/7]{meta='title="src/admin/resources/products.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default_with)

## Testing

Register the 5,000-character rule on the order form. The [test](../testing/forms.md) submits 5,001 characters as staff and expects `422` with a `notes` error.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/markdown_editor.rs#forms/markdown-editor/8]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
