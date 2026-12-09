---
title: MarkdownEditor
description: A textarea under a Markdown toolbar, with a preview tab, that stores the Markdown as written and can attach images.
type: reference
related:
  - forms/rich-editor
  - forms/textarea
  - forms/file-upload
  - forms/field-basics
prerequisites:
  - forms
filament: MarkdownEditor
preview: An order's form ending in a Notes Markdown editor on its Write tab, its toolbar over a delivery instruction.
---

`MarkdownEditor` edits Markdown with syntax-inserting toolbar buttons and separate Write and Preview tabs.

![An order's notes in the Markdown editor: the Write and Preview tabs, then a toolbar above two lines of Markdown](/previews/forms/markdown-editor.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{
    DateTimePicker, Form, MarkdownEditor, MarkdownEditorTool, Select, TextInput,
};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        use MarkdownEditorTool::*;

        form.components((
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            // What the customer asked for, and what went out instead.
            MarkdownEditor::new(Order::notes)
                .toolbar_buttons(&[&[Bold, Italic, Link], &[BulletList, OrderedList]])
                .max_length(5_000)
                .column_span_full(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The column preserves Markdown, including raw HTML. Preview renders with marked and sanitizes with DOMPurify. Your application must sanitize content wherever it renders the stored Markdown, because a request can bypass the editor.

**Binds to:** `String` and `Option<String>`.

**Compiles only on:** supported text columns.

<details>
<summary>A Markdown editor bound to a decimal column</summary>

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

| Method | Takes | Does |
|---|---|---|
| [`toolbar_buttons`](#toolbar_buttons) | groups of `MarkdownEditorTool` | Sets the toolbar's buttons |
| [`disable_toolbar_buttons`](#disable_toolbar_buttons) | `&[MarkdownEditorTool]` | Takes buttons off the toolbar |
| [`min_height`](#min_height), [`max_height`](#max_height) | a CSS length | Sizes the editor |
| [`file_attachments_disk`](#file_attachments_disk) | a disk's name | Where attached images go, `public` unless set |
| [`file_attachments_directory`](#file_attachments_directory) | `&str` | The directory on that disk |
| [`file_attachments_accepted_file_types`](#file_attachments_accepted_file_types) | MIME types | The images the editor takes |
| [`file_attachments_max_size_kb`](#file_attachments_max_size_kb) | `u32` | The largest image it takes |
| [`default`](#default), [`default_with`](#default_with) | text, or `Fn(&User) -> S` | The text a create form starts with |

`MarkdownEditor` also takes every [field option](field-basics.md) and [text rule](validation.md).

## Toolbar

### `toolbar_buttons`

Supplies groups of tools. The default includes every supported tool except attachments:

| `MarkdownEditorTool` | Inserts |
|---|---|
| `Bold`, `Italic`, `Strike` | `**`, `*` or `~~` around the selection |
| `Link` | A link around the selection |
| `Heading` | `## ` at the start of the line |
| `Blockquote` | `> ` at the start of the line |
| `CodeBlock` | A code fence around the selection |
| `BulletList`, `OrderedList` | `- ` or `1. ` at the start of the line |
| `Table` | A table |
| `AttachFiles` | Images, which upload before the save (see [Images](#images)) |
| `Undo`, `Redo` | Takes back a change, or makes it again |

[`MarkdownEditor::toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.toolbar_buttons)

### `disable_toolbar_buttons`

Removes tools from the default toolbar or a toolbar you supply.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes)
    .disable_toolbar_buttons(&[MarkdownEditorTool::Table, MarkdownEditorTool::CodeBlock])
# ,)) }
# fn main() {}
```

[`disable_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.disable_toolbar_buttons)

## Size

### `min_height`

Sets the minimum height as a CSS length. The default is `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.min_height)

### `max_height`

Caps editor height and scrolls content beyond it.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes).min_height("8rem").max_height("24rem")
# ,)) }
# fn main() {}
```

[`max_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.max_height)

## Images

Include `AttachFiles` to enable image uploads through the [`FileUpload`](file-upload.md) routes and tokens:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes)
    .toolbar_buttons(&[
        &[MarkdownEditorTool::Bold, MarkdownEditorTool::Link],
        &[MarkdownEditorTool::AttachFiles],
    ])
    .file_attachments_directory("orders/notes")
    .file_attachments_accepted_file_types(["image/jpeg", "image/png"])
    .file_attachments_max_size_kb(8_192)
# ,)) }
# fn main() {}
```

An attachment enters Markdown as `![name](token)` with a temporary preview. Saving stores the upload and replaces the token with its public URL. URLs on the attachment disk must already belong to the record; foreign paths or tokens from another session or field fail with `422`. Other image URLs remain unchanged. Removed attachments are deleted after commit.

Defaults allow PNG, JPEG, GIF and WebP up to 12 MB at the root of the `public` disk. Without the tool, the editor uploads nothing and treats image syntax as ordinary Markdown.

### `file_attachments_disk`

Chooses a configured disk that serves public URLs. Markdown stores those URLs directly.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_disk)

### `file_attachments_directory`

Sets the directory within that disk.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_directory)

### `file_attachments_accepted_file_types`

Restricts images by MIME type, validated from file content on the server.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_accepted_file_types)

### `file_attachments_max_size_kb`

Sets the image limit in 1,024-byte kilobytes. The server's request limit also applies: 16 MB unless raised with `LimitUploads`.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_max_size_kb)

## Defaults

### `default`

Sets create text and supplies it when a create request omits the field.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes).default("**Gift wrap:** no")
# ,)) }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default)

### `default_with`

Computes create text from the panel user when the page opens. An incompatible result causes a server error.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes)
    .default_with(|user: &User| format!("Taken by {}.", user.name))
# ,)) }
# fn main() {}
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default_with)

## Testing

Submit Markdown text with [`FormData`](../testing/forms.md) and assert field-rule failures:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn notes_stay_short(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            FormData::new().set(Order::notes, Some("x".repeat(5_001))),
        )
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["notes"]);
    Ok(())
}
```

## See also

- Reference: [`RichEditor`](rich-editor.md), for formatted text kept as HTML
- Reference: [`Textarea`](textarea.md), for plain text
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
- [`MarkdownEditor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html)
