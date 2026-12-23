---
title: Text Input
description: Collect one line of text, check a password or let your team enter a price or quantity.
type: reference
related:
  - forms/textarea
  - forms/one-time-code-input
  - forms/validation
  - forms/form-actions
filament: TextInput
api:
  rust: halogen::form::TextInput
  go: halogenhq.dev/halogen/form.TextInput
---

## Introduction

A text input lets your team enter one line of text or a number. :rust[Pass the column you want to edit to `TextInput::new`:]:go[Pass a pointer to the field you want to edit to `form.NewTextInput`:]:php[Pass the column you want to edit to `TextInput::make`:]

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="A Name input holding Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/1]{meta='title="app/Admin/CustomerResource.php"'}

For several lines of text, use a [textarea](textarea.md). For a verification code, use a [one-time code input](one-time-code-input.md).

Like every field, a text input has methods for its [label, help and required mark](fields.md). You may also [limit its length or check its format](validation.md).

## Asking for an email address, phone number or URL

The :rust[`email`]:go[`Email`]:php[`email`] method asks the browser for an email address and checks the address on the server. Here the shop also checks that another customer hasn't taken it:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/3]{meta='title="app/Admin/CustomerResource.php"'}

For a phone number, use :rust[`tel`]:go[`Tel`]:php[`tel`]. This asks for a phone keypad on a touch screen and checks which characters the number has. To choose the country, check the whole number and save it in one format, use a [phone input](phone-input.md) instead:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/4]{meta='title="app/Admin/CustomerResource.php"'}

For a web address, :rust[`url`]:go[`URL`]:php[`url`] asks for a URL keyboard and accepts addresses starting with `http://` or `https://`:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/5]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/5]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/5]{meta='title="app/Admin/SupplierResource.php"'}

## Entering numbers

Halogen checks the column's type for you. An integer column takes whole numbers. A decimal column keeps the digits as text so a floating-point conversion doesn't round them.

A number column that can't hold `null` needs a value. Halogen marks it as required unless you give it a default.

If you store the value as text, you may still require a number using :rust[`numeric`]:go[`Numeric`]:php[`numeric`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/9]{meta='title="src/admin/resources/shipping.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/9]{meta='title="admin/shipping.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/9]{meta='title="app/Admin/ShipmentResource.php"'}

Use :rust[`integer`]:go[`Integer`]:php[`integer`] when the text must represent a whole number. For example, a postal code stored as text can keep its leading zeros:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/10]{meta='title="src/admin/resources/addresses.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/10]{meta='title="admin/addresses.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/10]{meta='title="app/Admin/AddressResource.php"'}

### Setting a minimum and maximum

Use :rust[`min_value`]:go[`MinValue`]:php[`minValue`] to keep stock from falling below zero:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/11]{meta='title="app/Admin/ProductResource.php"'}

