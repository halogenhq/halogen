---
title: Transform values on the way in and out
description: Derive fields from other values and transform input before validation, before writing or when loading a record.
type: how-to
related:
  - forms/text-input
  - forms/validation
  - resources/lifecycle-hooks
  - forms/field-basics
  - core-concepts/writes
prerequisites:
  - forms
filament: State casting and mutation
---

Transform individual values between the form and storage, while keeping validation at the appropriate stage.

Before you start: [Field basics](field-basics.md) describes shared field methods.

## Fill a field from others

Use `derive_from` on `TextInput` or `Textarea` to fill text from a source field:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Typing "Aria Headphones" produces `aria-headphones` locally. The derived value still passes normal server validation, including uniqueness. Manual edits stop the derivation. A value that differs from its derivation when the page opens also starts in that manual state.

| `Derive` | Fills in |
|---|---|
| `Derive::Slug` | A URL slug of the other field: "Aria Headphones!" is `aria-headphones` |
| `Derive::Copy` | The other field as it stands |
| `Derive::Lowercase`, `Derive::Uppercase` | The other field in one case |
| `Derive::Trim` | The other field without the whitespace at either end |

`derive_from_template` combines several columns. Each `{}` consumes one source value, using empty text for an empty field; `{{` and `}}` insert braces. A placeholder count that differs from the source count stops boot.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ListingInput {
    brand: String,
    name: String,
    title: String,
}
# fn main() { let _ =
TextInput::new(ListingInput::title)
    .derive_from_template((ListingInput::brand, ListingInput::name), "{} {}")
# ; }
```

Offer [`ClientAction::set`](field-basics.md#hint_client_action) to let users regenerate the value on request.

## Clean text before it's checked

`TextInput`, `Textarea` and `TagsInput` trim surrounding whitespace on the server by default. `strip_characters` removes listed characters before validation. This phone input stores `5550100199` when users paste `(555) 010-0199`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone)
    .tel()
    .strip_characters(["(", ")", "-", " "])
    .max_length(32)
# ; }
```

[`TextInput`](text-input.md#cleaning-the-value) describes trimming overrides and character removal.

## Change the value before it's checked

`dehydrate_state` transforms submitted JSON before rules run:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use halogen::json::Value;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::email)
    .email()
    .required()
    .unique()
    .dehydrate_state(|email| match email {
        Value::String(email) => Value::String(email.to_lowercase()),
        other => other,
    })
# ; }
```

The closure receives and returns `halogen::json::Value` because input has not passed validation. Lowercasing before `unique` lets the rule compare the normalized email address.

## Change the value before it's written

`mutate_dehydrated_state` transforms a value after validation, using its column type:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name)
    .required()
    .max_length(255)
    .mutate_dehydrated_state(|name: String| {
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    })
# ; }
```

The argument must match the column, including `Option` for nullable values. A type mismatch panics during form construction and stops boot. On an [extra input](extra-inputs.md), the result goes to resource hooks instead of a column.

## Change the value a page shows

`after_state_hydrated` transforms typed values for Edit and View and also runs on create [defaults](field-basics.md#defaults). `format_state` then transforms JSON for Edit and View; it does not run on create defaults.

This SKU field displays stored text in uppercase:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).after_state_hydrated(|sku: String| sku.to_uppercase())
# ; }
```

Pair `format_state` with `dehydrate_state` when display and storage use different representations:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use halogen::json::Value;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ParcelInput {
    weight: f64,
}
# fn main() { let _ =
TextInput::new(ParcelInput::weight)
    .suffix("kg")
    .format_state(|grams| Value::from(grams.as_f64().map(|grams| grams / 1000.0)))
    .dehydrate_state(|kg| Value::from(kg.as_f64().map(|kg| kg * 1000.0)))
# ; }
```

A typed hydration hook returns a server error if a stored value cannot decode as the column type.

## The order of the steps

Submission runs character removal and trimming, then each `dehydrate_state`, then validation, then each typed `mutate_dehydrated_state`. The result reaches the model setter or the resource hooks for extra inputs.

Display runs each typed `after_state_hydrated`, followed by each JSON `format_state`. Repeated hook calls add transformations in declaration order.

## Change several values at once

Use resource hooks when a transformation needs several fields or the record: `mutate_before_create` and `mutate_before_save` transform writes, while `mutate_before_fill` prepares display values. Their `FormData` reads and writes typed columns; [Run code before and after a write](../resources/lifecycle-hooks.md) covers them.

For an assignment based only on the creating user, use [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses).

## Troubleshooting

### The panel doesn't boot after adding a hook

Match the closure argument to the column's type. An `i32` column needs `i32`, and a nullable column needs its full `Option` type.

### The derived field stops following

Manual edits stop automatic derivation, including an existing value that differs from the derivation on page load. Provide a client set action if users need to regenerate it.

## See also

- Reference: [`TextInput`](text-input.md#filling-from-other-fields)
- How-to: [Validate input](validation.md)
- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- Concept: [The life of a write](../core-concepts/writes.md)
