---
title: Text Input
description: Collect one line of text, check a password or let your team enter a price or quantity.
---

## Introduction

A text input lets your team enter one line of text or a number. :rust[Pass the column to edit to `TextInput::new`:]:go[Pass a pointer to the field to edit to `form.NewTextInput`:]:php[Pass the column to edit to `TextInput::make`:]

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/1]{meta='title="src/admin/resources/customers.rs" preview="A Name input holding Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/resource.go#forms/text-input/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Forms/TextInput/CustomerResource.php#forms/text-input/1]{meta='title="app/Admin/CustomerResource.php"'}

For several lines of text, use a [textarea](textarea.md). For a verification code, use a [one-time code input](one-time-code-input.md).

Like every field, a text input has methods for its [label, help and required mark](fields.md). You may also [limit its length or check its format](validation.md).

## Asking for an email address, phone number or URL

The :rust[`email`]:go[`Email`]:php[`email`] method shows a keyboard for email addresses on a phone, and the server checks the address. In this example, no other customer may have the same one:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/3]{meta='title="app/Admin/CustomerResource.php"'}

For a phone number, use :rust[`tel`]:go[`Tel`]:php[`tel`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/4]{meta='title="app/Admin/CustomerResource.php"'}

This shows a phone keypad and only checks which characters the number has. To choose the country, check the whole number and save it in one format, use a [phone input](phone-input.md) instead.

For a web address, use :rust[`url`]:go[`URL`]:php[`url`]. It accepts addresses that start with `http://` or `https://`:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/5]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/5]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/5]{meta='title="app/Admin/SupplierResource.php"'}

## Entering numbers

If the column holds a number, the input takes a number without any other method. An integer column takes whole numbers. A decimal column keeps every digit as it was typed.

:::rust
If the number column can't be null, the input is required unless you give it a default.
:::

:::go
If the number column can't be null, the input is required unless you give it a default.
:::

:::php
If the number column can't be null, call `required` or give the input a default. The panel's test and `php artisan halogen:doctor` report a number input that has neither.
:::

If the column holds text, you may still ask for a number using :rust[`numeric`]:go[`Numeric`]:php[`numeric`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/9]{meta='title="src/admin/resources/shipping.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/9]{meta='title="admin/shipping.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/9]{meta='title="app/Admin/ShipmentResource.php"'}

For whole numbers only, use :rust[`integer`]:go[`Integer`]:php[`integer`]. In this example, a postal code is kept as text, so it doesn't lose its leading zeros:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/10]{meta='title="src/admin/resources/addresses.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/10]{meta='title="admin/addresses.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/10]{meta='title="app/Admin/AddressResource.php"'}

### Setting a minimum and maximum

You may set the lowest number using :rust[`min_value`]:go[`MinValue`]:php[`minValue`]. Here the stock can't fall below zero:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/11]{meta='title="app/Admin/ProductResource.php"'}

