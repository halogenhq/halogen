---
title: TextInput
description: TextInput edits one line of text, a number, an address, a password or a secret, with affixes, masks and actions in its box.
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

`TextInput` is a field that edits one line: text, a number, an IP address, a password or a [secret](#secret).

## Usage

`CustomerResource::form` returns four inputs. The name and the country are required and have length limits. The email address is required and unique among customers. The phone is optional, takes 32 characters at most and has a copy button. The table makes the customer's name searchable.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with name, email, phone and country inputs, filled in for Ethan Carter."'}

**Binds to:** a `String`, signed or unsigned integer, `f32`, `f64`, `Decimal`, `IpAddr`, `Ipv4Addr` or `Ipv6Addr` column, or an `Option` of one. It also binds to a `PasswordHash` column, which it masks, and to a [`Secret`](#secret) member. The column chooses the control: a number column asks for a number, and an IP address column requires an address of its own kind.

**Compiles only on:** a column that the option fits. The text options, such as `email`, `tel`, `url`, `password`, `datalist` and `max_length`, need a text column. The number options, such as `min_value`, `step`, `multiple_of`, `gt` and `money`, need a number column. `revealable` and `current_password` compile only after `password`, and `copyable` only before it. The compiler rejects `min_value(1)` on `Customer::name`, which holds a string.

<details>
<summary>Compiler rejection</summary>

::include[../../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = help: the trait `halogen::Numeric` is not implemented for `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email addresses](#email) | `email` | None | Requires an email address and asks the browser for one. |
| [Telephone numbers](#tel) | `tel` | None | Requires a phone number and shows a telephone keypad. |
| [Web addresses](#url) | `url` | None | Requires an `http` or `https` URL. |
| [Password entry](#password) | `password` | None | Masks the input and never fills it with the stored value. |
| [Password visibility](#revealable) | `revealable` | None | Adds a button that shows and hides the typed password. |
| [Current password verification](#current_password) | `current_password` | None | Checks a filled value against the saving user's password. |
| [Secrets](#secret) | A `Secret` member | None | Masks a key that no page shows back. |
| [Numeric text](#numeric) | `numeric` | None | Requires text that reads as a number. |
| [Whole numbers](#integer) | `integer` | None | Requires a whole number. |
| [Minimum value](#min_value) | `min_value` | The column's number type | Sets an inclusive lower bound. |
| [Maximum value](#max_value) | `max_value` | The column's number type | Sets an inclusive upper bound. |
| [Movement increment](#step) | `step` | The column's number type | Sets how far the Up and Down keys move the value. |
| [Required multiples](#multiple_of) | `multiple_of` | The column's number type | Requires a multiple of the divisor. |
| [Greater than another field](#gt) | `gt` | A number column | Requires a greater number than that field's. |
| [At least another field](#gte) | `gte` | A number column | Requires an equal or greater number. |
| [Less than another field](#lt) | `lt` | A number column | Requires a smaller number than that field's. |
| [At most another field](#lte) | `lte` | A number column | Requires an equal or smaller number. |
| [Leading text](#prefix) | `prefix` | `impl Into<Label>` | Shows text before the input. |
| [Trailing text](#suffix) | `suffix` | `impl Into<Label>` | Shows text after the input. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Shows an icon before the value. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Shows an icon after the value. |
| [Copy button](#copyable) | `copyable` | None | Adds a button that copies the value. |
| [Leading server action](#prefix_action) | `prefix_action::<A>` | A `FormAction` type | Places a form action at the start of the box. |
| [Trailing server action](#suffix_action) | `suffix_action::<A>` | A `FormAction` type | Places a form action at the end of the box. |
| [Leading browser action](#prefix_client_action) | `prefix_client_action` | `ClientAction` | Places a browser action at the start of the box. |
| [Trailing browser action](#suffix_client_action) | `suffix_client_action` | `ClientAction` | Places a browser action at the end of the box. |
| [Locale-aware currency](#money) | `money` | `&str`, an ISO 4217 code | Reads and shows an amount in the request's formatting locale. |
| [Input masks](#mask) | `mask` | `Money` or `Pattern` | Writes what is typed through fixed separators or a fixed shape. |
| [Suggested text](#datalist) | `datalist` | Texts | Suggests values and accepts others. |
| [Touch-keyboard capitalization](#autocapitalize) | `autocapitalize` | `Autocapitalize` | Asks a touch keyboard to capitalize. |
| [Browser autofill](#autocomplete) | `autocomplete` | `Autocomplete` | Names what the browser may fill in. |
| [Whitespace removal](#trim) | `trim` | None | Trims the text whatever the panel's form defaults say. |
| [Preserved whitespace](#without_trim) | `without_trim` | None | Keeps the whitespace around the text. |
| [Character removal](#strip_characters) | `strip_characters` | Texts | Removes characters before validation. |
| [Derived text](#derive_from) | `derive_from` | A text column and a `Derive` | Fills the text from another field. |
| [Text from a template](#derive_from_template) | `derive_from_template` | Columns and a template | Fills the text from several fields. |
| [Initial value](#default) | `default` | A value of the column | Starts the Create page with a value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Works the Create page's value out for the user. |

[Field basics](field-basics.md) covers the options that every field shares, such as `label`, `helper_text` and `required`. [Validation rules](validation-rules.md#text-rules) lists the text rules, such as `max_length`, `regex` and `uuid`, with their messages.

## Kinds of input

The column chooses numeric or text entry. These options ask the browser for a keyboard and add a server rule for one kind of text. Each needs a text column.

### Email addresses [#email]

`TextInput::email` asks the browser for an email address and checks its syntax on the server. This customer field is also required and unique.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

[`email` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.email)

### Telephone numbers [#tel]

`tel` shows a telephone keypad and checks the number's shape with Filament's pattern. It takes leading plus signs, up to four digits that parentheses may enclose, then digits, spaces, dots, slashes and dashes. This field also takes 32 characters at most.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/4]{meta='title="src/admin/resources/customers.rs"'}

[`tel` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.tel)

### Web addresses [#url]

`url` shows a keyboard for an address and requires an `http` or `https` URL. `SupplierInput` derives `halogen::Input` and the serde traits. Its website is optional, so the rule checks a filled one, and the form limits it to 255 characters.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/5]{meta='title="src/admin/resources/products.rs"'}

[`url` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.url)

### Password entry [#password]

`password` masks the input and never fills it with the stored value. A blank password isn't written, so leaving it empty on the Edit page keeps the current one. A form without a record starts it from its `default`. A password keeps the whitespace around it, and stays out of the form's [drafts](drafts-and-autosave.md). The browser offers a new password unless `autocomplete` names another token.

The `TeamMember` input requires the password on Create, with 12 characters at least, and lets the user reveal it.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/6]{meta='title="src/admin/resources/products.rs"'}

A `PasswordHash` column is masked without `password`: the form sends the plaintext, and the column's setter hashes it. Call `password` on it too before `revealable` or `current_password`.

[`password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.password)

### Password visibility [#revealable]

`revealable` adds a button that shows and hides the typed password. It compiles only after `password`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/7]{meta='title="src/admin/resources/products.rs" preview="An empty Password input with a show-password button, on a new team member form."'}

