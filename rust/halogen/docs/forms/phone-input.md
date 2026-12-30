# Phone Input

Let your team enter a phone number of any country, and save it in one format.

## Introduction

A phone input lets your team enter a phone number and choose its country:

```rs title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142, with a US country button at its start."
use halogen::form::{Form, PhoneInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([PhoneInput::new(Customer::phone).default_country("US")])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

The button at the start of the input opens a list of countries. Your team may search it by name, by code or by calling code, such as "Canada", "CA" or "+1".

If someone pastes a number that starts with a calling code, the input finds the country by itself. It groups the digits once they leave the field.

Like every field, a phone input has methods for its [label, help and required mark](fields.md).

## Storing the number

However your team writes a number, Halogen saves it in one format, called E.164. It has a plus sign, the calling code and the digits, without spaces. For example, `(415) 555-0142` in the United States becomes `+14155550142`. Many services for calls and text messages expect this format.

Use a text column of at least 16 characters.

The server refuses a number that its country doesn't use. It also refuses an extension, such as "ext. 5", because the format has no place for it. If you need extensions, add a [text input](text-input.md) for them.

[Imports](../resources/importing.md), the [HTTP API](../ai-and-api/http-api.md) and AI clients follow the same rules.

:::note
Your column may already hold numbers in another format. They keep working, and each one changes to E.164 when someone saves its record. If a number can't be read, the form asks for a valid one.
:::

## Setting the default country

If most of your customers live in one country, pass its two-letter code to `default_country`, as in the first example. The input starts with that country, and a number without a calling code belongs to it.

Without a default country, your team has to choose the country or type the calling code. An import file or an API client then has to send the calling code too.

## Limiting the countries

You may accept the numbers of a few countries only. Pass their codes to the `only` method:

```rs title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142, with a US country button at its start."
PhoneInput::new(Customer::phone)
    .default_country("US")
    .only(["US", "CA", "GB"]),
```

The list shows them in this order, and the server refuses a number of any other country. If you also set a default country, it must be one of them, or the panel doesn't start.

## Changing the format

By default, the input shows a number with its calling code. If your team mostly works with one country, you may show numbers as people write them there. Use the `format` method:

```rs title="src/admin/resources/customers.rs" preview="A Phone input holding (415) 555-0142, with US and +1 on the country button."
PhoneInput::new(Customer::phone)
    .default_country("US")
    .format(PhoneFormat::National),
```

The calling code moves to the country button. The saved number stays the same.

You may choose from two formats:

| Format | In code | Example |
|---|---|---|
| International | `PhoneFormat::International` | `+1 415 555 0142` |
| National | `PhoneFormat::National` | `(415) 555-0142` |



## Turning off autofill

The browser may suggest the user's own phone number. If the field asks for someone else's, you may turn this off using the `autocomplete` method:

```rs title="src/admin/resources/customers.rs"
PhoneInput::new(Customer::phone)
    .default_country("US")
    .autocomplete(Autocomplete::Off),
```

## Showing the number

To show the number in a list, use the `phone` method of a [text column](../tables/text-column.md#showing-phone-numbers). A click on the number starts a call:

```rs title="src/admin/resources/customers.rs" preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."
TextColumn::new(Customer::phone).phone(PhoneFormat::International),
```

On the View page, a [text entry](../infolists/text-entry.md#showing-phone-numbers) does the same.

A search looks at the saved number, so your team has to type its digits without spaces.

## Available methods

A phone input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Number | `PhoneInput::new` | Enter a phone number and save it in E.164. |
| Default country | `default_country` | Read a number without a calling code as one of this country. |
| Countries | `only` | Accept numbers of these countries, in this order. |
| Format | `format` | Show the number as people write it at home. |
| Autofill | `autocomplete` | Choose what the browser suggests. |
| Initial value | `default`, `default_with` | Prefill the create page with a number in E.164. |