To set the highest number, use :rust[`max_value`]:go[`MaxValue`]:php[`maxValue`]. Both limits are included, so this price may be zero or exactly 10,000:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/12]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/12]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Pass limits and steps of the column's number type. For a `Decimal`, pass an `f64`. If you set a minimum on a column that holds text, the code doesn't compile:

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/usage_2.rs#forms/text-input/2]{lang="rust,compile_fail" meta='title="src/admin/resources/customers.rs"'}

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
```
:::

:::go
On a text column, `MinValue`, `MaxValue` and `Step` stop the panel from starting. To limit the length of a name, use `MinLength` and `MaxLength`.
:::

:::php
On a text column, call `numeric` before you use `minValue`, `maxValue`, `step` or `multipleOf`, or the panel doesn't start. To limit the length of a name, use `minLength` and `maxLength`.
:::

### Changing the step

On an integer column, the up and down arrows change the value by one. You may choose another amount using :rust[`step`]:go[`Step`]:php[`step`]. For example, stock may arrive in boxes of six:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/13]{meta='title="app/Admin/ProductResource.php"'}

The step only affects the browser. To refuse a number that isn't a multiple of six, use :rust[`multiple_of`]:go[`MultipleOf`]:php[`multipleOf`]. The server checks the number, and the arrows move by the same amount unless you set another step:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/14]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/14]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/14]{meta='title="app/Admin/ProductResource.php"'}

### Comparing two numbers

You may compare a number with another field of the form using :rust[`gt`]:go[`GT`]:php[`gt`]. Here the regular price must be higher than the sale price:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/15]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/15]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/15]{meta='title="app/Admin/ProductResource.php"'}

The error appears on the field that has the method. To show it on the sale price instead, use :rust[`lt`]:go[`LT`]:php[`lt`] there:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/16]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/16]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/16]{meta='title="app/Admin/ProductResource.php"'}

If the two prices may be equal, use :rust[`gte`]:go[`GTE`]:php[`gte`] for "at least" or :rust[`lte`]:go[`LTE`]:php[`lte`] for "at most":

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/inclusive]{meta='title="src/admin/resources/sales.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/inclusive]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/inclusive]{meta='title="app/Admin/ProductResource.php"'}

## Entering money

For an amount of money, pass a three-letter currency code (ISO 4217) to the :rust[`money`]:go[`Money`]:php[`money`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/24]{meta='title="src/admin/resources/products.rs" preview="A Price input showing $249.00."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/24]{meta='title="app/Admin/ProductResource.php"'}

Your team types the amount in their own [number format](../panels/languages.md#write-numbers-in-the-readers-locale). When they leave the input, it groups the digits and shows the currency's symbol. The server receives the number alone. If the amount can't be read, the field shows an error.

### Saving amounts in cents

Payment providers often count amounts in cents, or in the smallest unit of another currency. If your column does too, add :rust[`minor_units`]:go[`MinorUnits`]:php[`minorUnits`]. Here `1999` in the column is $19.99 in the input:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/minor-units]{meta='title="src/admin/resources/refunds.rs" preview="An Amount input showing $19.99."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/minor-units]{meta='title="admin/refunds.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/minor-units]{meta='title="app/Admin/RefundResource.php"'}

Halogen takes the units from ISO 4217, so `1999` is ¥1,999 in yen and 1.999 in Kuwaiti dinars. If someone types more decimals than the currency has, the amount is rounded.

Everything else counts cents, as the column does: the limits, the step, the default, your rules and hooks, and the values that the API and MCP tools read and write. The minimum above is 50 cents, and the message for a smaller amount says 0.50 USD. The arrow keys change the amount by one dollar unless you set :rust[`step`]:go[`Step`]:php[`step`].

### Taking the currency from another field

If each record has a currency of its own, pass the field that holds it to the :rust[`money_from`]:go[`MoneyFrom`]:php[`moneyFrom`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/money-from]{meta='title="src/admin/resources/refunds.rs" preview="A Currency select showing Japanese Yen beside an Amount input showing ¥1,999."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/money-from]{meta='title="admin/refunds.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/money-from]{meta='title="app/Admin/RefundResource.php"'}

The input follows the field as your team changes it. The saved number stays as it is, so `1999` reads $19.99 in dollars and ¥1,999 in yen. While the field is empty, the input uses the currency of :rust[`money`]:go[`Money`]:php[`money`], which you may leave out if the column doesn't count cents.

In cents, a limit such as `1000` would be another amount in each currency, so zero is the only limit that the input takes. Check any other in a [validation rule](validation.md).

In a repeater or a builder, an input may read a field of [the form around the item](repeater.md#reading-the-form-around-an-item).

### Using fixed separators

If everyone should write amounts in the same way, use :rust[a money mask with the `mask` method]:go[a money mask with the `Mask` method]:php[the `moneyMask` method]. You choose the thousands separator, the decimal separator and the number of decimals. Here amounts have commas between the thousands and no decimals:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/25]{meta='title="src/admin/resources/quotes.rs" preview="An Amount input showing 1,250,000 with VND after it."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/25]{meta='title="admin/quotes.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/25]{meta='title="app/Admin/QuoteResource.php"'}

The number of decimals only changes how the amount looks. In this example, the server refuses a fraction because the column holds an integer.

:::rust
Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.
:::

:::go
Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.
:::

## Entering text in a fixed pattern

You may guide your team as they type a code using the :rust[`mask`]:go[`Mask`]:php[`mask`] method. :rust[Pass the pattern to `Pattern::new`.]:go[Set the `Pattern` field of `schema.Mask`.]:php[Pass the pattern as text.] In a pattern, `9` stands for a digit, `a` for an English letter and `*` for either:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/pattern]{meta='title="src/admin/resources/products.rs" preview="A SKU input showing AUD-1001 with a hyphen after the three letters."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/pattern]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/pattern]{meta='title="app/Admin/ProductResource.php"'}

The input adds the other characters by itself, so typing `AUD1001` gives `AUD-1001`. The server checks the whole pattern, including the hyphen.

## Asking for a password

The :rust[`password`]:go[`Password`]:php[`password`] method hides the characters as someone types. On the edit page, the field starts empty, and leaving it blank keeps the saved password:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/6]{meta='title="src/admin/pages/team.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/6]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/6]{meta='title="app/Admin/UserResource.php"'}

:rust[Give the column the type `PasswordHash`, which hashes the password when it's saved. A plain string is stored as someone typed it.]:go[This method doesn't hash the password. Hash it before it's stored, for example in a [hook](../resources/lifecycle-hooks.md).]:php[Cast the column to `hashed` in your model, so Laravel hashes the password when it's saved. The panel doesn't start if the column would keep the password as someone typed it.]

You may add a button that shows the password using :rust[`revealable`]:go[`Revealable`]:php[`revealable`]. Call it after :rust[`password`]:go[`Password`]:php[`password`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/7]{meta='title="src/admin/pages/team.rs" preview="An empty Password input with a button to show the password."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/7]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/7]{meta='title="app/Admin/UserResource.php"'}

### Checking the current password

Before a sensitive change, such as a new email address, you may ask for the signed-in user's own password. Call :rust[`current_password`]:go[`CurrentPassword`]:php[`currentPassword`] after :rust[`password`]:go[`Password`]:php[`password`]. Add :rust[`required`]:go[`Required`]:php[`required`] too, or the user may leave the field blank:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/8]{meta='title="src/admin/pages/account.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/8]{meta='title="admin/account.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/8]{meta='title="app/Admin/UserResource.php"'}

Someone without a password doesn't see the field, and [confirms it's them](../users/profile.md#what-counts-as-a-confirmation) before the form is saved.

## Keeping a secret [#secret]

:rust[For a setting such as the key of a payment gateway, use a `Secret` column.]:go[For a setting such as the key of a payment gateway, use a `form.Secret` field.]:php[For a setting such as the key of a payment gateway, use the `password` method.] The form never sends the saved key to the browser, and leaving the field blank keeps it:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/payment-gateway-key]{meta='title="src/admin/pages/settings.rs" preview="An empty Payment gateway key input with a reminder that leaving it blank keeps the current key."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/payment-gateway-key]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/payment-gateway-key]{meta='title="app/Admin/SettingsPage.php"'}

:rust[The activity log hides the value too. In your code, wrap a value using `Secret::new` and check for text using `is_empty`. Call `expose` only where you need the original text, such as when you configure the gateway:]:go[The activity log hides the value too. In your code, wrap a value using `form.NewSecret` and check for text using `IsZero`. Call `Expose` only where you need the original text, such as when you configure the gateway:]:php[Cast the column to `encrypted` in your model, so Laravel encrypts the key before it stores it. The panel doesn't start without this cast. List the column in `$hidden` too, to keep the key out of the model's JSON:]

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/secret]{meta='title="src/admin/pages/settings.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/secret]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/app/Models/GatewaySettings.php#forms/text-input/secret]{meta='title="app/Models/GatewaySettings.php"'}

:rust[A secret is stored as plain text. If you write your own settings store, encrypt the value when you store it.]:go[A secret is stored as plain text. If you write your own settings store, encrypt the value when you store it.]:php[When your own code reads the property, it gets the original text.]

## Adding text or an icon beside the input

You may show text before the value using :rust[`prefix`]:go[`Prefix`]:php[`prefix`]. The text isn't saved. Here your team sees `#10263`, and the order number is `10263`:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/17]{meta='title="src/admin/resources/orders.rs" preview="A Number input holding 10263 with a # before it."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/17]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/17]{meta='title="app/Admin/OrderResource.php"'}

