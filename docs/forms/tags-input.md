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

`TagsInput` collects short text values as removable chips.

![A customer's tags: three chips, "wholesale", "vip" and "press", and the text "reseller" being typed after them](/previews/forms/tags-input.png)

## Usage

Customer tags help the team identify wholesale buyers and press contacts:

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

Enter adds a tag; Backspace in an empty input removes the last one. Leaving the input commits pending text, while Escape discards it. The browser removes blank and duplicate tags and submits a string list. Create forms start empty.

**Binds to:** `Json<Vec<String>>`, `Vec<String>` and their `Option` equivalents. [`TagsInput::separated`](#tagsinputseparated) binds to text.

**Compiles only on:** string-list columns for `TagsInput::new`.

<details>
<summary>A list constructor bound to a text column</summary>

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

`TagsInput` also takes every [field option](field-basics.md) and [validation rule](validation.md).

## `TagsInput::separated`

Stores tags in `String` or `Option<String>`, joined by the supplied separator. Edit forms split that text into chips. Typing or pasting the separator commits the preceding text as tags. Clearing a nullable field stores `null`.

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

An empty or whitespace-only separator panics during form construction and stops boot.

[`TagsInput::separated` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.separated)

## Adding tags

### `suggestions`

Offers matching suggestions while allowing users to enter other tags.

[`suggestions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.suggestions)

### `split_keys`

Adds commit keys alongside Enter: `SplitKey::Space`, `Comma`, `Semicolon` or `Tab`. Tab commits text when the input contains some; otherwise it moves focus.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
TagsInput::new(Customer::tags).split_keys([SplitKey::Comma, SplitKey::Space])
# ,)) }
# fn main() {}
```

[`split_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.split_keys)

## Look

### `tag_prefix`

Displays text before each chip's tag without adding it to the value.

[`tag_prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_prefix)

### `tag_suffix`

Displays text after each tag without storing it.

[`tag_suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_suffix)

### `color`

Sets chip color, such as `Color::Info`. Chips use neutral styling by default.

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

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.color)

## Validation

### `min_items`

Requires a minimum count when tags are present. Add `required()` to reject an empty list.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.min_items)

### `max_items`

Limits the count on the server and prevents the input from adding tags beyond it.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items)

### `tag_rules`

Applies `laravel::validation::Rule` values to each tag as text. Errors identify the list position, such as `tags.2`.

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

[`tag_rules` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_rules)

### `max_items_for_processing`

Sets how many submitted tags Halogen processes. The default cap is 500; larger requests receive `422` on the field before item processing. Use `max_items` for a user-facing selection rule.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes the processing cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_max_items_for_processing)

## Order

### `reorderable`

Adds drag handles and preserves the selected order. On a handle, Space or Enter starts moving; arrows, Home and End choose a position; Space or Enter drops the tag. The input retains its own arrow-key navigation between chips.

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable)

### `reorderable_with_buttons`

Adds backward and forward buttons beside the drag handles.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable_with_buttons)

## Cleaning the value

### `trim`

Trims tag whitespace on the server by default. Use `trim()` to enable it for this field when the panel's [form defaults](field-basics.md) disable it.

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.trim)

### `without_trim`

Disables server trimming for this field. The browser still trims tags as it adds them.

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_trim)

### `strip_characters`

Removes the supplied characters from every tag before validation. Repeated calls accumulate characters.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
TagsInput::new(Customer::tags).strip_characters(["#"])
# ,)) }
# fn main() {}
```

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.strip_characters)

## Testing

Submit a string list with [`FormData`](../testing/forms.md) and assert the indexed error for an invalid tag:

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
