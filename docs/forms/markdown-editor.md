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

`MarkdownEditor` is a field that edits Markdown in a textarea under a toolbar that inserts its syntax. Its **Write** and **Preview** tabs switch between the text and the result.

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

The editor stores the Markdown exactly as the user wrote it, raw HTML included. The **Preview** tab renders it with marked and sanitizes the HTML with DOMPurify. Sanitize it yourself wherever your application renders it, since the column may hold HTML that a request sent around the editor.

**Binds to:** `String` or `Option<String>`.

**Compiles only on those columns.**

<details>
<summary><code>MarkdownEditor</code> on a <code>Decimal</code> column</summary>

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

`MarkdownEditor` also takes every [field option](field-basics.md) and the [text rules](validation.md), such as `required`, `min_length` and `max_length`.

## Toolbar

### `toolbar_buttons`

Lays the toolbar out in groups. An editor that sets none shows every tool but `AttachFiles`: Bold, Italic, Strike and Link; Heading; Blockquote, CodeBlock, BulletList and OrderedList; Table; and Undo and Redo.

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

Takes tools off the default toolbar, or off the one `toolbar_buttons` set:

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

## Size

### `min_height`

The editor's least height, a CSS length. It's `10rem` unless set.

### `max_height`

The editor's greatest height, past which its text scrolls.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes).min_height("8rem").max_height("24rem")
# ,)) }
# fn main() {}
```

## Images

With `AttachFiles` in its toolbar, the editor lets the user attach images, which upload as a [`FileUpload`](file-upload.md)'s files do, through the same routes and tokens:

- Each image goes into the text as `![name](token)`, and the preview shows it from the uploaded file.
- The save stores the file and writes its URL where the token was. Markdown keeps its images' URLs, so the attachments' disk serves public ones: the `public` disk, at its root, unless the options below say otherwise.
- An image whose URL points at that disk must be one the record already holds, so another record's image, or a token the session didn't upload for the field, is a `422`. An image from anywhere else stays as the user wrote it.
- Images taken out of the text leave the disk once the save commits.

The editor takes PNG, JPEG, GIF and WebP images of up to 12 MB. An editor without the tool uploads nothing, and an image in its text is text like any other.

The team attaches a photo of a damaged parcel to an order's notes:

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

### `file_attachments_disk`

Stores the images on the disk of that name, as `config/filesystems` configures it. The disk must serve public URLs, since the text keeps them.

### `file_attachments_directory`

Stores the images in that directory of the disk.

### `file_attachments_accepted_file_types`

Takes only images of these MIME types, which the server checks against each file's content.

### `file_attachments_max_size_kb`

Takes images of at most that many kilobytes of 1,024 bytes. An upload request also stays under the server's upload limit, 16 MB unless `LimitUploads` raises it.

## Defaults

### `default`

The text a create form starts with, which a create also writes when the input leaves the field out.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes).default("**Gift wrap:** no")
# ,)) }
# fn main() {}
```

### `default_with`

The text a create form starts with for the user who opens it, from a closure that takes the panel's user. A value the column doesn't take is a server error when the page opens.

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

## Testing

The field takes text, so a test sends the Markdown as the user typed it with [`FormData`](../testing/forms.md), and the rules of the field answer as they do in the browser:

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
