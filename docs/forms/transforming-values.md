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

Change a value between the form and the database, each change at the stage where validation sees the right value.

Before you start: [Field basics](field-basics.md) describes the methods every field shares.

## Fill a field from others

Use `derive_from` on a `TextInput` or a `Textarea` to fill its text from another field:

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

Typing "Aria Headphones" fills the slug with `aria-headphones` in the browser, with no request. The derived value goes through the server's validation like any typed value, uniqueness included. Once the user edits the slug by hand, it stops following the name. A slug that differs from its derivation when the page opens starts in that hand-edited state.

| `Derive` | Fills in |
|---|---|
| `Derive::Slug` | A URL slug of the other field: "Aria Headphones!" is `aria-headphones` |
| `Derive::Copy` | The other field as it stands |
| `Derive::Lowercase`, `Derive::Uppercase` | The other field in one case |
| `Derive::Trim` | The other field without the whitespace at either end |

`Derive::Slug` writes a slug as Laravel for Rust's `Str::slug` does. Letters and digits of any script stay, in lowercase, with one `-` for each run of spaces, dashes and underscores between them, and `@` becomes `at`. Every other character is dropped, so "Café Crème" is `café-crème` and "Ngôn ngữ" is `ngôn-ngữ`. The slug isn't transliterated to ASCII. A format rule beside it has to accept those letters, as the [slug rule in Validate input](validation.md#add-rules-to-a-field) does.

`derive_from_template` combines several columns. Each `{}` takes the next source's value, and an empty field gives empty text; `{{` and `}}` write a brace. A template whose placeholders don't match the number of sources stops the boot.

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

Offer a [`ClientAction::set`](field-basics.md#hint_client_action) so the user can fill the value again after editing it.

## Clean text before it's checked

`TextInput`, `Textarea` and `TagsInput` trim the whitespace around their text on the server by default. `strip_characters` removes the listed characters before validation. This phone input stores `5550100199` when the user pastes `(555) 010-0199`:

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

[`TextInput`](text-input.md#cleaning-the-value) describes how to turn trimming off and how characters are removed.

## Change the value before it's checked

`dehydrate_state_using` changes the submitted JSON before the rules run:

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
    .dehydrate_state_using(|email| match email {
        Value::String(email) => Value::String(email.to_lowercase()),
        other => other,
    })
# ; }
```

The closure takes and returns a `halogen::json::Value`, because the input hasn't been validated yet. Lowercasing the address before `unique` runs makes the rule compare lowercase addresses.

## Change the value before it's written

`mutate_dehydrated_state_using` changes a value after validation, as its column's type:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name)
    .required()
    .max_length(255)
    .mutate_dehydrated_state_using(|name: String| {
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    })
# ; }
```

The closure's argument has the column's type, an `Option` for a nullable column. Another type panics while the form is built, which stops the boot. On an [extra input](extra-inputs.md), the result goes to the resource's hooks instead of a column.

## Change the value a page shows

`after_state_hydrated` changes the typed value that Edit and View show, and also runs on Create's [defaults](field-basics.md#defaults). `format_state_using` then changes the JSON for Edit and View, and doesn't run on Create's defaults.

This SKU field shows the stored text in uppercase:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).after_state_hydrated(|sku: String| sku.to_uppercase())
# ; }
```

Pair `format_state_using` with `dehydrate_state_using` when the form shows a value in another unit or shape than the column stores:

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
    .format_state_using(|grams| Value::from(grams.as_f64().map(|grams| grams / 1000.0)))
    .dehydrate_state_using(|kg| Value::from(kg.as_f64().map(|kg| kg * 1000.0)))
# ; }
```

A typed hydration hook answers with a server error when a stored value doesn't decode as the column's type.

## The order of the steps

A submit removes characters and trims, then runs each `dehydrate_state_using`, then validates, then runs each typed `mutate_dehydrated_state_using`. The result reaches the model's setter, or the resource's hooks for an extra input.

A page that shows a record runs each typed `after_state_hydrated`, then each JSON `format_state_using`. Calling a hook several times adds its changes in the order of the calls.

## Change several values at once

Use the resource's hooks when a change needs several fields or the record. `mutate_before_create` and `mutate_before_save` change the writes, and `mutate_before_fill` prepares the values a page shows. Their `FormData` reads and writes typed columns; [Run code before and after a write](../resources/lifecycle-hooks.md) covers them.

For a value set from the creating user alone, use [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses).

## Troubleshooting

### The panel doesn't boot after adding a hook

Give the closure's argument the column's type. An `i32` column needs an `i32`, and a nullable column its whole `Option` type.

### The derived field stops following

An edit by hand stops the derivation, as does a stored value that differs from the derivation when the page opens. Add a `ClientAction::set` so the user can fill it again.

### A derived slug fails its format rule

`Derive::Slug` keeps letters of every script, such as `é` or `ữ`, so a rule that allows only `a-z` refuses the slug of "Café". Widen the rule to the letters the slug writes, as [Validate input](validation.md#add-rules-to-a-field) shows.

## See also

- Reference: [`TextInput`](text-input.md#filling-from-other-fields)
- How-to: [Validate input](validation.md)
- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- Concept: [The life of a write](../core-concepts/writes.md)
