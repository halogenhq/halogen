# Textarea

Let your team write several lines of text and choose how much room the field takes.

## Introduction

A textarea lets your team write several lines of plain text, such as the delivery instructions of an order:

```rs title="src/admin/resources/orders.rs" preview="A Notes textarea with separate lines for leaving the parcel at the front desk and asking for the concierge."
use halogen::form::{Form, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Textarea::new(Order::notes)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

The line breaks are saved with the text. If your team needs headings, links or lists, use a [rich editor](rich-editor.md).

Like every field, a textarea has methods for its [label, help and required mark](fields.md).

## Changing the height

By default, a textarea is four lines tall. You may choose another height using the `rows` method:

```rs title="src/admin/resources/orders.rs" preview="A five-line Notes textarea with instructions for the concierge."
Textarea::new(Order::notes).rows(5),
```

### Growing with the text

If the length of the text varies, use `autosize`. The textarea starts at the height you give to `rows` and grows as someone types:

```rs title="src/admin/resources/orders.rs" preview="A Notes textarea that starts at two lines and grows to show four delivery instructions."
Textarea::new(Order::notes).rows(2).autosize(),
```

## Changing the width

By default, a textarea fills its column. You may set its width as a number of characters using `cols`:

```rs title="src/admin/resources/orders.rs" preview="A Notes textarea about 40 characters wide, with space beside it."
Textarea::new(Order::notes).cols(40),
```

This doesn't limit the length of the text. For that, [set a maximum length](validation.md#limiting-the-length). You may also [show a character count](fields.md#counting-characters) below the textarea.

## Turning off Grammarly

You may ask the Grammarly browser extension to leave the text alone using `without_grammarly`:

```rs title="src/admin/resources/templates.rs"
use halogen::form::{Form, Textarea};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct EmailTemplate {
    body: String,
}

pub fn form(form: Form<EmailTemplate>) -> Form<EmailTemplate> {
    form.components([Textarea::new(EmailTemplate::body)
        .rows(12)
        .without_grammarly()])
}
```

## Cleaning the text

By default, Halogen trims the spaces and line breaks from both ends of the text. You may keep them using `without_trim`:

```rs title="src/admin/resources/gifts.rs"
use halogen::form::{Form, Textarea};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct GiftInput {
    card_message: String,
}

pub fn form(form: Form<GiftInput>) -> Form<GiftInput> {
    form.components([Textarea::new(GiftInput::card_message).without_trim()])
}
```

If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `trim`:

```rs title="src/admin/resources/orders.rs"
Textarea::new(Order::notes).trim(),
```

To remove a character wherever it appears, use `strip_characters`. This example removes the invisible zero-width spaces that pasted text may hold:

```rs title="src/admin/resources/orders.rs"
Textarea::new(Order::notes).strip_characters(["\u{200b}"]),
```

## Filling the textarea from another field

You may fill in a textarea as your team writes in another field, using `derive_from`. Here a search snippet copies the product's summary, without the spaces around it:

```rs title="src/admin/resources/listings.rs" preview="A Summary indented by four spaces and a Search snippet with the same text and no indent."
use halogen::form::{Derive, Form, Textarea};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ListingInput {
    summary: String,
    search_snippet: String,
}

pub fn form(form: Form<ListingInput>) -> Form<ListingInput> {
    form.components((
        Textarea::new(ListingInput::summary),
        Textarea::new(ListingInput::search_snippet)
            .derive_from(ListingInput::summary, Derive::Trim),
    ))
}
```

The snippet stops following the summary as soon as someone edits it. To combine several fields, use `derive_from_template` as you would on a [text input](text-input.md#filling-one-field-from-another).

## Setting a default

You may start the create page with some text using `default`:

```rs title="src/admin/resources/orders.rs" preview="A Notes textarea filled with Leave at the front desk."
use halogen::form::{Form, Textarea};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Textarea::new(Order::notes).default("Leave at the front desk.")])
}
```

If the text depends on who opens the form, pass a function to `default_with`. Here the notes name the person who takes the order:

```rs title="src/admin/resources/orders.rs"
Textarea::new(Order::notes).default_with(async |user: &User| {
    Ok(format!("Taken by {} by phone.", user.name))
}),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Choosing a column type

A textarea needs a column that holds text. For a number, use a [text input](text-input.md).

If you pass a column of another type, such as the shop's stock, the code doesn't compile:

```rust,compile_fail title="src/admin/resources/products.rs"
use crate::models::Product;
use halogen::form::Textarea;

fn main() {
    let _ = Textarea::new(Product::stock);
}
```

The compiler reports:

```text
error[E0277]: a text field can't edit a column of type `i32`
```

## Available methods

A textarea also has the [methods fields share](fields.md) and the [validation rules for text](validation.md).

| Option | Method | Does |
|---|---|---|
| Field | `Textarea::new` | Edit several lines of text. |
| Height | `rows`, `autosize` | Set the initial height or grow with the text. |
| Width | `cols` | Choose a width in characters. |
| Writing assistance | `without_grammarly` | Ask Grammarly to skip the field. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | Keep whitespace or remove unwanted characters. |
| Derived text | `derive_from`, `derive_from_template` | Fill from one or more fields. |
| Initial text | `default`, `default_with` | Prefill the create page. |
