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
---

`Textarea` edits plain text across several lines.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form with its number and a Notes textarea holding a delivery instruction, with its character count under it."}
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

Internal line breaks are preserved. With default trimming, an empty or whitespace-only value on a nullable column stores `None`.

**Binds to:** `String`, `Option<String>` and `PasswordHash`. Use [`TextInput::password`](text-input.md#password) for masked entry, or [`MarkdownEditor`](markdown-editor.md) and [`RichEditor`](rich-editor.md) for formatted content.

**Compiles only on:** text columns.

<details>
<summary>A textarea bound to an integer column</summary>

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
| [`default`](#default), [`default_using`](#default_using) | text, or `Fn(&User) -> impl Into<String>` | The text a create page starts with |

`Textarea` also takes every [field option](field-basics.md#options) and [text rule](validation.md#text-rules).

## Size

### `rows`

Sets the visible line count, which defaults to four. With [`autosize`](#autosize), it sets the starting height.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Notes textarea five lines tall, holding the note to leave the parcel at the front desk."}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(5)
# ; }
```

[`rows` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.rows)

### `autosize`

Expands the control as text grows, avoiding an internal scrollbar.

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

Sets width in characters, capped by the available container width. Without it, the textarea fills its grid column.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Notes textarea sixty characters wide, narrower than the form, holding the front-desk delivery note."}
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

Adds attributes asking the Grammarly browser extension to leave the input alone, such as for code or templates.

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

Removes leading and trailing whitespace on the server before validation, preserving line breaks within the text. It follows [`TextInput`](text-input.md#trim) behavior. Calling it enables trimming when the panel's [form defaults](field-basics.md#the-panels-form-defaults) disable it.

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

Preserves surrounding whitespace, including deliberate indentation at the beginning.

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

Removes listed characters before trimming and validation. Repeated calls add to the removal set.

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

Fills from another text field until the user edits the textarea manually. It accepts the same `Derive` transforms as [`TextInput::derive_from`](text-input.md#derive_from).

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

Combines several fields through a template: each `{}` consumes the next source column. [Fill a field from others](transforming-values.md#fill-a-field-from-others) covers derivation behavior.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from_template)

## Defaults

### `default`

Sets the create text and supplies it when a create request omits the field.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).default("Leave at the front desk.")
# ; }
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default)

### `default_using`

Computes the create text from the panel user. The closure returns a value convertible to `String`.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::{Order, User};
# fn main() { let _ =
Textarea::new(Order::notes)
    .default_using(|user: &User| format!("Taken by {} by phone.", user.name))
# ; }
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default_using)

## Testing

Save text with surrounding spaces and internal line breaks, then assert that only the surrounding spaces were removed. [Test forms](../testing/forms.md) explains form assertions.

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

## See also

- Reference: [`TextInput`](text-input.md), for one line
- Reference: [`MarkdownEditor`](markdown-editor.md), for formatted text
- How-to: [Validate input](validation.md#text-rules)
- [`Textarea` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html)