[`revealable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.revealable)

### Current password verification [#current_password]

`current_password`, after `password`, checks a filled value against the hash of the user who saves the form. The check runs once the rest of the input is valid, and the browser offers the saved password. A wrong one fails with **The password is incorrect.**

Each check spends one of the user's five guesses a minute, which the panel's password change shares, and one past them answers `429`. A Precognition request spends none. A resource's form, a schema page and a record page check the field, and an action's modal doesn't. A blank value isn't checked, so add `required` to refuse one.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/8]{meta='title="src/admin/resources/products.rs"'}

[`current_password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.current_password)

### Secrets [#secret]

`Secret`, from `halogen::form`, is text that a form takes and never shows back, such as a payment gateway's key. A text input over a `Secret` member is a password without a `password` call. It masks the typed text, the page never sends the value to the browser, and a blank input keeps the value that the form started from. The [activity log](../../resources/activity-log.md#keep-a-secret-out) stores `[redacted]` in its place. An `Option<Secret>` holds no key until one is typed.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/payment-gateway-key]{meta='title="src/admin/pages/settings.rs"'}

`Secret::new` wraps a text, and `expose` returns it to the code that needs it, such as the gateway's client. `is_empty` tells whether it holds any. Its debug output is `Secret([redacted])`, and it has no `Display`, so a log line can't print it. Its JSON Schema is `{"type":"string","writeOnly":true}`, and an action's modal that `fill_with` fills leaves it out.

