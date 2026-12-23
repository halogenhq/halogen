---
title: Phone Input
description: Let your team enter a phone number of any country, and save it in one format.
type: reference
related:
  - forms/fields
  - forms/text-input
  - tables/text-column
  - infolists/text-entry
api:
  rust: halogen::form::PhoneInput
  go: halogenhq.dev/halogen/form.PhoneInput
---

## Introduction

A phone input lets your team enter a phone number and choose its country:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/phone_input.rs#forms/phone-input/1]{meta='title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142, with a US country button at its start."'}

::include[../../go/examples/shop/docs/forms/slider/phone-input/admin/customers.go#forms/phone-input/1]{meta='title="admin/customers.go"'}

The button at the start of the input opens a list of countries. Your team may search it by name, by code or by calling code, such as "Canada", "CA" or "+1".

If someone pastes a number that starts with a calling code, the input finds the country by itself. While they type, the digits stay as they typed them. The input groups them once they leave the field.

Like every field, a phone input has methods for its [label, help and required mark](fields.md).

## Storing the number

However your team writes a number, Halogen saves it in one format, called E.164. It has a plus sign, the calling code and the digits, without spaces. For example, `(415) 555-0142` in the United States becomes `+14155550142`. This is also the format that many services for calls and text messages expect.

Use a text column of at least 16 characters.

The server checks every number again and rejects one that its country doesn't use. It also rejects an extension, such as "ext. 5", because the format has no place for it. If you need extensions, add a [text input](text-input.md) for them.

[Imports](../resources/importing.md), the [HTTP API](../ai-and-api/http-api.md) and AI clients follow the same rules.

:::note
Your column may already hold numbers in another format. They keep working, and each one changes to E.164 when someone saves its record. If a number can't be read, the form asks for a valid one.
:::

## Setting the default country

If most of your customers live in one country, pass its two-letter code to :rust[`default_country`]:go[`DefaultCountry`], as in the first example. The input starts with that country, and a number without a calling code belongs to it.

Without a default country, your team has to choose the country or type the calling code. An import file or an API client then has to send the calling code too.

## Limiting the countries

You may accept numbers of a few countries only. Pass their codes to the :rust[`only`]:go[`Only`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/phone_input.rs#forms/phone-input/only]{meta='title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142, with a US country button at its start."'}

::include[../../go/examples/shop/docs/forms/slider/phone-input/admin/customers.go#forms/phone-input/only]{meta='title="admin/customers.go"'}

The list shows them in this order, and the server rejects a number of any other country. If you also set a default country, it must be one of them, or the panel fails to start.

## Changing the format

The input shows a number with its calling code. If your team mostly works with one country, they may prefer the way that people write a number at home. Use the :rust[`format`]:go[`Format`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/phone_input.rs#forms/phone-input/national]{meta='title="src/admin/resources/customers.rs" preview="A Phone input holding (415) 555-0142, with US and +1 on the country button."'}

::include[../../go/examples/shop/docs/forms/slider/phone-input/admin/customers.go#forms/phone-input/national]{meta='title="admin/customers.go"'}

The calling code moves to the country button. The saved number stays the same.

| Format | Rust | Go | Example |
|---|---|---|---|
| International | `PhoneFormat::International` | `PhoneFormatInternational` | `+1 415 555 0142` |
| National | `PhoneFormat::National` | `PhoneFormatNational` | `(415) 555-0142` |

:go[The constants are in the `schema` package.]

## Turning off autofill

The browser may suggest the user's own phone number. If the field asks for someone else's, turn the suggestion off with the :rust[`autocomplete`]:go[`Autocomplete`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/phone_input.rs#forms/phone-input/autocomplete]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/slider/phone-input/admin/customers.go#forms/phone-input/autocomplete]{meta='title="admin/customers.go"'}

## Showing the number

To show the number in a list, use the :rust[`phone`]:go[`Phone`] method of a [text column](../tables/text-column.md#showing-phone-numbers). A click on it starts a call:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-phone]{meta='title="src/admin/resources/customers.rs" preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-phone]{meta='title="admin/customers.go"'}

On the View page, a [text entry](../infolists/text-entry.md#showing-phone-numbers) does the same.

A search looks at the saved number, so your team has to type its digits without spaces.

## Available methods

A phone input also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Number | `PhoneInput::new` | `NewPhoneInput` | Enter a phone number and save it in E.164. |
| Default country | `default_country` | `DefaultCountry` | Read a number without a calling code as one of this country. |
| Countries | `only` | `Only` | Accept numbers of these countries, in this order. |
| Format | `format` | `Format` | Show the number as people write it at home. |
| Autofill | `autocomplete` | `Autocomplete` | Choose what the browser suggests. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page with a number in E.164. |