You may also set an upper limit using :rust[`max_value`]:go[`MaxValue`]:php[`maxValue`]. Both limits are included, so this price may be zero or exactly 10,000:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/12]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/12]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Use the column's number type for the bounds and step. For a `Decimal`, pass an `f64`. If you try to set a numeric minimum on a name, the compiler tells you why it can't apply:

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
```
:::

:::go
Halogen rejects `MinValue`, `MaxValue` and `Step` on a text column when the panel starts. To bound the length of a name, use `MinLength` and `MaxLength`.
:::

:::php
`minValue`, `maxValue`, `step` and `multipleOf` need a number. On a text column, call `numeric` too, or the panel won't start. To bound the length of a name, use `minLength` and `maxLength`.
:::

### Changing the step

On an integer column, the up and down arrows change the value by one. If you receive stock in boxes of six, you may change the increment using :rust[`step`]:go[`Step`]:php[`step`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/13]{meta='title="app/Admin/ProductResource.php"'}

The step only affects the browser. If your team must also enter a multiple of six, use :rust[`multiple_of`]:go[`MultipleOf`]:php[`multipleOf`]. The server checks the quantity, and the arrows use that interval unless you set a different step:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/14]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/14]{meta='title="app/Admin/ProductResource.php"'}

### Comparing two numbers

You may require a product's regular price to exceed its sale price using :rust[`gt`]:go[`GT`]:php[`gt`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/15]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/15]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/15]{meta='title="app/Admin/ProductResource.php"'}

To put the error on the sale price instead, use :rust[`lt`]:go[`LT`]:php[`lt`] on that field:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/16]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/16]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/16]{meta='title="app/Admin/ProductResource.php"'}

If the two prices may be equal, use :rust[`gte`]:go[`GTE`]:php[`gte`] for "at least" or :rust[`lte`]:go[`LTE`]:php[`lte`] for "at most":

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/inclusive]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/inclusive]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/inclusive]{meta='title="app/Admin/ProductResource.php"'}

## Entering money

The :rust[`money`]:go[`Money`]:php[`money`] method takes a three-letter ISO 4217 currency code such as `USD`. Halogen reads the amount using the user's number format. When the user leaves the input, it groups the digits and shows the currency symbol:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/24]{meta='title="src/admin/resources/products.rs" preview="A Price input showing $249.00."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/24]{meta='title="app/Admin/ProductResource.php"'}

The server receives the amount without the currency symbol. If the amount can't be read, the field shows an error.

### Using fixed separators

If everyone enters amounts in the same format, :rust[pass a money mask to `mask`]:go[pass a money mask to `Mask`]:php[use `moneyMask`]. You may choose the thousands separator, decimal separator and number of fractional digits. When the user leaves the input, this example groups thousands with commas and shows no fractional digits:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/25]{meta='title="src/admin/resources/quotes.rs" preview="An Amount input showing 1,250,000 with VND after it."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/25]{meta='title="admin/quotes.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/25]{meta='title="app/Admin/QuoteResource.php"'}

The precision only changes how the amount looks. Here the integer column makes the server refuse a fraction.

:::rust
Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.
:::

:::go
Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.
:::

## Entering text in a fixed pattern

You may also use :rust[`mask`]:go[`Mask`]:php[`mask`] to help your team enter a product code. :rust[Pass the pattern to `Pattern::new`.]:go[Set the `Pattern` field of `schema.Mask`.]:php[Pass the pattern as text.]

In a pattern, `9` stands for a digit, `a` for an English letter and `*` for either. The input fills in the other characters for you:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/pattern]{meta='title="src/admin/resources/products.rs" preview="A SKU input showing AUD-1001 with a hyphen after the three letters."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/pattern]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/pattern]{meta='title="app/Admin/ProductResource.php"'}

For example, typing `AUD1001` fills the field with `AUD-1001`. The server checks the entire pattern, including the hyphen.

## Asking for a password

The :rust[`password`]:go[`Password`]:php[`password`] method hides the characters as the user types. When editing a record, the field starts empty. Leaving it blank keeps the saved password:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/6]{meta='title="src/admin/pages/team.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/6]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/6]{meta='title="app/Admin/UserResource.php"'}

:rust[Masking a password doesn't hash an ordinary string. A `PasswordHash` column hashes the password for you.]:go[The `Password` method only masks the input. Hash the password before storing it.]:php[Cast the column to `hashed` in your model so Laravel hashes the password. The panel won't start if the column would keep it as the user typed it.]

You may let the user check what they typed with the :rust[`revealable`]:go[`Revealable`]:php[`revealable`] method after :rust[`password`]:go[`Password`]:php[`password`]. A second click hides the password again:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/7]{meta='title="src/admin/pages/team.rs" preview="An empty Password input with a button to show the password."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/7]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/7]{meta='title="app/Admin/UserResource.php"'}

### Checking the current password

Before changing an email address, you may ask for the signed-in user's password. The :rust[`current_password`]:go[`CurrentPassword`]:php[`currentPassword`] method checks a supplied password against that user's hash. It also needs :rust[`password`]:go[`Password`]:php[`password`] first. Use :rust[`required`]:go[`Required`]:php[`required`] as well so the user can't leave it blank:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/8]{meta='title="src/admin/pages/account.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/8]{meta='title="admin/account.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/8]{meta='title="app/Admin/UserResource.php"'}

## Keeping a secret [#secret]

:rust[For a setting such as a payment gateway key, you may use `Secret`. Halogen masks the field and its entry in the activity log.]:go[For a setting such as a payment gateway key, you may use `form.Secret`. Halogen masks the field and its entry in the activity log.]:php[For a setting such as a payment gateway key, you may use the `password` method, which masks the field.] The form never sends the saved key back to the browser, and leaving the field blank keeps that key:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/payment-gateway-key]{meta='title="src/admin/pages/settings.rs" preview="An empty Payment gateway key input with a reminder that leaving it blank keeps the current key."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/payment-gateway-key]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/payment-gateway-key]{meta='title="app/Admin/SettingsPage.php"'}

:rust[Use `Secret::new` to wrap a value and `is_empty` to check whether it contains any text. Call `expose` only where you need the original text, such as when configuring the gateway:]:go[Use `form.NewSecret` to wrap a value and `IsZero` to check whether it contains any text. Call `Expose` only where you need the original text, such as when configuring the gateway:]:php[Cast the column to `encrypted` in your model so Laravel encrypts the key before storing it. The panel won't start without this cast. List the column in `$hidden` too, to keep the key out of the model's JSON:]

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/secret]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/secret]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/Models/GatewaySettings.php#forms/text-input/secret]{meta='title="app/Models/GatewaySettings.php"'}

:rust[A secret serializes as plain text. If you write your own settings store, encrypt the value when you store it.]:go[A secret serializes as plain text. If you write your own settings store, encrypt the value when you store it.]:php[Reading the property in your own code returns the original text.]

## Adding text or an icon beside the input

To show text before the value, use :rust[`prefix`]:go[`Prefix`]:php[`prefix`]. For example, your team sees `#10263` but the order number stays `10263`:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/17]{meta='title="src/admin/resources/orders.rs" preview="A Number input holding 10263 with a # before it."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/17]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/17]{meta='title="app/Admin/OrderResource.php"'}

