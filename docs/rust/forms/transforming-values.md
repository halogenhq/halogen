---
title: Transform values on the way in and out
description: Transform form values at the stage where display, validation or persistence needs the transformed result.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: State casting and mutation
---

Transform form values at the stage where display, validation or persistence needs the transformed result.

Before you start, read the [value lifecycle](form-state.md) and choose whether your rule should validate the original or transformed value.

## Fill a field from others

Use `derive_from` on a text input or textarea to follow another typed text field. `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` and `Trim` run in the browser without a request. A manual destination edit stops following; a stored value that differs from the derivation starts in that state. `derive_from_template` consumes one source per `{}` and uses `{{` or `}}` for literal braces; a mismatched count stops boot.

Slug derivation keeps lowercase letters, marks and digits of every script and joins word runs with dashes. It does not transliterate accents: Café Crème produces `café-crème`. Your pattern must accept what the derivation produces. A client action can let the user regenerate a manually edited destination.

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

## Clean text before it's checked

Text inputs, textareas and tags trim on the server by default. Character removal precedes trimming. The phone example removes punctuation before its validation sees the value. Field options can override the panel’s trim default, while passwords always retain spaces.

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

## Change the value before it's checked

Use `dehydrate_state_with` for JSON input transformations before validation. The closure takes and returns `halogen::json::Value`, because the input has not yet passed its rules. Lowercasing before a unique check makes that check see lowercase text.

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
    .dehydrate_state_with(|email| match email {
        Value::String(email) => Value::String(email.to_lowercase()),
        other => other,
    })
# ; }
```

## Change the value before it's written

Use `mutate_dehydrated_state_with` after validation for a typed transformation. Nullable columns require the entire `Option` type; incompatible hook types panic during form construction. Model columns receive the result through their setters, while extra inputs deliver it to resource hooks. Do not use a post-validation mutation to evade the constraint the rule is meant to enforce.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name)
    .required()
    .max_length(255)
    .mutate_dehydrated_state_with(|name: String| {
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    })
# ; }
```

## Change the value a page shows

`after_state_hydrated` transforms typed loaded values and Create defaults. `format_state_with` then transforms JSON on Edit and View; it does not format Create defaults. Pair JSON formatting with a dehydration transform when the displayed unit or shape differs from storage. A stored value that fails typed hydration returns a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).after_state_hydrated(|sku: String| sku.to_uppercase())
# ; }
```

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
    .format_state_with(|grams| Value::from(grams.as_f64().map(|grams| grams / 1000.0)))
    .dehydrate_state_with(|kg| Value::from(kg.as_f64().map(|kg| kg * 1000.0)))
# ; }
```

## The order of the steps

On load, typed hydration precedes JSON formatting. On submit, character removal precedes trimming, JSON dehydration and validation; typed mutation follows validation. Repeated hook calls compose in declaration order. [Form values and their lifecycle](form-state.md) places those stages in the full resource write.

## Change several values at once

Use resource hooks when a change needs several fields or the record. `mutate_before_fill` prepares loaded values; `mutate_before_create` and `mutate_before_save` modify typed write data. A value assigned from the creating user alone belongs in `Hidden::fill_on_create`.

## Troubleshooting

Check the column type and the stage where a transformation runs before changing its rules.

### The panel doesn't boot after adding a hook

A typed hook must accept the field’s decoded type. Supply `i32` for an integer field and the complete `Option<T>` for a nullable field.

### The derived field stops following

Manual edits stop automatic derivation. A preexisting destination that differs from the derived source also stays independent. Offer an explicit regenerate action when users need to opt back into the derived value.

### A derived slug fails its format rule

An ASCII-only expression rejects accented and non-Latin slugs. Use Unicode letter, mark and digit classes, as the [validation example](validation.md#add-rules-to-a-field) does.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