To show text after the value, such as a unit, use :rust[`suffix`]:go[`Suffix`]:php[`suffix`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/18]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 followed by units."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/18]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/18]{meta='title="app/Admin/ProductResource.php"'}

To show an icon before the value, use :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/19]{meta='title="src/admin/resources/customers.rs" preview="An envelope before ethan.carter@example.com in the Email input."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/19]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/19]{meta='title="app/Admin/CustomerResource.php"'}

To show it after the value, use :rust[`suffix_icon`]:go[`SuffixIcon`]:php[`suffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/20]{meta='title="src/admin/resources/customers.rs" preview="A Country input with a globe after United States."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/20]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/20]{meta='title="app/Admin/CustomerResource.php"'}

## Copying the value

You may add a button that copies the value using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]. The button only appears when the input has a value:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/21]{meta='title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142 with a copy button."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/21]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/21]{meta='title="app/Admin/CustomerResource.php"'}

For a button that changes the value, see [form actions](form-actions.md).

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in the subject of an email. Pass the names and labels to :rust[`merge_tags`]:go[`MergeTags`]:php[`mergeTags`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/merge-tags]{meta='title="src/admin/actions/send_newsletter.rs" preview="A Subject input with an open Insert a merge tag menu that offers First name and Country."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/merge-tags]{meta='title="admin/send_newsletter.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/merge-tags]{meta='title="app/Admin/NewsletterResource.php"'}

The button in the input writes a tag where the cursor is, such as `{{ first_name }}`. Your team may also type it. If they write a tag that you didn't list, the form shows an error.

The text keeps its tags when it is saved. Fill them in when you use it, with :rust[`fill_merge_tags`]:go[`richcontent.FillMergeTags`]:php[`MergeTags::fill`]. Your function receives :rust[each tag as a variant of your enum and returns its text]:go[the name of each tag and returns its text, or `false` if it has none]:php[the name of each tag and returns its text, or `null` if it has none]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/fill-merge-tags]{meta='title="src/mail/newsletter.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/emails/newsletter.go#forms/text-input/fill-merge-tags]{meta='title="emails/newsletter.go"'}

::include[../../php/examples/shop/docs/mail/NewsletterIssue.php#forms/text-input/fill-merge-tags]{meta='title="app/Mail/NewsletterIssue.php"'}

The result is plain text. Escape it before you put it in HTML. For a message with formatting, use a [rich editor](rich-editor.md#inserting-merge-tags), which has merge tags too.

## Suggesting values

You may offer some common values using :rust[`datalist`]:go[`Datalist`]:php[`datalist`]. The browser suggests the ones that match as someone types:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/26]{meta='title="src/admin/resources/customers.rs" preview="An empty Country input with United States, Canada and Mexico available as browser suggestions."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/26]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/26]{meta='title="app/Admin/CustomerResource.php"'}

Your team may still type another country. To accept only the values you offer, use a [select](select.md).

### Capitalization and autofill

You may ask the keyboard of a phone to capitalize the first letter of each word using :rust[`autocapitalize`]:go[`Autocapitalize`]:php[`autocapitalize`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/27]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/27]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/27]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`autocomplete`]:go[`Autocomplete`]:php[`autocomplete`] method tells the browser which saved value to offer. This input asks for the name of a country:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/28]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/28]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/28]{meta='title="app/Admin/CustomerResource.php"'}

Browsers may ignore both settings, and neither changes what the server accepts.

## Cleaning text before validation

By default, Halogen trims the spaces from both ends of the text, except in a password. If you turned this off [for the whole panel](fields.md#setting-panel-defaults), you may trim one input using :rust[`trim`]:go[`Trim`]:php[`trim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/29]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/29]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/29]{meta='title="app/Admin/CustomerResource.php"'}