For a unit after the value, use :rust[`suffix`]:go[`Suffix`]:php[`suffix`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/18]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 followed by units."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/18]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/18]{meta='title="app/Admin/ProductResource.php"'}

You may put an icon before the value using :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/19]{meta='title="src/admin/resources/customers.rs" preview="An envelope before ethan.carter@example.com in the Email input."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/19]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/19]{meta='title="app/Admin/CustomerResource.php"'}

To put the icon at the other end, use :rust[`suffix_icon`]:go[`SuffixIcon`]:php[`suffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/20]{meta='title="src/admin/resources/customers.rs" preview="A Country input with a globe after United States."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/20]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/20]{meta='title="app/Admin/CustomerResource.php"'}

## Copying the value

You may let your team copy a phone number to the clipboard using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]. The copy button shows once the input holds a value:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/21]{meta='title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142 with a copy button."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/21]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/21]{meta='title="app/Admin/CustomerResource.php"'}

For a button that changes the value, see [form actions](form-actions.md).

## Suggesting values

If most customers live in a few countries, you may offer those countries using :rust[`datalist`]:go[`Datalist`]:php[`datalist`]. The browser suggests matches as your team types:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/26]{meta='title="src/admin/resources/customers.rs" preview="An empty Country input with United States, Canada and Mexico available as browser suggestions."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/26]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/26]{meta='title="app/Admin/CustomerResource.php"'}

Your team may still type another country. To accept only the choices you offer, use a [select](select.md).

### Capitalization and autofill

You may ask a touch keyboard to capitalize the first letter of each word using :rust[`autocapitalize`]:go[`Autocapitalize`]:php[`autocapitalize`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/27]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/27]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/27]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`autocomplete`]:go[`Autocomplete`]:php[`autocomplete`] method tells the browser which saved value to offer. For example, you may ask for a country's name:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/28]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/28]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/28]{meta='title="app/Admin/CustomerResource.php"'}

Both settings are suggestions to the browser. They don't change how Halogen validates the value.

## Cleaning text before validation

By default, Halogen trims spaces from both ends of the text. A password keeps them. If you turn this off [across the panel](fields.md#setting-panel-defaults), you may turn it back on for one input using :rust[`trim`]:go[`Trim`]:php[`trim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/29]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/29]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/29]{meta='title="app/Admin/CustomerResource.php"'}

