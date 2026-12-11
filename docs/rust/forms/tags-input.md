---
title: TagsInput
description: TagsInput edits short text values as chips in a list or separated text column.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TagsInput
---

`TagsInput` edits short text values as chips in a list or separated text column.

## Usage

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

**Binds to:** `Vec<String>`, `Json<Vec<String>>` and nullable variants; the separated constructor binds to text.

**Compiles only on:** string lists for `new` or text for `separated`. Enter commits a tag; Backspace in empty input removes the last chip. Blur commits pending text and Escape discards it. Browser additions trim text and drop blanks and duplicates.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Suggested tags](#suggestions) | `suggestions` | texts | Offer matching tag text without restricting the user to those suggestions. |
| [Tag commit keys](#split_keys) | `split_keys` | `SplitKey`s | Commit pending text with the supplied `SplitKey` values as well as Enter. |
| [Text before a tag](#tag_prefix) | `tag_prefix` | `impl Into<String>` | Display text before each chip’s value without storing that prefix. |
| [Text after a tag](#tag_suffix) | `tag_suffix` | `impl Into<String>` | Display text after each chip’s value without storing that suffix. |
| [Chip color](#color) | `color` | `Color` | Apply a semantic `Color` to the tag chips. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require at least the configured item count when a value is supplied. |
| [Maximum count](#max_items) | `max_items` | `u32` | Reject a list above the configured count and stop the control offering further items once it reaches that count. |
| [Rules for each tag](#tag_rules) | `tag_rules` | `Rule`s | Validate individual tags with `laravel::validation::Rule` values. |
| [Stored order](#reorderable) | `reorderable` | — | Expose movement controls and save the chosen sequence in the list column. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | — | Add up and down buttons alongside the drag handles, providing another way to change list order. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap the number of values processed independently of the user-facing count rule. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Remove the processing-count cap. |
| [Whitespace removal](#trim) | `trim` |  | Remove surrounding whitespace before validation. |
| [Preserved whitespace](#without_trim) | `without_trim` | — | Keep leading and trailing whitespace for this field, overriding the panel’s trimming default. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Remove every occurrence of the supplied characters before trimming and validation. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Text storage with a separator [#tagsinputseparated]

Join tags into a text column and split that text on Edit. A separator commits pending input; empty or whitespace-only separators stop boot. Clearing a nullable value writes `null`.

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

[`TagsInput::separated` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.separated)

## Adding tags

Suggestions help users reuse a label. They do not restrict accepted values; per-tag rules do that.

### Suggested tags [#suggestions]

Offer matching tag text without restricting the user to those suggestions.

[`suggestions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.suggestions)

### Tag commit keys [#split_keys]

Commit pending text with the supplied `SplitKey` values as well as Enter. Tab commits nonempty input or moves focus when input is empty.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

These options change the control’s presentation. They do not change the value stored by the model.

### Text before a tag [#tag_prefix]

Display text before each chip’s value without storing that prefix.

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

### Text after a tag [#tag_suffix]

Display text after each chip’s value without storing that suffix.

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

### Chip color [#color]

Apply a semantic `Color` to the tag chips. Chips use a neutral color without an override.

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

Count rules constrain the list and tag rules constrain each member. The default processing cap of 500 returns `422` before per-tag work when exceeded.

### Minimum count [#min_items]

Require at least the configured item count when a value is supplied. Add `required` when an empty selection must fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.min_items)

### Maximum count [#max_items]

Reject a list above the configured count and stop the control offering further items once it reaches that count.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items)

### Rules for each tag [#tag_rules]

Validate individual tags with `laravel::validation::Rule` values. A failed tag reports an indexed error such as `tags.2`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Processing limit [#max_items_for_processing]

Cap the number of values processed independently of the user-facing count rule. The default is 500.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

Remove the processing-count cap. Set a finite cap when requests must bound their per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_max_items_for_processing)

## Order

Ordering controls change the sequence stored in the list.

### Stored order [#reorderable]

Expose movement controls and save the chosen sequence in the list column.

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

### Movement buttons [#reorderable_with_buttons]

Add up and down buttons alongside the drag handles, providing another way to change list order.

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

Cleaning runs before validation. The [value lifecycle](form-state.md) distinguishes cleaning, decoding and persistence.

### Whitespace removal [#trim]

`TagsInput::trim` enables server-side trimming for each tag. The browser trims additions independently, even when server trimming is disabled.

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.trim)

### Preserved whitespace [#without_trim]

`TagsInput::without_trim` preserves submitted whitespace on the server. Tags created through the browser remain trimmed there.

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_trim)

### Character removal [#strip_characters]

Remove every occurrence of the supplied characters before trimming and validation. Repeated calls add characters to remove.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