The input's JSON Schema keeps a `Secret` `writeOnly` wherever the input holds one. That covers an `Option`, a nested input, a `Json<Vec<_>>` of inputs, a map such as `BTreeMap<String, Secret>`, and a struct that derives `schemars::JsonSchema`. A member that no form field writes takes its schema from its `JsonSchema`, and `#[derive(Input)]` refuses one without it. A store that finds its secrets by the schema, as the settings' store does, misses none.

A `Secret` belongs to an input: a schema page's data, an action's modal or a page store's. It serializes as its plain text, so whatever keeps it decides how to protect it. A model keeps a secret in an [`Encrypted`](https://laravel.com/rust/docs/0.x/encryption#encrypting-model-columns) column of Laravel Rust. The database stores that column encrypted, it never serializes, and the log redacts it. It takes no field, so a page's store or an action's handler writes it from a `Secret`, as [the settings' store](../../panels/pages.md#read-and-save-through-a-store) does.

A table's rows are what its list, the HTTP API and the MCP server read. The row of a [table source](../../tables/custom-data.md) holds no `Secret`, and `#[derive(Row)]` refuses one:

```text
a row is what the lists, the API and MCP read, so it holds no `Secret`: keep the secret in the store, out of its rows
```

[`Secret` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Secret.html)

## Numbers

A number column asks for a number with no option: a whole one on an integer column, and any on an `f32`, `f64` or `Decimal` column. A `Decimal` stays text that reads as a number, so that no float rounds its digits. An integer past what a JavaScript number holds exactly, 2^53 - 1 either way, travels as its text both ways. A value outside the column's type, such as a negative number in an unsigned column, fails validation.

An empty number input sends `null`. A number column that isn't an `Option` is therefore required, unless the field has a `default`.

Bounds and steps take the column's own number type: `min_value(0)` on an `i32` column, `min_value(0.0)` on an `f64` one, and an `f64` on a `Decimal` column.

### Numeric text [#numeric]

`numeric` requires text that reads as a number and shows a keyboard for one. A number column does it without the call. `ShippingInput::weight_kg` stays a `String`, which keeps the number as the user typed it.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/9]{meta='title="src/admin/resources/products.rs"'}

[`numeric` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.numeric)

### Whole numbers [#integer]

`integer` requires a whole number, and the input then steps by one. An integer column does it without the call. `AddressInput::postal_code` is a `String` of exactly five characters, which keeps a code's leading zeros.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/10]{meta='title="src/admin/resources/products.rs"'}

[`integer` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.integer)

### Minimum value [#min_value]

`min_value` sets an inclusive lower bound, which the control and the server both apply. The stock takes zero units and refuses a negative count.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/11]{meta='title="src/admin/resources/products.rs"'}

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.min_value)

### Maximum value [#max_value]

`max_value` sets an inclusive upper bound. The price takes zero to 10,000 dollars.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/12]{meta='title="src/admin/resources/products.rs"'}

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_value)

### Movement increment [#step]

`step` sets how far the Up and Down keys move the value, here a cent. Only the browser applies it, and `multiple_of` checks multiples on the server.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/13]{meta='title="src/admin/resources/products.rs"'}

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.step)

### Required multiples [#multiple_of]

`multiple_of` requires a multiple of the divisor on the server. The control steps by the divisor too, unless `step` sets another increment. This stock takes zero or more units in packs of six.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/14]{meta='title="src/admin/resources/products.rs"'}

[`multiple_of` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.multiple_of)

### Greater than another field [#gt]

`gt` requires a number greater than another field's, whose input the same form holds. Both columns must be numbers, or the call doesn't compile. `SaleInput` declares two `Decimal` members, and its regular price must exceed the sale price. Add the sale price's input beside this one.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/15]{meta='title="src/admin/resources/products.rs"'}