If the spaces matter, as they might on an engraving, use :rust[`without_trim`]:go[`WithoutTrim`]:php[`withoutTrim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/30]{meta='title="src/admin/resources/gifts.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/30]{meta='title="admin/gifts.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/30]{meta='title="app/Admin/GiftResource.php"'}

You may remove characters anywhere in the text using :rust[`strip_characters`]:go[`StripCharacters`]:php[`stripCharacters`]. Halogen removes them before trimming and validating the value:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/31]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/31]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/31]{meta='title="app/Admin/CustomerResource.php"'}

## Filling one field from another

You may use :rust[`derive_from`]:go[`DeriveFrom`]:php[`deriveFrom`] to fill a product's slug as your team types its name:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/32]{meta='title="src/admin/resources/products.rs" preview="A Name of Aria Wireless Headphones and the matching Slug aria-wireless-headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/32]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/32]{meta='title="app/Admin/ProductResource.php"'}

The browser stops updating the slug as soon as someone edits it. If the saved slug already differs from the one the name would produce, Halogen leaves it alone. The server validates the slug like any other input.

To combine several fields, use :rust[`derive_from_template`]:go[`DeriveFromTemplate`]:php[`deriveFromTemplate`]. Each `{}` takes the next field's value, in order:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/33]{meta='title="src/admin/resources/listings.rs" preview="Brand Aria and Name Wireless Headphones combined into the Title Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/33]{meta='title="admin/listings.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/33]{meta='title="app/Admin/ListingResource.php"'}

Use one `{}` for each field. A missing value contributes an empty string. To include a brace in the result, write `{{` or `}}`.

## Setting a default value

If most customers live in the United States, you may fill in their country using :rust[`default`]:go[`Default`]:php[`default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/34]{meta='title="src/admin/resources/customers.rs" preview="A Country input filled with United States on the create page."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/34]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/34]{meta='title="app/Admin/CustomerResource.php"'}

If the value depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/35]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/35]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/35]{meta='title="app/Admin/OrderResource.php"'}

[Defaults](fields.md#setting-a-default) only apply when creating a record.

## Available methods

A text input also has the [methods fields share](fields.md), [validation rules](validation.md) and [form actions](form-actions.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Input | `TextInput::new` | `NewTextInput` | `TextInput::make` | Edit a value on one line. |
| Contact details | `email`, `tel`, `url` | `Email`, `Tel`, `URL` | `email`, `tel`, `url` | Check the format and suggest a keyboard. |
| Numbers | `numeric`, `integer` | `Numeric`, `Integer` | `numeric`, `integer` | Require a number or a whole number. |
| Bounds | `min_value`, `max_value` | `MinValue`, `MaxValue` | `minValue`, `maxValue` | Set inclusive limits. |
| Increments | `step`, `multiple_of` | `Step`, `MultipleOf` | `step`, `multipleOf` | Choose the arrow step or check multiples on the server. |
| Comparisons | `gt`, `gte`, `lt`, `lte` | `GT`, `GTE`, `LT`, `LTE` | `gt`, `gte`, `lt`, `lte` | Compare two numbers. |
| Currency | `money` | `Money` | `money` | Read and format a local amount. |
| Masks | `mask`, `Pattern::new` | `Mask` | `mask`, `moneyMask` | Use fixed separators or a text pattern. |
| Passwords | `password`, `revealable`, `current_password` | `Password`, `Revealable`, `CurrentPassword` | `password`, `revealable`, `currentPassword` | Mask, reveal or verify a password. |
| Secrets | `Secret::new`, `is_empty`, `expose` | `NewSecret`, `IsZero`, `Expose` | | Wrap, check or read a secret. |
| Text | `prefix`, `suffix` | `Prefix`, `Suffix` | `prefix`, `suffix` | Show text outside the value. |
| Icons | `prefix_icon`, `suffix_icon` | `PrefixIcon`, `SuffixIcon` | `prefixIcon`, `suffixIcon` | Show an icon inside either end. |
| Clipboard | `copyable` | `Copyable` | `copyable` | Add a copy button. |
| Suggestions | `datalist` | `Datalist` | `datalist` | Offer values without limiting the choices. |
| Keyboard | `autocapitalize`, `autocomplete` | `Autocapitalize`, `Autocomplete` | `autocapitalize`, `autocomplete` | Suggest capitalization or autofill. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | `Trim`, `WithoutTrim`, `StripCharacters` | `trim`, `withoutTrim`, `stripCharacters` | Remove characters or keep surrounding spaces. |
| Derived values | `derive_from`, `derive_from_template` | `DeriveFrom`, `DeriveFromTemplate` | `deriveFrom`, `deriveFromTemplate` | Fill from one or more fields. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |
