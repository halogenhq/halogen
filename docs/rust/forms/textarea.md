---
title: Textarea
description: Textarea edits several lines of plain text.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Textarea
---

`Textarea` edits several lines of plain text.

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

**Binds to:** `String`, `Option<String>` and `PasswordHash`.

**Compiles only on:** `Text` columns. Internal line breaks survive; trimming affects surrounding whitespace. Use a password input to mask a secret.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Visible lines](#rows) | `rows` | `u32` | Set the visible line count, which defaults to four. |
| [Growing height](#autosize) | `autosize` | — | Grow the textarea as its text expands so the content does not need an internal scrollbar. |
| [Width in characters](#cols) | `cols` | `u32` | Request a width measured in characters, bounded by the space in the parent container. |
| [Extension markup](#without_grammarly) | `without_grammarly` | — | Ask the Grammarly browser extension to leave the text control alone. |
| [Whitespace removal](#trim) | `trim` |  | Remove surrounding whitespace before validation. |
| [Preserved whitespace](#without_trim) | `without_trim` | — | Keep leading and trailing whitespace for this field, overriding the panel’s trimming default. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Remove every occurrence of the supplied characters before trimming and validation. |
| [Derived text](#derive_from) | `derive_from` | columns and a `Derive` or a template | Fill text from another typed column with `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`. |
| [Text from a template](#derive_from_template) | `derive_from_template` | columns and a `Derive` or a template | Combine typed source columns in a template. |
| [Initial value](#default) | `default` | `impl Into<String>` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Size

Set the control’s dimensions within its parent layout.

### Visible lines [#rows]

Set the visible line count, which defaults to four. With `autosize`, this sets the initial height.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Notes textarea five lines tall, holding the note to leave the parcel at the front desk."}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(5)
# ; }
```

[`rows` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.rows)

### Growing height [#autosize]

Grow the textarea as its text expands so the content does not need an internal scrollbar.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(2).autosize()
# ; }
```

[`autosize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.autosize)

### Width in characters [#cols]

Request a width measured in characters, bounded by the space in the parent container.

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

Input affordances help entry; server validation decides whether the value is accepted.

### Extension markup [#without_grammarly]

Ask the Grammarly browser extension to leave the text control alone.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct EmailTemplate {
    body: String,
}
# fn main() { let _ =
Textarea::new(EmailTemplate::body).rows(12).without_grammarly()
# ; }
```

[`without_grammarly` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.without_grammarly)

## Cleaning the value

Cleaning runs before validation. The [value lifecycle](form-state.md) distinguishes cleaning, decoding and persistence.

### Whitespace removal [#trim]

Remove surrounding whitespace before validation. Whitespace-only nullable text becomes `None`; passwords preserve their spaces.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).trim()
# ; }
```

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.trim)

### Preserved whitespace [#without_trim]

Keep leading and trailing whitespace for this field, overriding the panel’s trimming default.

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

### Character removal [#strip_characters]

Remove every occurrence of the supplied characters before trimming and validation. Repeated calls add characters to remove.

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

Derivation follows source values until the user edits the destination. The [transformation guide](transforming-values.md) covers save-time behaviour.

### Derived text [#derive_from]

Fill text from another typed column with `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`. A manual destination edit stops browser derivation.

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

### Text from a template [#derive_from_template]

Combine typed source columns in a template. Each `{}` consumes one source; `{{` and `}}` escape braces. Mismatched placeholders stop boot.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from_template)

## Defaults

Defaults initialize a Create form and supply omitted writable values. They do not replace an existing Edit value.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).default("Leave at the front desk.")
# ; }
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