[`gt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gt)

### At least another field [#gte]

`gte` accepts an equal number too. Use it when the regular price may equal the sale price.

[`gte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gte)

### Less than another field [#lt]

`lt` puts the comparison on the sale price instead, which must stay below the regular price. Equal prices fail. Add the regular price's input to the same form.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/16]{meta='title="src/admin/resources/products.rs"'}

[`lt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lt)

### At most another field [#lte]

`lte` accepts an equal sale price too.

[`lte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lte)

## Look

Affixes and icons decorate the box and stay out of the submitted value. The text of an affix takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Leading text [#prefix]

`prefix` shows `#` before the order number.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/17]{meta='title="src/admin/resources/orders.rs" preview="A Number input with a # add-on before it, holding order 10263."'}

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix)

### Trailing text [#suffix]

`suffix` shows **units** after the stock count.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/18]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 with a units add-on after it, for the Aria Wireless Headphones."'}

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix)

### Leading icon [#prefix_icon]

`prefix_icon` draws an icon before the value, after any prefix text. Import `halogen::Icon` for `Icon::Mail`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/19]{meta='title="src/admin/resources/customers.rs" preview="An Email input with an envelope icon before ethan.carter@example.com inside its box."'}

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`suffix_icon` draws an icon after the value, before any suffix text, here `Icon::Globe` after the country.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/20]{meta='title="src/admin/resources/customers.rs" preview="A Country input holding United States with a globe icon at the end of its box."'}

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_icon)

### Copy button [#copyable]

`copyable` adds a button that copies the phone number to the clipboard. An input after `password` has no `copyable`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/21]{meta='title="src/admin/resources/customers.rs"'}

[`copyable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.copyable)

## Actions in the box

An action in the box works on the form's unsaved values, and the user saves what it changes with the form. A [form action](form-actions.md) runs on the server, authorized by its type. A `ClientAction` runs in the browser, with no request.

### Leading server action [#prefix_action]

`prefix_action::<A>()` places the form action `A` at the start of the box. It shows while the field does.

[`prefix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_action)

### Trailing server action [#suffix_action]

`suffix_action::<A>()` places the form action at the end of the box. `NormalizeSku` implements `FormAction<Product>`. Its `authorize` lets admins run it. Its `handle` writes the SKU in capitals in the `FormState<Product>` and returns `ActionResult::none()`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/22]{meta='title="src/admin/resources/products.rs"'}

[`suffix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_action)

### Leading browser action [#prefix_client_action]

`prefix_client_action` places a `ClientAction` at the start of the box. `ClientAction::set` fills a text field from another as a `Derive` turns it, and `ClientAction::copy` copies a field's value to the clipboard. The save validates a value that it sets as any other.

[`prefix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_client_action)

### Trailing browser action [#suffix_client_action]

`suffix_client_action` places it at the end of the box. Import `ClientAction` from `halogen::action`. **Generate from name** fills the slug from `Product::name` with `Derive::Slug` when the user presses the wand button, so place the slug input beside the name's.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/23]{meta='title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones with a wand button inside its box that fills it from the name."'}

[`suffix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_client_action)

## Typing

These options help the user type. The server's rules still decide what the field accepts.

### Locale-aware currency [#money]

`money("USD")` reads the amount in the request's formatting locale, with its decimal and grouping separators. It groups the amount once the input loses focus, shows the currency's symbol where the locale writes it, and submits the number. It needs a number column. A code that isn't three ASCII letters panics, so the panel fails to boot. Text that the locale can't read fails validation and never becomes zero.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/24]{meta='title="src/admin/resources/products.rs" preview="A Price input showing $249.00 as US dollars for the Aria Wireless Headphones."'}

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.money)

### Input masks [#mask]

`mask` writes what is typed through a mask. `Money`, from `halogen::form`, groups a number column's amount with fixed separators whatever the locale, and the form keeps the number. This one groups thousands with commas and puts two decimal places after a dot.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/25]{meta='title="src/admin/resources/products.rs"'}

`Pattern::new("99-999-aa")` gives a text column a fixed shape. `9` stands for a digit, `a` for a letter and `*` for either, and any other character stands for itself. The server requires a complete match. `Money` on a text column or `Pattern` on a number column doesn't compile.

[`mask` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.mask)

### Suggested text [#datalist]

`datalist` suggests three countries as the user types and accepts any other. To keep the user to declared choices, use a [select](select.md).

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/26]{meta='title="src/admin/resources/customers.rs"'}

[`datalist` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.datalist)

### Touch-keyboard capitalization [#autocapitalize]

`Autocapitalize::Words` asks a touch keyboard to capitalize each word of the customer's name. The other choices are `Sentences`, `Characters` and `None`. The server doesn't change the case.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/27]{meta='title="src/admin/resources/customers.rs"'}

[`autocapitalize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocapitalize)