If the spaces matter, as they may on an engraving, keep them using :rust[`without_trim`]:go[`WithoutTrim`]:php[`withoutTrim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/30]{meta='title="src/admin/resources/gifts.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/30]{meta='title="admin/gifts.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/30]{meta='title="app/Admin/GiftResource.php"'}

You may remove characters anywhere in the text using :rust[`strip_characters`]:go[`StripCharacters`]:php[`stripCharacters`]. Halogen removes them before it trims and validates the value:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/31]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/31]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/31]{meta='title="app/Admin/CustomerResource.php"'}

## Filling one field from another

You may fill in one field as your team types in another, using :rust[`derive_from`]:go[`DeriveFrom`]:php[`deriveFrom`]. Here a product's slug follows its name:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/32]{meta='title="src/admin/resources/products.rs" preview="A Name of Aria Wireless Headphones and the matching Slug aria-wireless-headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/32]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/32]{meta='title="app/Admin/ProductResource.php"'}

The slug stops following the name as soon as someone edits it. On the edit page, a saved slug that differs from the name's stays as it is. The server validates the slug like any other value.

To combine several fields, use :rust[`derive_from_template`]:go[`DeriveFromTemplate`]:php[`deriveFromTemplate`]. Each `{}` takes the value of the next field, in order:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/33]{meta='title="src/admin/resources/listings.rs" preview="Brand Aria and Name Wireless Headphones combined into the Title Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/33]{meta='title="admin/listings.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/33]{meta='title="app/Admin/ListingResource.php"'}

Use one `{}` for each field. A field without a value adds nothing. To write a brace in the result, use `{{` or `}}`.

## Setting a default value

You may fill in the create page using :rust[`default`]:go[`Default`]:php[`default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/34]{meta='title="src/admin/resources/customers.rs" preview="A Country input filled with United States on the create page."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/34]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/34]{meta='title="app/Admin/CustomerResource.php"'}

If the value depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/35]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/35]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/text-input.php#forms/text-input/35]{meta='title="app/Admin/OrderResource.php"'}

