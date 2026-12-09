---
title: TagsInput
description: A field for short texts, each a chip the user adds and removes, written to a list column or joined in one text column.
type: reference
related:
  - forms/key-value
  - forms/select
  - forms/repeater
  - forms/field-basics
prerequisites:
  - forms
filament: TagsInput
preview: A customer's form with a Tags input holding wholesale and vip.
---

`TagsInput` is a field that collects short texts, each a chip that the user adds with Enter and removes with its button or with Backspace.

![A customer's tags: three chips, "wholesale", "vip" and "press", and the text "reseller" being typed after them](/previews/forms/tags-input.png)

## Usage

The team labels its customers, so a list finds the wholesale buyers or the press:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TagsInput, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::validation::Rule;

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
            TagsInput::new(Customer::tags)
                .suggestions(["wholesale", "vip", "press"])
                .tag_rules([Rule::alpha_dash(), Rule::max_length(20)])
                .max_items(5),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

The browser sends the tags as a list of strings, a tag per item, and the field starts without any. Each tag is trimmed, and an empty one is dropped. Below the `md` breakpoint the input writes at 16 pixels, so a phone doesn't zoom in.

**Binds to:** `Json<Vec<String>>`, `Vec<String>`, or an `Option` of either. [`TagsInput::separated`](#tagsinputseparated) binds to `String` or `Option<String>`.

**Compiles only on those columns.**

<details>
<summary><code>TagsInput::new</code> on a <code>String</code> column</summary>

```text
error[E0277]: a tags input can't write a column of type `String`
   |
   |     form.components((TagsInput::new(Product::name),))
   |                      -------------- ^^^^^^^^^^^^^ this column isn't a list of text
   |                      |
   |                      required by a bound introduced by this call
   |
   = help: the trait `TextList` is not implemented for `String`
   = note: `TagsInput::new` takes a `Json<Vec<String>>` or `Vec<String>` column, or an `Option` of one; on a text column, `TagsInput::separated(column, ",")` joins the tags
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`suggestions`](#suggestions) | texts | Offers tags as the user types |
| [`split_keys`](#split_keys) | `SplitKey`s | Adds the tag on more keys than Enter |
| [`tag_prefix`](#tag_prefix), [`tag_suffix`](#tag_suffix) | `impl Into<String>` | Text in each chip, outside the value |
| [`color`](#color) | `Color` | Colors the chips |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many tags the value holds |
| [`tag_rules`](#tag_rules) | `Rule`s | Validates each tag |
| [`reorderable`](#reorderable), [`reorderable_with_buttons`](#reorderable_with_buttons) | | Lets the user order the tags |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps how many tags a write may send |
| [`trim`](#trim), [`without_trim`](#without_trim) | | Turns trimming on or off |
| [`strip_characters`](#strip_characters) | characters | Removes characters from each tag |

`TagsInput` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## `TagsInput::separated`

Keeps the tags joined in one text column, by a separator such as `","`. The edit page splits the column's text at it, and typing or pasting the separator in the input adds the tag typed so far. No tag on a nullable column writes `null`. A product's keywords feed the store's search and the page's meta keywords, which read as one line:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
TagsInput::separated(Product::keywords, ",")
    .helper_text("Words shoppers search for, such as \"earbuds\".")
# ,)) }
# fn main() {}
```

A separator that is empty or only whitespace panics, so the panel fails to boot.

[`TagsInput::separated` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.separated)

## Adding tags

### `suggestions`

Offers these tags as the user types. The user may still add others.

### `split_keys`

Adds the tag typed so far on each of these keys as well as Enter: `SplitKey::Space`, `SplitKey::Comma`, `SplitKey::Semicolon`, or `SplitKey::Tab`, which adds the tag rather than moving on while the input holds text.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space])
# ,)) }
# fn main() {}
```

## Look

### `tag_prefix`

Shows text before each tag in its chip, such as `#`. The value doesn't hold it.

### `tag_suffix`

Shows text after each tag in its chip, such as a unit. The value doesn't hold it.

### `color`

Colors the chips, as `color(Color::Info)`. They're neutral by default.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::Color;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((

TagsInput::new(Customer::tags).tag_prefix("#").color(Color::Info)
# ,)) }
# fn main() {}
```

## Validation

### `min_items`

Requires at least that many tags once the field holds any, with the `min_items` rule. A field that must hold tags is also `required`.

### `max_items`

Allows at most that many tags, with the `max_items` rule. The input takes no more once it holds them.

### `tag_rules`

Requires each tag to pass these `laravel::validation::Rule`s, as text. A tag that fails is an error on its place in the list, such as `tags.2`, so the page marks that chip.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use laravel::validation::Rule;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((

TagsInput::new(Customer::tags).tag_rules([Rule::alpha_dash(), Rule::max_length(20)])
# ,)) }
# fn main() {}
```

### `max_items_for_processing`

A write that sends more than 500 tags is a `422` on the field before anything reads them. `max_items_for_processing(n)` sets another cap. It isn't `max_items`, which is a rule whose message the user sees.

### `without_max_items_for_processing`

Processes every tag a write sends, however many.

## Order

### `reorderable`

Puts a handle in each chip, by which the user drags the tag, or moves it from the keyboard: Space or Enter picks it up, the arrow keys, Home and End move it, and Space or Enter drops it. The column keeps the tags in the user's order. The handle's keys stop at the handle, so the input's own arrow keys between chips still work.

### `reorderable_with_buttons`

Adds buttons beside each chip's handle that move the tag back and forth.

## Cleaning the value

### `trim`

Each tag is trimmed by default. `trim()` turns it back on for this field when the panel's [form defaults](field-basics.md) turn trimming off.

### `without_trim`

Keeps the whitespace around each tag.

### `strip_characters`

Removes each of these characters from each tag before the rules run. Each call adds to the earlier ones.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
TagsInput::new(Customer::tags).strip_characters(["#"])
# ,)) }
# fn main() {}
```

## Testing

Send the tags as a list with [`FormData`](../testing/forms.md). A tag that breaks a rule is an error on its place:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_tag_is_one_word(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let tags = vec!["vip".to_owned(), "two words".to_owned()];

    app.halogen()
        .update::<CustomerResource>(
            customer.id,
            FormData::new().set(Customer::tags, Some(Json(tags))),
        )
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["tags.1"]);
    Ok(())
}
```

## See also

- Reference: [`KeyValue`](key-value.md), for pairs of text
- Reference: [`Select`](select.md), for tags picked from a fixed list
- Reference: [`Repeater`](repeater.md), for items of more than one field
- Testing: [Test forms](../testing/forms.md)
- [`TagsInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html)
