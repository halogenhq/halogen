---
title: TextInput
description: TextInput edits one line of text, a number, an address, a password or a secret.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TextInput
---

`TextInput` collects one line and checks it against a text, number, address or password field.

## Usage

`CustomerResource::form` returns four inputs. Name and country have length limits. Email must be unique. Phone is optional and has a copy button. The table makes the customer's name searchable.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with name, email, phone and country inputs, filled in for Ethan Carter."'}

**Binds to:** text, supported integers, `f32`, `f64`, `Decimal`, IP addresses, a [`Secret`](#secret) and their nullable forms. `PasswordHash` and `Secret` use masked entry.

**Compiles only on:** compatible column types. Text options require `Text` and numeric bounds require `Numeric`. The compiler rejects `min_value(1)` on `Customer::name` because the name holds a string.

<details>
<summary>Compiler rejection</summary>

::include[../../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email addresses](#email) | `email` | None | Checks an email address. |
| [Telephone numbers](#tel) | `tel` | None | Checks a phone number. |
| [Web addresses](#url) | `url` | None | Checks a web address. |
| [Password entry](#password) | `password` | None | Masks the input. |
| [Password visibility](#revealable) | `revealable` | None | Lets users inspect their entry. |
| [Current password verification](#current_password) | `current_password` | None | Verifies the signed-in user's password. |
| [Locale-aware currency](#money) | `money` | an ISO 4217 code | Formats currency by locale. |
| [Numeric text](#numeric) | `numeric` | None | Requires numeric text. |
| [Whole numbers](#integer) | `integer` | None | Requires whole numbers. |
| [Minimum value](#min_value) | `min_value` | the column's number | Sets a lower bound. |
| [Maximum value](#max_value) | `max_value` | the column's number | Sets an upper bound. |
| [Movement increment](#step) | `step` | the column's number | Sets the browser increment. |
| [Required multiples](#multiple_of) | `multiple_of` | the column's number | Enforces a divisor. |
| [Greater than another field](#gt) | `gt` | another number column | Requires a greater value. |
| [At least another field](#gte) | `gte` | another number column | Requires an equal or greater value. |
| [Less than another field](#lt) | `lt` | another number column | Requires a smaller value. |
| [At most another field](#lte) | `lte` | another number column | Requires an equal or smaller value. |
| [Leading text](#prefix) | `prefix` | `impl Into<Label>` | Adds leading text. |
| [Trailing text](#suffix) | `suffix` | `impl Into<Label>` | Adds trailing text. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Adds a leading icon. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Adds a trailing icon. |
| [Copy button](#copyable) | `copyable` | None | Offers a clipboard button. |
| [Leading server action](#prefix_action) | `prefix_action` | an action type | Runs a server action before the input. |
| [Trailing server action](#suffix_action) | `suffix_action` | an action type | Runs a server action after the input. |
| [Leading browser action](#prefix_client_action) | `prefix_client_action` | `ClientAction` | Places a local action first. |
| [Trailing browser action](#suffix_client_action) | `suffix_client_action` | `ClientAction` | Places a local action last. |
| [Input masks](#mask) | `mask` | `Money` or `Pattern` | Guides entry with a pattern. |
| [Suggested text](#datalist) | `datalist` | texts | Offers suggestions. |
| [Touch-keyboard capitalization](#autocapitalize) | `autocapitalize` | `Autocapitalize` | Hints at capitalization. |
| [Browser autofill](#autocomplete) | `autocomplete` | `Autocomplete` | Identifies the autofill value. |
| [Whitespace removal](#trim) | `trim` | None | Trims surrounding whitespace. |
| [Preserved whitespace](#without_trim) | `without_trim` | None | Preserves surrounding whitespace. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Removes specified characters. |
| [Derived text](#derive_from) | `derive_from` | a column and a `Derive` | Follows another field. |
| [Text from a template](#derive_from_template) | `derive_from_template` | columns and a template | Combines several values. |
| [Initial value](#default) | `default` | a value compatible with the column | Sets a fixed Create value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Computes a Create value. |

[Field basics](field-basics.md) covers shared settings. [Validation rules](validation-rules.md) lists constraints and messages.

## Kinds of input

The column determines the initial control. Choose a more specific kind to guide entry and check the format.

### Email addresses [#email]

`TextInput::email` requests email entry and checks the address on the server. This customer form also requires a value and checks uniqueness.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

[`email` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.email)

### Telephone numbers [#tel]

`tel` requests a telephone keypad. The customer field accepts up to 32 characters, including a leading plus, parentheses and digit groups separated by spaces, dots, slashes or dashes.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/4]{meta='title="src/admin/resources/customers.rs"'}

[`tel` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.tel)

### Web addresses [#url]

`SupplierInput` derives `halogen::Input` and the serde traits. If the user fills its optional website, `url` requires HTTP or HTTPS. This form also limits the address to 255 characters.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/5]{meta='title="src/admin/resources/products.rs"'}

[`url` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.url)

### Password entry [#password]

The `TeamMember` input requires a password on Create and checks a minimum length of 12. `password` masks entry, preserves spaces and excludes the value from drafts. Edit omits a stored password and leaves it unchanged on blank input.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/6]{meta='title="src/admin/resources/products.rs"'}

[`password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.password)

### Password visibility [#revealable]

Call `revealable` after `password` for a button that shows and hides the typed text. A masked field has no `copyable` method.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/7]{meta='title="src/admin/resources/products.rs" preview="An empty Password input with a show-password button, on a new team member form."'}

[`revealable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.revealable)

### Current password verification [#current_password]

`Account::current_password` holds a string. Call `current_password` after `password` to check a nonempty submission against the signed-in user's hash. Add `required` to reject blanks. The limit is five guesses per minute.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/8]{meta='title="src/admin/resources/products.rs"'}

[`current_password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.current_password)

### Secrets [#secret]

`Secret`, from `halogen::form`, is text that a form takes and never shows back, such as a payment gateway's key. A text input over a `Secret` member is a password without a `password` call: it masks the typed text, the page never sends the value to the browser, and a blank input keeps the value that the form started from. The [activity log](../resources/activity-log.md#keep-a-secret-out) stores `[redacted]` in its place. An `Option<Secret>` holds no key until one is typed.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/payment-gateway-key]{meta='title="src/admin/pages/settings.rs"'}

`Secret::new` wraps a text, `expose` returns it to the code that needs it, such as the gateway's client, and `is_empty` tells whether it holds any. Its debug output is `Secret([redacted])`, and it has no `Display`, so a log line can't print it. Its JSON Schema is `{"type":"string","writeOnly":true}`, and an action's modal that `fill_with` fills leaves it out.

The input's JSON Schema keeps a `Secret` `writeOnly` wherever the input holds one: in an `Option`, a nested input, a `Json<Vec<_>>` of inputs, a map such as `BTreeMap<String, Secret>`, or a struct that derives `schemars::JsonSchema`. A member that no form field writes takes its schema from its `JsonSchema`, and `#[derive(Input)]` refuses one without it, so a store that finds its secrets by the schema, as the settings' store does, misses none.

A `Secret` belongs to an input: a schema page's data, an action's modal or a page store's. It serializes as its plain text, so whatever keeps it decides how to protect it. A model keeps a secret in an [`Encrypted`](https://laravel.com/rust/docs/0.x/encryption#encrypting-model-columns) column of Laravel for Rust, which the database stores encrypted, which never serializes and which the log redacts. That column takes no field, so a page's store or an action's handler writes it from a `Secret`, as [the settings' store](../pages/schema-pages.md#read-and-save-through-a-store) does.

A table's rows are what its list, the HTTP API and the MCP server read, so the row of a [table source](../tables/custom-data.md) holds no `Secret`, and `#[derive(Row)]` refuses one:

```text
a row is what the lists, the API and MCP read, so it holds no `Secret`: keep the secret in the store, out of its rows
```

[`Secret` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Secret.html)

## Numbers

Numeric columns select number entry automatically. Use the column's integer type for integer bounds and `f64` for decimal bounds. Decimals retain their text representation. Large integers can travel as text too.

### Numeric text [#numeric]

`ShippingInput::weight_kg` stays a `String`. `numeric` requests a numeric keyboard and checks that the entered text represents a number.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/9]{meta='title="src/admin/resources/products.rs"'}

[`numeric` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.numeric)

### Whole numbers [#integer]

`integer` sets a default increment of one and checks for a whole number. `AddressInput` uses a five-character string for the postal code so it can retain leading zeros.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/10]{meta='title="src/admin/resources/products.rs"'}

[`integer` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.integer)

### Minimum value [#min_value]

`min_value` accepts the boundary. The stock input allows zero units and rejects negative counts.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/11]{meta='title="src/admin/resources/products.rs"'}

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.min_value)

### Maximum value [#max_value]

Bound the dollar price between zero and 10,000 inclusive. The control and the server apply both bounds.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/12]{meta='title="src/admin/resources/products.rs"'}

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_value)

### Movement increment [#step]

`step` changes how far the browser moves the price per increment. Here it moves by a cent. Use a separate rule to enforce multiples.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/13]{meta='title="src/admin/resources/products.rs"'}

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.step)

### Required multiples [#multiple_of]

`multiple_of` checks the divisor on save. This product form accepts nonnegative stock in packs of six. The browser uses six as its increment unless `step` overrides it.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/14]{meta='title="src/admin/resources/products.rs"'}

[`multiple_of` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.multiple_of)

### Greater than another field [#gt]

`SaleInput` declares two `Decimal` members. The function adds the regular price input. Include the sale price input alongside it so `gt` can compare both values.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/15]{meta='title="src/admin/resources/products.rs"'}

[`gt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gt)

### At least another field [#gte]

Use `gte` when the regular price can equal the sale price.

[`gte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gte)

### Less than another field [#lt]

To attach the comparison to the sale price, use `lt` on that field. Include a regular price input in the same form. Equal prices fail.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/16]{meta='title="src/admin/resources/products.rs"'}

[`lt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lt)

### At most another field [#lte]

`lte` accepts equality as well as a lower sale price.

[`lte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lte)

## Look

Affixes help users read the value. The submitted input excludes the decorations. The text of one takes words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Leading text [#prefix]

`prefix` shows a hash before the order number.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/17]{meta='title="src/admin/resources/orders.rs" preview="A Number input with a # add-on before it, holding order 10263."'}

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix)

### Trailing text [#suffix]

`suffix` puts **units** after the stock count.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/18]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 with a units add-on after it, for the Aria Wireless Headphones."'}

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix)

### Leading icon [#prefix_icon]

Import `halogen::Icon` for `Icon::Mail`. It sits before the email address and after any prefix text.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/19]{meta='title="src/admin/resources/customers.rs" preview="An Email input with an envelope icon before ethan.carter@example.com inside its box."'}

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`Icon::Globe` sits after the country and before any suffix text.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/20]{meta='title="src/admin/resources/customers.rs" preview="A Country input holding United States with a globe icon at the end of its box."'}

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_icon)

### Copy button [#copyable]

`copyable` adds a clipboard button to the telephone input. It copies the current phone number.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/21]{meta='title="src/admin/resources/customers.rs"'}

[`copyable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.copyable)

## Actions in the box

[Form actions](form-actions.md) can read or change unsaved values. The user saves those changes with the form.

### Leading server action [#prefix_action]

Pass a `FormAction` type to `prefix_action` for a server button at the start of the box.

[`prefix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_action)

### Trailing server action [#suffix_action]

`NormalizeSku` implements `FormAction<Product>`. Its `authorize` allows admins. Its `handle` uppercases the SKU in `FormState<Product>` and returns `ActionResult::none()`. The `form` function places the button after the SKU.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/22]{meta='title="src/admin/resources/products.rs"'}

[`suffix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_action)

### Leading browser action [#prefix_client_action]

`prefix_client_action` takes a `ClientAction` and runs it in the browser. The save still checks any resulting value.

[`prefix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_client_action)

### Trailing browser action [#suffix_client_action]

Import `ClientAction` from `halogen::action`. Place this slug input alongside `Product::name`. **Generate from name** uses `Derive::Slug` when the user presses the wand button.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/23]{meta='title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones with a wand button inside its box that fills it from the name."'}

[`suffix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_client_action)

## Typing

Choose a format, mask or keyboard hint according to the input. The server still decides what the field accepts.

### Locale-aware currency [#money]

`money("USD")` displays the price using the request's formatting locale and submits the amount. The currency code must contain three ASCII letters or boot fails. An unreadable amount fails validation.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/24]{meta='title="src/admin/resources/products.rs" preview="A Price input showing $249.00 as US dollars for the Aria Wireless Headphones."'}

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.money)

### Input masks [#mask]

For fixed separators, import `Money` from `halogen::form`. This mask groups thousands with commas and uses a dot before two decimal places.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/25]{meta='title="src/admin/resources/products.rs"'}

For text, `Pattern` uses `9` for a digit, `a` for a letter and `*` for either. The server requires a complete match.

[`mask` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.mask)

### Suggested text [#datalist]

`datalist` suggests three countries while accepting others. To limit the user to declared choices, use a [select](select.md).

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/26]{meta='title="src/admin/resources/customers.rs"'}

[`datalist` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.datalist)

### Touch-keyboard capitalization [#autocapitalize]

`Autocapitalize::Words` asks a touch keyboard to capitalize each word of the customer name. Other choices are `Sentences`, `Characters` and `None`. The server doesn't change the case.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/27]{meta='title="src/admin/resources/customers.rs"'}

[`autocapitalize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocapitalize)

### Browser autofill [#autocomplete]

`Autocomplete::CountryName` tells the browser which saved value to offer. Use `Autocomplete::Off` to request no autofill. Password fields normally request `new-password`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/28]{meta='title="src/admin/resources/customers.rs"'}

[`autocomplete` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocomplete)

## Cleaning the value

The server removes specified characters and then trims text before validation. See [Form values and their lifecycle](form-state.md).

### Whitespace removal [#trim]

`trim` removes spaces around the customer's name. Whitespace alone becomes `None` on a nullable text field. Passwords keep spaces.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/29]{meta='title="src/admin/resources/customers.rs"'}

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.trim)

### Preserved whitespace [#without_trim]

`GiftInput` preserves surrounding spaces in the engraving even when the panel trims by default.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/30]{meta='title="src/admin/resources/products.rs"'}

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_trim)

### Character removal [#strip_characters]

Strip parentheses, dashes and spaces before checking the phone number. Repeat `strip_characters` to add more characters.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/31]{meta='title="src/admin/resources/customers.rs"'}

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.strip_characters)

## Filling from other fields

The browser follows the source until the user edits the destination. See [Transform values](transforming-values.md) for save-time conversions.

### Derived text [#derive_from]

Add this slug field alongside the product name. `Derive::Slug` generates a suggestion that must pass the required and unique checks. Other transformations include `Copy`, `Lowercase`, `Uppercase` and `Trim`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/32]{meta='title="src/admin/resources/products.rs"'}

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from)

### Text from a template [#derive_from_template]

`ListingInput` declares the name, brand and title. Add inputs for both sources beside this title field. The tuple puts brand first, followed by a space and the name.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/33]{meta='title="src/admin/resources/products.rs"'}

Each `{}` consumes one source. Use `{{` and `}}` for literal braces. A mismatched count stops boot.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from_template)

## Defaults

Defaults fill Create and supply missing writable values on submit. Edit starts with the stored value.

### Initial value [#default]

This customer form starts the country at **United States**. The user can replace it.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/34]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### Initial value from the user [#default_with]

`default_with` receives `&User`. The order notes start with **Taken by** followed by the team member's name. An incompatible return value causes a server error.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/35]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Testing

This [test](../testing/forms.md) creates a customer as staff with spaces around the name. It checks the Edit redirect and uses `assert_database_has` to look for the trimmed name.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/text_input.rs#forms/text-input/36]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
