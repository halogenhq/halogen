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

Store a value in the shape your application needs, whatever the user typed, and show it back in the shape they expect.

Before you start: these options chain on any field, as [Field basics](field-basics.md) shows.

## Fill a field from others

`derive_from` fills a `TextInput` or a `Textarea` from another text field as the user types, until the user edits it by hand. A product's slug follows its name:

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

Typing "Aria Headphones" fills the slug with `aria-headphones`. The browser derives the value with no request, and the server validates it as any other value, so `unique` still checks it. A field whose value differs from what it would derive when the page opens, such as a slug the user edited earlier, starts out as edited and stays as it is.

| `Derive` | Fills in |
|---|---|
| `Derive::Slug` | A URL slug of the other field: "Aria Headphones!" is `aria-headphones` |
| `Derive::Copy` | The other field as it stands |
| `Derive::Lowercase`, `Derive::Uppercase` | The other field in one case |
| `Derive::Trim` | The other field without the whitespace at either end |

`derive_from_template` fills the field from several fields: each `{}` takes the next column's value, or nothing while that field is empty, and `{{` and `}}` write braces. A template whose `{}` don't match its columns one for one stops the panel's boot.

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

To fill the field again after a rename, put a [`ClientAction::set`](field-basics.md#hint_client_action) beside it.

## Clean text before it's checked

`TextInput`, `Textarea` and `TagsInput` trim the whitespace at both ends of their text on the server, and `strip_characters` removes the characters it lists wherever they appear. Both run first, so the rules see the cleaned text. A phone number pasted as "(555) 010-0199" is stored as `5550100199`:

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

[`TextInput`](text-input.md#cleaning-the-value) covers `trim`, `without_trim` and `strip_characters`.

## Change the value before it's checked

`dehydrate_state` rewrites the JSON value the form sent, before the field's rules run, so the rules check the result. Shop stores customers' addresses in lowercase, so that `unique` compares `ADA@example.com` and `ada@example.com` as one address:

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

The closure takes and returns a `halogen::json::Value`, since the value isn't checked yet and may not be of the column's type.

## Change the value before it's written

`mutate_dehydrated_state` changes the value once the rules have passed, typed as the column's value. A customer's name is written with single spaces between its words:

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

The closure's argument names the type, and it must be the column's: a hook over another type, such as `|name: i32|` on a `String` column, panics as the panel builds the form, so the panel fails to boot. On an [extra input](extra-inputs.md), the hook changes the value the resource's hooks receive.

## Change the value a page shows

Two hooks change a value on its way to the edit and View pages:

- `after_state_hydrated(|sku: String| ..)` changes the stored value, typed as the column's value. It also runs on a create page's [default](field-basics.md#defaults).
- `format_state(|value| ..)` rewrites the JSON value the edit and View pages show, after any `after_state_hydrated`. It doesn't run on create defaults.

Shop's older products have SKUs in lowercase, which the edit page shows in capitals, so a save writes them that way:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).after_state_hydrated(|sku: String| sku.to_uppercase())
# ; }
```

`format_state` pairs with `dehydrate_state` for a value whose shape on the page differs from the column's, such as a weight kept in grams and typed in kilograms:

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

A stored value that doesn't decode as the column's type is a server error when a typed hook runs.

## The order of the steps

A submitted value takes these steps on its way to the database:

1. The field's stripping and trimming clean its text.
2. Each `dehydrate_state` rewrites the JSON value.
3. The field's rules check the result.
4. Each `mutate_dehydrated_state` changes the valid value, typed as the column's.
5. The resource writes the value through the model's setter, or passes an extra input to its hooks.

A stored value takes these on its way to a page:

1. Each `after_state_hydrated` changes the value, typed as the column's.
2. Each `format_state` rewrites the JSON value the page shows.

Calling any of the four hooks again adds a step after the earlier ones.

## Change several values at once

A change that reads the whole form or the record goes in the resource's hooks: `mutate_before_create` and `mutate_before_save` change what a write stores, and `mutate_before_fill` changes what the edit and View pages start from. Each gets a `FormData` that reads and writes values by typed column (see [Run code before and after a write](../resources/lifecycle-hooks.md)). A value that depends only on who creates the record goes in a [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses).

## Troubleshooting

### The panel doesn't boot after adding a hook

A typed hook names a type other than the column's, such as `|stock: i64|` on an `i32` column. Name the column's own type: an `Option` column's hook takes the `Option`.

### The derived field stops following

The user edited it by hand, or it held a value that differs from what it would derive when the page opened. From then on it keeps what it holds. Offer a [`ClientAction::set`](field-basics.md#hint_client_action) beside it to fill it from the other field on request.

## See also

- Reference: [`TextInput`](text-input.md#filling-from-other-fields)
- How-to: [Validate input](validation.md)
- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- Concept: [The life of a write](../core-concepts/writes.md)
