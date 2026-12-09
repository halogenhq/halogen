---
title: TagsInput
description: Enter short text values as chips, stored in a string list or joined in a text column.
type: reference
related:
  - forms/key-value
  - forms/select
  - forms/repeater
  - forms/field-basics
prerequisites:
  - forms
filament: TagsInput
---

`TagsInput` turns a list of short text values into editable chips.

## Usage

In Shop, customer tags identify buyers and contacts with labels such as wholesale or press:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with a Tags input holding wholesale and vip."}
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

Press Enter to add a tag or Backspace in an empty input to remove the last chip. Leaving commits pending text; Escape discards it. The browser trims additions, drops blanks and duplicates, and submits a string list. Create begins with no tags.

**Binds to:** `Json<Vec<String>>`, `Vec<String>` and nullable variants. Use [`TagsInput::separated`](#tagsinputseparated) for text storage.

**Compiles only on:** string-list columns when constructed with `TagsInput::new`.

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

Use shared [field options](field-basics.md) and [validation rules](validation.md) for field-wide behavior.

## `TagsInput::separated`

`TagsInput::separated` joins values with a separator into `String` or `Option<String>`. Edit splits the stored text into chips. Typing or pasting a separator commits the preceding text. Clearing a nullable column stores `null`.

```rust,standalone_crate {preview="A Keywords tags input with over-ear, noise cancelling, bluetooth and travel chips, over helper text about shopper searches."}
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
TagsInput::separated(Product::keywords, ",")
    .helper_text("Words shoppers search for, such as \"earbuds\".")
# ,)) }
# fn main() {}
```

Form construction panics and prevents boot if the separator is empty or contains only whitespace.

[`TagsInput::separated` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.separated)

## Adding tags



### `suggestions`

`TagsInput::suggestions` offers matching choices as the user types, without restricting tags to those suggestions.

[`suggestions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.suggestions)

### `split_keys`

`TagsInput::split_keys` enables `SplitKey::Space`, `Comma`, `Semicolon` or `Tab` in addition to Enter. Tab commits a nonempty input; with no text, it moves focus.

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

`tag_prefix` adds text before each displayed tag without storing that prefix:

```rust,standalone_crate {preview="Tags chips displaying #wholesale and #vip."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((TagsInput::new(Customer::tags).tag_prefix("#"),))
}
# fn main() {}
```

[`tag_prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_prefix)

### `tag_suffix`

`tag_suffix` adds text after each displayed tag without storing that suffix:

```rust,standalone_crate {preview="Tags chips displaying wholesale customer and vip customer."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((TagsInput::new(Customer::tags).tag_suffix(" customer"),))
}
# fn main() {}
```

[`tag_suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_suffix)

### `color`

`TagsInput::color` changes neutral chips to a chosen color, such as `Color::Info`.

```rust,standalone_crate {preview="A Tags input with blue wholesale and vip chips, each with a # before the tag."}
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

`TagsInput::min_items` enforces a lower count when the value contains tags. Add `required()` to reject an empty list too.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.min_items)

### `max_items`

`TagsInput::max_items` validates the upper count and prevents adding more tags once the input reaches it.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items)

### `tag_rules`

`TagsInput::tag_rules` validates each tag as text using `laravel::validation::Rule`. Errors name the indexed item, such as `tags.2`.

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

`TagsInput::max_items_for_processing` changes the default processing cap of 500 tags. Larger submissions receive a field-level `422` before processing items. Use `max_items` for the count users may select.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items_for_processing)

### `without_max_items_for_processing`

`TagsInput::without_max_items_for_processing` permits processing any number of tags.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_max_items_for_processing)

## Order



### `reorderable`

`reorderable` adds drag handles and preserves tag order. Space or Enter picks up a handle; arrows, Home and End move it; Space or Enter drops it. Input arrow keys still navigate chips.

```rust,standalone_crate {preview="Wholesale and vip tags in stored order, each with a drag handle."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((TagsInput::new(Customer::tags).reorderable(),))
}
# fn main() {}
```

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable)

### `reorderable_with_buttons`

`reorderable_with_buttons` adds backward and forward controls beside each drag handle:

```rust,standalone_crate {preview="Wholesale and vip tags with drag handles and backward and forward movement controls."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((TagsInput::new(Customer::tags).reorderable_with_buttons(),))
}
# fn main() {}
```

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable_with_buttons)

## Cleaning the value



### `trim`

The server trims whitespace from tags by default. `TagsInput::trim` enables that behavior for a field when the panel's [form defaults](field-basics.md) disable trimming.

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.trim)

### `without_trim`

`TagsInput::without_trim` preserves whitespace on the server. Tags added through the browser are still trimmed there.

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_trim)

### `strip_characters`

`TagsInput::strip_characters` removes specified characters from each tag before validation. Further calls add to the characters removed.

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

Send a string list with [`FormData`](../testing/forms.md) and assert the indexed path of a tag that fails validation:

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
