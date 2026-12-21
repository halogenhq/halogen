---
title: TextInput, Textarea and OneTimeCodeInput
description: Collect one line, a number, multiline text or a fixed number of digits.
type: reference
related:
  - forms/validation
  - forms/expressions
  - forms/field-basics
---

Choose the control by the value you need to store, then add the [validation rules](validation.md#validation-rules) that constrain it. For buttons beside the input, see [Form actions](field-basics.md#form-actions).

## TextInput [#text-input]

`TextInput` edits one line of text or a number.

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with name, email, phone and country inputs, filled in for Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/1]{meta='title="admin/customers.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Contact | `email`, `tel`, `url` | `Email`, `Tel`, `URL` | Validate an email, phone number or HTTP(S) URL and request a matching keyboard. |
| Passwords | `password`, `revealable`, `current_password` | `Password`, `Revealable`, `CurrentPassword` | Mask the input, offer a reveal button or check the acting user's password. |
| Number | `numeric`, `integer` | `Numeric`, `Integer` | Require a number or a whole number. |
| Bounds | `min_value`, `max_value` | `MinValue`, `MaxValue` | Reject numbers outside inclusive limits. |
| Increment | `step`, `multiple_of` | `Step`, `MultipleOf` | Set the arrow increment or require divisibility on save. |
| Comparison | `gt`, `gte`, `lt`, `lte` | `GT`, `GTE`, `LT`, `LTE` | Compare against another numeric column, strictly or allowing equality. |
| Money | `money` | `Money` | Read an amount in the user's locale for an ISO 4217 currency. |
| Mask | `mask` | `Mask` | Apply a pattern or fixed money separators and precision. |
| Affixes | `prefix`, `suffix`, `prefix_icon`, `suffix_icon` | `Prefix`, `Suffix`, `PrefixIcon`, `SuffixIcon` | Put text or an icon outside the value. |
| Clipboard | `copyable` | `Copyable` | Add a copy button. |
| Suggestions | `datalist` | `Datalist` | Offer values while allowing other input. |
| Keyboard | `autocapitalize`, `autocomplete` | `Autocapitalize`, `Autocomplete` | Hint at capitalization and the value to autofill. |

:::rust
<details>
<summary>Why a text column cannot take a numeric minimum</summary>

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

</details>
:::

<details>
<summary>Email, phone and website inputs</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/5]{meta='title="admin/suppliers.go"'}

</details>

### Keep a secret [#secret]

Use :rust[`Secret`]:go[`form.Secret`] for a key the page must never return. It masks the input and the activity log. A blank edit preserves the stored value. Use :rust[`Secret::new` and `is_empty`]:go[`form.NewSecret` and `IsZero`] to construct and check a secret. Call :rust[`expose`]:go[`Expose`] only where you need the plaintext.

Password masking alone doesn't hash an arbitrary string. For a current password check, require the input as well if the user must supply it.

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/payment-gateway-key]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/payment-gateway-key]{meta='title="admin/settings.go"'}

<details>
<summary>Password entry, reveal and verification</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/6]{meta='title="admin/team.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/7]{meta='title="src/admin/resources/products.rs" preview="An empty Password input with a show-password button, on a team member form."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/7]{meta='title="admin/team.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/8]{meta='title="admin/account.go"'}

</details>

### Enter prices and quantities

A numeric column already asks for a number. Choose money formatting when separators should follow the user's locale. Use a mask for a fixed pattern. In a text pattern, `9` takes a digit, `a` a letter and `*` either.

<details>
<summary>Number types, bounds and comparisons</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/9]{meta='title="admin/shipping.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/10]{meta='title="admin/addresses.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/11]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/12]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/13]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/14]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/15]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/15]{meta='title="admin/sales.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/16]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/16]{meta='title="admin/sales.go"'}

</details>

<details>
<summary>Currency and fixed patterns</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/24]{meta='title="src/admin/resources/products.rs" preview="A Price input showing $249.00 as US dollars for the Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/24]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/25]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/25]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Affixes and form actions</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/17]{meta='title="src/admin/resources/orders.rs" preview="A Number input with a # add-on before it, holding order 10263."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/17]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/18]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 with a units add-on after it, for the Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/18]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/19]{meta='title="src/admin/resources/customers.rs" preview="An Email input with an envelope icon before ethan.carter@example.com inside its box."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/19]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/20]{meta='title="src/admin/resources/customers.rs" preview="A Country input holding United States with a globe icon at the end of its box."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/20]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/21]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/21]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/22]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/normalize_sku.go#forms/text-input/22]{meta='title="admin/normalize_sku.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/23]{meta='title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones with a wand button inside its box that fills it from the name."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/generate_slug.go#forms/text-input/23]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Suggestions, capitalization and autofill</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/26]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/26]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/27]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/27]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/28]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/28]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Cleaning, derived values and defaults</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/29]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/29]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/30]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/30]{meta='title="admin/gifts.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/31]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/31]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/32]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/32]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/33]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/33]{meta='title="admin/listings.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/34]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/34]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/35]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/35]{meta='title="admin/orders.go"'}

</details>

## Textarea

`Textarea` preserves line breaks in text.

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with its number and a Notes textarea holding a delivery instruction, with its character count under it."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Height | `rows`, `autosize` | `Rows`, `Autosize` | Set the starting rows or grow with the content. |
| Width | `cols` | `Cols` | Set the visible width in characters. |
| Writing assistance | `without_grammarly` | `WithoutGrammarly` | Ask Grammarly to skip the field. |

Both text controls support [cleaning and derived values](expressions.md#transforming-values).

:::rust
<details>
<summary>A stock count cannot store multiline text</summary>

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/textarea_usage_2.rs#forms/text-input/textarea-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

</details>
:::

<details>
<summary>Size and writing assistance</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-3]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea five lines tall, holding the note to leave the parcel at the front desk."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-5]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea sixty characters wide, narrower than the form, holding the front-desk delivery note."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-6]{meta='title="admin/orders.go"'}

</details>

<details>
<summary>Clean, derive and prefill notes</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-8]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-9]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-10]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-11]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-12]{meta='title="admin/orders.go"'}

</details>

## OneTimeCodeInput [#one-time-code-input]

Bind a code to text so a leading zero survives. The server checks the digit count. Your action verifies the code.

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-1]{meta='title="src/admin/pages/confirm_phone.rs" preview="A required Code input with six empty digit boxes."'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-1]{meta='title="admin/confirm_phone.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Digits | `length` | `Length` | Set a positive count in place of six. |
| Submission | `submit_on_completion` | `SubmitOnCompletion` | Submit when every box has a digit. |

<details>
<summary>Length and automatic submission</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-2]{meta='title="src/admin/actions/confirm_phone.rs" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-2]{meta='title="admin/confirm_phone.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-3]{meta='title="src/admin/actions/confirm_phone.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-3]{meta='title="admin/confirm_phone.go"'}

</details>
