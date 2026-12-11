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
---

`MarkdownEditor` provides a Markdown textarea, an insertion toolbar and separate **Write** and **Preview** tabs.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form ending in a Notes Markdown editor on its Write tab, its toolbar over a delivery instruction."}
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

Stored text includes the Markdown source and any raw HTML. The **Preview** tab renders it with marked and sanitizes the result with DOMPurify. Sanitize the stored content wherever your application renders it; requests can submit text without using the editor.

**Binds to:** `String` and `Option<String>`.

**Compiles only on:** supported text columns.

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

| Method | Takes | Does |
|---|---|---|
| [`toolbar_buttons`](#toolbar_buttons) | groups of `MarkdownEditorTool` | Sets the toolbar's buttons |
| [`disable_toolbar_buttons`](#disable_toolbar_buttons) | `&[MarkdownEditorTool]` | Takes buttons off the toolbar |
| [`min_height`](#min_height), [`max_height`](#max_height) | a CSS length | Sizes the editor |
| [`file_attachments_disk`](#file_attachments_disk) | a disk's name | Where attached images go, `public` unless set |
| [`file_attachments_directory`](#file_attachments_directory) | `&str` | The directory on that disk |
| [`file_attachments_accepted_file_types`](#file_attachments_accepted_file_types) | MIME types | The images the editor takes |
| [`file_attachments_max_size_kb`](#file_attachments_max_size_kb) | `u32` | The largest image it takes |
| [`default`](#default), [`default_using`](#default_using) | text, or `Fn(&User) -> S` | The text a create form starts with |

Use the shared [field options](field-basics.md) and [text rules](validation.md) for labels, access and length constraints.

## Toolbar

`MarkdownEditor::toolbar_buttons` arranges tools in groups. Without an explicit toolbar, every supported tool except `AttachFiles` is included:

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

### `toolbar_buttons`

Supply groups of `MarkdownEditorTool` values as the opening sample does. Each tool inserts Markdown at the selection or performs the listed editing operation.

[`toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.toolbar_buttons)

### `disable_toolbar_buttons`

`MarkdownEditor::disable_toolbar_buttons` removes tools from either the default toolbar or the groups you supply:

```rust,standalone_crate {preview="A Notes Markdown editor on its Write tab, its default toolbar without the table and code block buttons, over the front-desk delivery note."}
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

`MarkdownEditor::min_height` accepts a CSS length for the editor's minimum height. The default is `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.min_height)

### `max_height`

`MarkdownEditor::max_height` limits the editor's height. Text scrolls inside the editor after it reaches that limit:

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

Add `MarkdownEditorTool::AttachFiles` to enable image uploads through the [`FileUpload`](file-upload.md) routes and token checks:

```rust,standalone_crate {preview="A Notes Markdown editor whose toolbar holds Bold, Link and an attach image button, over the front-desk delivery note."}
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

While an image uploads, the editor inserts `![name](token)` and shows a temporary preview. Saving stores the file and substitutes its public URL. An image URL on the attachment disk must already belong to the record. Foreign paths and tokens for another session or field fail with `422`; other image URLs are preserved. Attachments removed from the text are deleted after commit.

The defaults accept PNG, JPEG, GIF and WebP images up to 12 MB at the root of the `public` disk. Without `AttachFiles`, image syntax remains ordinary Markdown and the editor offers no upload control.

### `file_attachments_disk`

`MarkdownEditor::file_attachments_disk` chooses a configured disk with public URLs. The saved Markdown contains those URLs.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_disk)

### `file_attachments_directory`

`MarkdownEditor::file_attachments_directory` selects a directory within the attachment disk.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_directory)

### `file_attachments_accepted_file_types`

`MarkdownEditor::file_attachments_accepted_file_types` restricts images by MIME type. The server determines type from file content.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_accepted_file_types)

### `file_attachments_max_size_kb`

`MarkdownEditor::file_attachments_max_size_kb` sets the image limit in units of 1,024 bytes. The request limit also applies: 16 MB unless `LimitUploads` raises it.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_max_size_kb)

## Defaults

### `default`

`MarkdownEditor::default` supplies initial Create text and fills an omitted field on a create request:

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

### `default_using`

`MarkdownEditor::default_using` derives Create text from the panel user when the page opens. A result incompatible with the column causes a server error:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes)
    .default_using(|user: &User| format!("Taken by {}.", user.name))
# ,)) }
# fn main() {}
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default_using)

## Testing

Submit text with [`FormData`](../testing/forms.md) and verify that the server enforces the configured length:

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