### Browser autofill [#autocomplete]

`Autocomplete::CountryName` tells the browser which saved value it may fill in. `Autocomplete::Off` asks for no autofill. A password asks for `new-password` unless it names another token, and `current_password` asks for `current-password`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/28]{meta='title="src/admin/resources/customers.rs"'}

[`autocomplete` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocomplete)

## Cleaning the value

The server cleans the text before the form validates it. It removes the characters that `strip_characters` names, then trims. [Form values and their lifecycle](form-state.md) separates cleaning, binding and persistence.

### Whitespace removal [#trim]

A text field trims the whitespace around its text unless told otherwise. `trim` keeps that on when the panel's [form defaults](field-basics.md#the-panels-form-defaults) say `without_trim`. Whitespace alone becomes `None` on an `Option<String>` column, and a password keeps its spaces.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/29]{meta='title="src/admin/resources/customers.rs"'}

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.trim)

### Preserved whitespace [#without_trim]

`without_trim` keeps the whitespace around this field's text, whatever the panel's form defaults say. `GiftInput` keeps the engraving's spaces as the customer typed them.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/30]{meta='title="src/admin/resources/products.rs"'}

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_trim)

### Character removal [#strip_characters]

`strip_characters` removes every occurrence of each text before trimming and validation. This phone field drops parentheses, dashes and spaces before the `tel` rule checks it. Each call adds to the earlier ones.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/31]{meta='title="src/admin/resources/customers.rs"'}

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.strip_characters)

## Filling from other fields

The browser fills a derived field as the user types into its sources, until the user edits it. A field whose value differs from the one it would derive when the page opens, such as a slug edited before, starts as edited. The server validates the derived value as any other. [Transform values on the way in and out](transforming-values.md) covers conversions on save.

### Derived text [#derive_from]

`derive_from` fills the slug from the product's name with `Derive::Slug`, which writes `hello-world` for "Hello, World!". The other transforms are `Copy`, `Lowercase`, `Uppercase` and `Trim`. The source must be a text column whose input the same form holds. The derived slug still passes `required` and `unique`.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/32]{meta='title="src/admin/resources/products.rs"'}

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from)

### Text from a template [#derive_from_template]

`derive_from_template` fills the field from a template. Each `{}` takes the next column's value, an empty text for `null`, and `{{` and `}}` write a brace. `ListingInput` declares the name, the brand and the title, and the title takes the brand, a space and the name. Add inputs for both sources beside the title.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/33]{meta='title="src/admin/resources/products.rs"'}

A template whose `{}` don't match the columns one for one panics, so the panel fails to boot.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from_template)

## Defaults

A default fills the Create page, and a create writes it when the request leaves a writable field out. The Edit page shows the stored value.

### Initial value [#default]

`default` takes text for a text column, and the column's own number type for a number column, such as `5` on an `i32` column. Another type doesn't compile. This customer form starts the country at **United States**, which the user can replace.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/34]{meta='title="src/admin/resources/customers.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes a closure over the user who opens the Create page, and returns what `default` takes for the column. The order's notes start with **Taken by** and the team member's name.

::include[../../../rust/examples/shop/docs/forms-fields/src/text_input.rs#forms/text-input/35]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Testing

This [test](../testing/forms.md) creates a customer as a staff member, with spaces around the name. It checks that the store redirects to the Edit page, and `assert_database_has` finds the trimmed name.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/text_input.rs#forms/text-input/36]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