A [default](fields.md#setting-a-default) never changes a record that already exists.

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
| Minor units | `minor_units` | `MinorUnits` | `minorUnits` | Edit an amount stored in cents. |
| Currency field | `money_from` | `MoneyFrom` | `moneyFrom` | Follow the currency that another field holds. |
| Masks | `mask`, `Pattern::new` | `Mask` | `mask`, `moneyMask` | Use fixed separators or a text pattern. |
| Passwords | `password`, `revealable`, `current_password` | `Password`, `Revealable`, `CurrentPassword` | `password`, `revealable`, `currentPassword` | Mask, reveal or verify a password. |
| Secrets | `Secret::new`, `is_empty`, `expose` | `NewSecret`, `IsZero`, `Expose` | | Wrap, check or read a secret. |
| Text | `prefix`, `suffix` | `Prefix`, `Suffix` | `prefix`, `suffix` | Show text outside the value. |
| Icons | `prefix_icon`, `suffix_icon` | `PrefixIcon`, `SuffixIcon` | `prefixIcon`, `suffixIcon` | Show an icon inside either end. |
| Clipboard | `copyable` | `Copyable` | `copyable` | Add a copy button. |
| Merge tags | `merge_tags`, `rich_content::fill_merge_tags` | `MergeTags`, `richcontent.FillMergeTags` | `mergeTags`, `MergeTags::fill` | Insert values to fill in later. |
| Suggestions | `datalist` | `Datalist` | `datalist` | Offer values without limiting the choices. |
| Keyboard | `autocapitalize`, `autocomplete` | `Autocapitalize`, `Autocomplete` | `autocapitalize`, `autocomplete` | Suggest capitalization or autofill. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | `Trim`, `WithoutTrim`, `StripCharacters` | `trim`, `withoutTrim`, `stripCharacters` | Remove characters or keep surrounding spaces. |
| Derived values | `derive_from`, `derive_from_template` | `DeriveFrom`, `DeriveFromTemplate` | `deriveFrom`, `deriveFromTemplate` | Fill from one or more fields. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |
