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

`TagsInput` turns short pieces of text into chips and saves them as a list or separated text.

## Usage

`CustomerResource` suggests three tags. It lets staff enter up to five, each matching `Rule::alpha_dash` and limited to 20 characters. Import `Rule` from `laravel::validation`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a Tags input holding wholesale and vip."'}

**Binds to:** `Vec<String>`, `Json<Vec<String>>` and their nullable forms. Use `separated` for text storage.

**Compiles only on:** string lists for `TagsInput::new` and text for `TagsInput::separated`.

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
| [Suggested tags](#suggestions) | `suggestions` | texts | Offers matching text. |
| [Tag commit keys](#split_keys) | `split_keys` | `SplitKey`s | Adds keys that finish a tag. |
| [Text before a tag](#tag_prefix) | `tag_prefix` | `impl Into<Label>` | Shows text before each chip's value. |
| [Text after a tag](#tag_suffix) | `tag_suffix` | `impl Into<Label>` | Shows text after each chip's value. |
| [Chip color](#color) | `color` | `Color` | Colors the chips. |
| [Minimum count](#min_items) | `min_items` | `u32` | Sets the fewest tags of a list. |
| [Maximum count](#max_items) | `max_items` | `u32` | Sets the most tags of a list. |
| [Rules for each tag](#tag_rules) | `tag_rules` | `Rule`s | Checks each tag. |
| [Stored order](#reorderable) | `reorderable` | None | Lets the user drag tags into order. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | None | Adds buttons that move a tag. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Caps the tags a request may send. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Removes that cap. |
| [Whitespace removal](#trim) | `trim` | None | Trims each submitted tag. |
| [Preserved whitespace](#without_trim) | `without_trim` | None | Keeps submitted spaces. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Removes the listed characters. |

[Field basics](field-basics.md) covers shared options. See [Validation rules](validation-rules.md) for list errors.

## Text storage with a separator [#tagsinputseparated]

In a product form, `TagsInput::separated` joins keywords with a comma and splits them again on Edit. Typing the separator finishes a tag. Empty or whitespace-only separators stop boot. Clearing a nullable field writes `null`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/3]{meta='preview="A Keywords tags input with over-ear, noise cancelling, bluetooth and travel chips, over helper text about shopper searches."'}

[`TagsInput::separated` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.separated)

## Adding tags

Press `Enter` or leave the field to finish a tag. `Escape` discards pending text. `Backspace` in an empty input removes the last chip. The browser trims additions and skips blanks and duplicates.

### Suggested tags [#suggestions]

`suggestions` offers matches such as `vip` while the user types. Other text can pass the same rules.

[`suggestions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.suggestions)

### Tag commit keys [#split_keys]

This customer field accepts comma and space alongside `Enter`. With `SplitKey::Tab`, a tab finishes pending text or moves focus when the input is empty.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/4]{meta='title="src/admin/resources/products.rs"'}

[`split_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.split_keys)

## Look

These options change how the chips look and leave the stored tags alone. The text around a tag takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Text before a tag [#tag_prefix]

Prefix customer tags with `#` so `vip` appears as `#vip`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/5]{meta='preview="Tags chips displaying #wholesale and #vip."'}

[`tag_prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_prefix)

### Text after a tag [#tag_suffix]

Append a space and `customer` to show `vip customer` for the same tag.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/6]{meta='preview="Tags chips displaying wholesale customer and vip customer."'}

[`tag_suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_suffix)

### Chip color [#color]

Import `halogen::Color` to replace the neutral chip color. This form combines `Color::Info` with the hash prefix.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/7]{meta='preview="A Tags input with blue wholesale and vip chips, each with a # before the tag."'}

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.color)

## Validation

Check the list length separately from the spelling of each item.

### Minimum count [#min_items]

`min_items` checks a supplied list. Add `required` to disallow an empty list.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.min_items)

### Maximum count [#max_items]

`max_items` stops additions at the limit and rejects longer submissions.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items)

### Rules for each tag [#tag_rules]

`tag_rules` applies each rule to each tag. This customer form checks characters and length. An error on the third tag uses `tags.2`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/8]{meta='title="src/admin/resources/products.rs"'}

[`tag_rules` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.tag_rules)

### Processing limit [#max_items_for_processing]

`max_items_for_processing` defaults to 500. Exceeding it returns `422` before per-tag checks.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes the early limit. Retain a cap when per-tag work needs a bound.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_max_items_for_processing)

## Order

The order the user chooses becomes the stored sequence.

### Stored order [#reorderable]

`reorderable` lets the user drag customer tags into position.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/9]{meta='preview="Wholesale and vip tags in stored order, each with a drag handle."'}

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable)

### Movement buttons [#reorderable_with_buttons]

`reorderable_with_buttons` adds backward and forward buttons alongside the handles.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/10]{meta='preview="Wholesale and vip tags with drag handles and backward and forward movement controls."'}

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.reorderable_with_buttons)

## Cleaning the value

The server cleans each tag before checking it. See the [value lifecycle](form-state.md) for the order of callbacks.

### Whitespace removal [#trim]

`trim` removes surrounding whitespace on the server even if the panel disables trimming by default.

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.trim)

### Preserved whitespace [#without_trim]

`without_trim` preserves spaces in submitted values. The browser still trims tags as the user adds them.

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.without_trim)

### Character removal [#strip_characters]

Remove every `#` before trimming and validation. Repeated calls add to the set of characters to remove.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/11]{meta='title="src/admin/resources/products.rs"'}

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TagsInput.html#method.strip_characters)

## Testing

Register the customer tag rules before running this [test](../testing/forms.md). Staff submit `vip` and `two words`. The space breaks `alpha_dash` on the second tag, so the test expects `422` and `tags.1`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/tags_input.rs#forms/tags-input/12]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
