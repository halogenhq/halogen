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

`Textarea` collects several lines of plain text and preserves line breaks within the value.

## Usage

In `OrderResource::form`, notes start at three rows and grow as the user types. The helper text suggests packing instructions. `Slot::character_count` shows progress toward the 1,000-character limit.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with its number and a Notes textarea holding a delivery instruction, with its character count under it."'}

**Binds to:** `String`, `Option<String>` and `PasswordHash`. Use a [password input](text-input.md#password) when the value needs masking.

**Compiles only on:** columns implementing `Text`. The compiler rejects `Product::stock` because it holds an integer.

<details>
<summary>Compiler rejection</summary>

::include[../../../rust/examples/shop/tests/compile_fail/forms/textarea/usage_2.rs#forms/textarea/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Visible lines](#rows) | `rows` | `u32` | Set the initial height. |
| [Growing height](#autosize) | `autosize` | None | Grow with the content. |
| [Width in characters](#cols) | `cols` | `u32` | Request a character width. |
| [Extension markup](#without_grammarly) | `without_grammarly` | None | Ask Grammarly to skip this field. |
| [Whitespace removal](#trim) | `trim` |  | Trim surrounding whitespace. |
| [Preserved whitespace](#without_trim) | `without_trim` | None | Keep surrounding whitespace. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Remove specified characters. |
| [Derived text](#derive_from) | `derive_from` | columns and a `Derive` or a template | Follow another field. |
| [Text from a template](#derive_from_template) | `derive_from_template` | columns and a `Derive` or a template | Combine several inputs. |
| [Initial value](#default) | `default` | `impl Into<String>` | Set initial text. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compose initial text per user. |

[Field basics](field-basics.md) covers placement and help. [Validation rules](validation-rules.md) lists length and text checks.

## Size

Choose the height in lines and the width in characters.

### Visible lines [#rows]

`Textarea::rows` defaults to four. This order form reserves five lines for notes.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/3]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea five lines tall, holding the note to leave the parcel at the front desk."'}

[`rows` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.rows)

### Growing height [#autosize]

Combine `rows(2)` with `autosize` to start smaller and grow as the notes fill the available lines.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/4]{meta='title="src/admin/resources/orders.rs"'}

[`autosize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.autosize)

### Width in characters [#cols]

`cols(60)` requests room for 60 characters. The parent container limits the actual width.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/5]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea sixty characters wide, narrower than the form, holding the front-desk delivery note."'}

[`cols` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.cols)

## Typing

The browser can pass instructions to extensions that assist text entry.

### Extension markup [#without_grammarly]

`EmailTemplate` derives `halogen::Input` and the serde traits. Its 12-row body field uses `without_grammarly` to ask the extension to leave the template alone.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/6]{meta='title="src/admin/resources/orders.rs"'}

[`without_grammarly` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.without_grammarly)

## Cleaning the value

The server cleans the value before [validation](validation.md). Choose whether the text needs to retain leading and trailing space.

### Whitespace removal [#trim]

`trim` removes whitespace at the edges of order notes. A whitespace-only value becomes `None` for this optional field.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/7]{meta='title="src/admin/resources/orders.rs"'}

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.trim)

### Preserved whitespace [#without_trim]

`without_trim` preserves spaces around `GiftInput::card_message` even when the panel normally trims text.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/8]{meta='title="src/admin/resources/orders.rs"'}

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.without_trim)

### Character removal [#strip_characters]

This order form removes every zero-width space before trimming. Repeat `strip_characters` to remove additional characters.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/9]{meta='title="src/admin/resources/orders.rs"'}

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.strip_characters)

## Filling from other fields

The browser updates a derived field until the user edits it. [Transform values](transforming-values.md) explains when to use a server callback instead.

### Derived text [#derive_from]

`ListingInput` has a summary and a search snippet. Place a summary input alongside the snippet shown here. `Derive::Trim` copies the summary without outer spaces. Other choices include `Copy`, `Slug`, `Lowercase` and `Uppercase`.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/10]{meta='title="src/admin/resources/orders.rs"'}

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from)

### Text from a template [#derive_from_template]

`derive_from_template` substitutes one source for each `{}` in order. Write `{{` and `}}` for literal braces. A count mismatch stops boot.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.derive_from_template)

## Defaults

Create uses a default for an omitted writable field. Edit keeps the stored notes.

### Initial value [#default]

Start delivery instructions with **Leave at the front desk.** The user can change them before saving.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/11]{meta='title="src/admin/resources/orders.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default)

### Initial value from the user [#default_with]

Import `User` from `crate::models`. The callback returns a sentence naming the team member taking the phone order. Its result must fit the column.

::include[../../../rust/examples/shop/docs/forms-fields/src/textarea.rs#forms/textarea/12]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Textarea.html#method.default_with)

## Testing

The [test](../testing/forms.md) submits two lines of notes as staff. It checks the Edit redirect and reloads the order. The surrounding spaces disappear while the line break between the instructions remains.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/textarea.rs#forms/textarea/13]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
