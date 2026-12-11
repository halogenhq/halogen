---
title: MarkdownEditor
description: MarkdownEditor stores editable Markdown text and supplies toolbar commands for its syntax.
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

`MarkdownEditor` stores editable Markdown text and supplies toolbar commands for its syntax.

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

**Binds to:** `String`, `Option<String>` and supported text input members.

**Compiles only on:** `Text` columns. The form saves Markdown rather than rendered HTML. Render it through `rich_content::markdown` when displaying content so raw HTML is sanitized. Use text rules for length and content constraints.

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
| [Toolbar commands](#toolbar_buttons) | `toolbar_buttons` | groups of `MarkdownEditorTool` | Choose grouped editing commands and their order. |
| [Removed commands](#without_toolbar_buttons) | `without_toolbar_buttons` | — | Remove the supplied tools from the toolbar, including dropdown groups. |
| [Minimum editor height](#min_height) | `min_height` | a CSS length | Set the CSS minimum height. |
| [Maximum editor height](#max_height) | `max_height` | a CSS length | Cap the editor’s CSS height and scroll overflow inside it. |
| [Attachment disk](#file_attachments_disk) | `file_attachments_disk` | a disk's name | Store images on a configured disk. |
| [Attachment directory](#file_attachments_directory) | `file_attachments_directory` | `&str` | Store image attachments beneath the supplied directory on their disk. |
| [Attachment types](#file_attachments_accepted_file_types) | `file_attachments_accepted_file_types` | MIME types | Restrict attachments by MIME type, checked from file content. |
| [Attachment size](#file_attachments_max_size_kb) | `file_attachments_max_size_kb` | `u32` | Limit each image in 1,024-byte kilobytes. |
| [Initial value](#default) | `default` | `impl Into<String>` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Toolbar

The default toolbar includes every supported command except AttachFiles. Commands cover bold, italic, strike, links, headings, blockquotes, fenced code, lists, tables, undo and redo. They insert Markdown syntax around the selection or at the current line.

### Toolbar commands [#toolbar_buttons]

Choose grouped editing commands and their order. The rich editor also accepts `ToolbarItem` dropdown groups.

[`toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.toolbar_buttons)

### Removed commands [#without_toolbar_buttons]

Remove the supplied tools from the toolbar, including dropdown groups. A dropdown disappears when no tools remain.

```rust,standalone_crate {preview="A Notes Markdown editor on its Write tab, its default toolbar without the table and code block buttons, over the front-desk delivery note."}
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes)
    .without_toolbar_buttons(&[MarkdownEditorTool::Table, MarkdownEditorTool::CodeBlock])
# ,)) }
# fn main() {}
```

[`without_toolbar_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.without_toolbar_buttons)

## Size

Set the control’s dimensions within its parent layout.

### Minimum editor height [#min_height]

Set the CSS minimum height. Without an override, the editor starts at `10rem`.

[`min_height` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.min_height)

### Maximum editor height [#max_height]

Cap the editor’s CSS height and scroll overflow inside it.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Enable `MarkdownEditorTool::AttachFiles` to use the upload route’s token and ownership checks. Pending images use temporary previews; save replaces tokens with public URLs. Images on the attachment disk must belong to the record. Foreign paths or another session’s tokens fail with `422`; external image URLs remain Markdown. Removed owned attachments are deleted after commit. Defaults allow PNG, JPEG, GIF and WebP up to 12 MB on the public disk. Without the attachment tool, image syntax remains ordinary text.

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

### Attachment disk [#file_attachments_disk]

Store images on a configured disk. Rich content uses the private default disk; Markdown attachments default to the public disk and save public URLs.

[`file_attachments_disk` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_disk)

### Attachment directory [#file_attachments_directory]

Store image attachments beneath the supplied directory on their disk.

[`file_attachments_directory` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_directory)

### Attachment types [#file_attachments_accepted_file_types]

Restrict attachments by MIME type, checked from file content. Defaults accept PNG, JPEG, GIF and WebP.

[`file_attachments_accepted_file_types` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_accepted_file_types)

### Attachment size [#file_attachments_max_size_kb]

Limit each image in 1,024-byte kilobytes. The default is 12,288 KB; the server request limit also applies.

[`file_attachments_max_size_kb` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.file_attachments_max_size_kb)

## Defaults

Defaults initialize a Create form and supply omitted writable values. They do not replace an existing Edit value.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
MarkdownEditor::new(Order::notes).default("**Gift wrap:** no")
# ,)) }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.MarkdownEditor.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
