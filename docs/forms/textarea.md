---
title: Textarea
description: A field for several lines of plain text, with a set height or one that grows with the text.
type: reference
related:
  - forms/text-input
  - forms/field-basics
  - forms/validation
  - forms/markdown-editor
  - forms/rich-editor
prerequisites:
  - forms
filament: Textarea
preview: An order's form with its number and a Notes textarea holding a delivery instruction, with its character count under it.
---

`Textarea` is a field that edits several lines of plain text.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Slot, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            Textarea::new(Order::notes)
                .rows(3)
                .autosize()
                .max_length(1_000)
                .helper_text("Gift wrapping or delivery instructions for the packer.")
                .below_content(Slot::character_count()),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The text keeps its line breaks. An empty box on an `Option` column, or one that holds only whitespace, stores `None`.

**Binds to:** `String`, `Option<String>` or `PasswordHash`. Use [`TextInput::password`](text-input.md#password) for masked password entry.

**Compiles only on text.** A number, a date or a list fails to compile. For formatted text, use [`MarkdownEditor`](markdown-editor.md) or [`RichEditor`](rich-editor.md).

<details>
<summary>A textarea on a number column</summary>

The compiler reports "a text field can't edit a column of type `i32`", with the note "use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`".

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Product;

fn main() {
    let _ = Textarea::new(Product::stock);
}
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`rows`](#rows) | `u32` | How many lines show |
| [`autosize`](#autosize) | | Grows the box with its text |
| [`cols`](#cols) | `u32` | How many characters wide the box is |
| [`disable_grammarly`](#disable_grammarly) | | Keeps the Grammarly extension away from the text |
| [`trim`](#trim), [`without_trim`](#without_trim) | | Turns trimming on or off for this field |
| [`strip_characters`](#strip_characters) | characters | Removes characters before the rules run |
| [`derive_from`](#derive_from), [`derive_from_template`](#derive_from_template) | columns and a `Derive` or a template | Fills the box from other fields as the user types |
| [`default`](#default), [`default_with`](#default_with) | text, or `Fn(&User) -> impl Into<String>` | The text a create page starts with |

`Textarea` also takes every [field option](field-basics.md#options) and the [text rules](validation.md#text-rules), such as `max_length`, `min_length` and `not_regex`.

## Size

### `rows`

How many lines of text the box shows, four unless set. With [`autosize`](#autosize), it's the height the box starts at.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(5)
# ; }
```

[`rows` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.rows)

### `autosize`

Grows the box with its text, so it never scrolls inside the page.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(2).autosize()
# ; }
```

[`autosize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.autosize)

### `cols`

Makes the box that many characters wide, rather than as wide as its grid column.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).cols(60)
# ; }
```

[`cols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.cols)

## Typing

### `disable_grammarly`

Asks the Grammarly browser extension to leave the box alone, for text it would mark up, such as code, a log or a template.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct EmailTemplate {
    body: String,
}
# fn main() { let _ =
Textarea::new(EmailTemplate::body).rows(12).disable_grammarly()
# ; }
```

[`disable_grammarly` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.disable_grammarly)

## Cleaning the value

### `trim`

A textarea trims the whitespace at both ends of its text on the server before the form validates it, as a [`TextInput`](text-input.md#trim) does. The line breaks inside the text stay. `trim()` turns trimming back on for one field when the panel's [form defaults](field-basics.md#the-panels-form-defaults) turn it off.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).trim()
# ; }
```

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.trim)

### `without_trim`

Keeps the whitespace at both ends, as text indented on purpose needs.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct GiftInput {
    card_message: String,
}
# fn main() { let _ =
Textarea::new(GiftInput::card_message).without_trim()
# ; }
```

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.without_trim)

### `strip_characters`

Removes each listed character wherever it appears, before the trim and the rules. Each call adds to the earlier ones.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).strip_characters(["\u{200b}"])
# ; }
```

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.strip_characters)

## Filling from other fields

### `derive_from`

Fills the box from another text field as the user types, until the user edits the box by hand. It takes a `Derive`, as [`TextInput::derive_from`](text-input.md#derive_from) does.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Derive, Textarea};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ListingInput {
    summary: String,
    search_snippet: String,
}
# fn main() { let _ =
Textarea::new(ListingInput::search_snippet)
    .derive_from(ListingInput::summary, Derive::Trim)
# ; }
```

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from)

### `derive_from_template`

Fills the box from a template of several fields, where each `{}` takes the next column's value (see [Fill a field from others](transforming-values.md#fill-a-field-from-others)).

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from_template)

## Defaults

### `default`

The text every create page starts with.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).default("Leave at the front desk.")
# ; }
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default)

### `default_with`

The text a create page starts with for the user who opens it. The closure returns anything that turns into a `String`.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::{Order, User};
# fn main() { let _ =
Textarea::new(Order::notes)
    .default_with(|user: &User| format!("Taken by {} by phone.", user.name))
# ; }
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default_with)

## Testing

A save writes the text as the user typed it, line breaks included, without the whitespace around it:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn notes_keep_their_line_breaks(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .update::<OrderResource>(
            &order.number,
            FormData::new()
                .set(Order::number, order.number.clone())
                .set(Order::customer_id, order.customer_id)
                .set(Order::total, order.total)
                .set(Order::shipping_country, order.shipping_country.clone())
                .set(Order::placed_at, order.placed_at)
                .set(Order::notes, Some("  Gift wrap.\nRing twice.  ".to_owned())),
        )
        .acting_as(&staff)
        .await
        .assert_redirect_contains("/edit");
    let order = Order::find(order.id).await?.expect("the order");
    assert_eq!(order.notes.as_deref(), Some("Gift wrap.\nRing twice."));
    Ok(())
}
```

[Test forms](../testing/forms.md) has more on a form's values and errors.

## See also

- Reference: [`TextInput`](text-input.md), for one line
- Reference: [`MarkdownEditor`](markdown-editor.md), for formatted text
- How-to: [Validate input](validation.md#text-rules)
- [`Textarea` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html)
