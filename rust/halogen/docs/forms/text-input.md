# Text Input

Collect one line of text, check a password or let your team enter a price or quantity.

## Introduction

A text input lets your team enter one line of text or a number. Pass the column to edit to `TextInput::new`:

```rs title="src/admin/resources/customers.rs" preview="A Name input holding Ethan Carter."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

For several lines of text, use a [textarea](textarea.md). For a verification code, use a [one-time code input](one-time-code-input.md).

Like every field, a text input has methods for its [label, help and required mark](fields.md). You may also [limit its length or check its format](validation.md).

## Asking for an email address, phone number or URL

The `email` method shows a keyboard for email addresses on a phone, and the server checks the address. In this example, no other customer may have the same one:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::email).email().required().unique(),
```

For a phone number, use `tel`:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::phone).tel().max_length(32),
```

This shows a phone keypad and only checks which characters the number has. To choose the country, check the whole number and save it in one format, use a [phone input](phone-input.md) instead.

For a web address, use `url`. It accepts addresses that start with `http://` or `https://`:

```rs title="src/admin/resources/suppliers.rs"
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SupplierInput {
    website: Option<String>,
}

pub fn form(form: Form<SupplierInput>) -> Form<SupplierInput> {
    form.components([TextInput::new(SupplierInput::website).url().max_length(255)])
}
```

## Entering numbers

If the column holds a number, the input takes a number without any other method. An integer column takes whole numbers. A decimal column keeps every digit as it was typed.

If the number column can't be null, the input is required unless you give it a default.

If the column holds text, you may still ask for a number using `numeric`:

```rs title="src/admin/resources/shipping.rs"
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ShippingInput {
    weight_kg: String,
}

pub fn form(form: Form<ShippingInput>) -> Form<ShippingInput> {
    form.components([TextInput::new(ShippingInput::weight_kg).numeric()])
}
```

For whole numbers only, use `integer`. In this example, a postal code is kept as text, so it doesn't lose its leading zeros:

```rs title="src/admin/resources/addresses.rs"
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct AddressInput {
    postal_code: String,
}

pub fn form(form: Form<AddressInput>) -> Form<AddressInput> {
    form.components([TextInput::new(AddressInput::postal_code)
        .integer()
        .length(5)])
}
```

### Setting a minimum and maximum

You may set the lowest number using `min_value`. Here the stock can't fall below zero:

```rs title="src/admin/resources/products.rs"
TextInput::new(Product::stock).min_value(0).suffix("units"),
```

To set the highest number, use `max_value`. Both limits are included, so this price may be zero or exactly 10,000:

```rs title="src/admin/resources/products.rs"
TextInput::new(Product::price)
    .prefix("$")
    .min_value(0.0)
    .max_value(10_000.0),
```

Pass limits and steps of the column's number type. For a `Decimal`, pass an `f64`. If you set a minimum on a column that holds text, the code doesn't compile:

```rust,compile_fail title="src/admin/resources/customers.rs"
use halogen::form::TextInput;
use crate::models::Customer;

fn main() {
    let _ = TextInput::new(Customer::name).min_value(1);
}
```

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
```

### Changing the step

On an integer column, the up and down arrows change the value by one. You may choose another amount using `step`. For example, stock may arrive in boxes of six:

```rs title="src/admin/resources/products.rs"
TextInput::new(Product::stock).step(6),
```

The step only affects the browser. To refuse a number that isn't a multiple of six, use `multiple_of`. The server checks the number, and the arrows move by the same amount unless you set another step:

```rs title="src/admin/resources/products.rs"
TextInput::new(Product::stock).min_value(0).multiple_of(6),
```

### Comparing two numbers

You may compare a number with another field of the form using `gt`. Here the regular price must be higher than the sale price:

```rs title="src/admin/resources/sales.rs"
use halogen::form::{Form, TextInput};
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SaleInput {
    pub regular_price: Decimal,
    pub sale_price: Decimal,
}

pub fn form(form: Form<SaleInput>) -> Form<SaleInput> {
    form.components((
        TextInput::new(SaleInput::sale_price),
        TextInput::new(SaleInput::regular_price).gt(SaleInput::sale_price),
    ))
}
```

The error appears on the field that has the method. To show it on the sale price instead, use `lt` there:

```rs title="src/admin/resources/sales.rs"
use halogen::form::{Form, TextInput};
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SaleInput {
    regular_price: Decimal,
    sale_price: Decimal,
}

pub fn form(form: Form<SaleInput>) -> Form<SaleInput> {
    form.components((
        TextInput::new(SaleInput::regular_price),
        TextInput::new(SaleInput::sale_price).lt(SaleInput::regular_price),
    ))
}
```

If the two prices may be equal, use `gte` for "at least" or `lte` for "at most":

```rs title="src/admin/resources/sales.rs"
TextInput::new(SaleInput::regular_price).gte(SaleInput::sale_price),
TextInput::new(SaleInput::sale_price).lte(SaleInput::regular_price),
```

## Entering money

For an amount of money, pass a three-letter currency code (ISO 4217) to the `money` method:

```rs title="src/admin/resources/products.rs" preview="A Price input showing $249.00."
TextInput::new(Product::price).money("USD").min_value(0.0),
```

Your team types the amount in their own [number format](../panels/languages.md#write-numbers-in-the-readers-locale). When they leave the input, it groups the digits and shows the currency's symbol. The server receives the number alone. If the amount can't be read, the field shows an error.

### Saving amounts in cents

Payment providers often count amounts in cents, or in the smallest unit of another currency. If your column does too, add `minor_units`. Here `1999` in the column is $19.99 in the input:

```rs title="src/admin/resources/refunds.rs" preview="An Amount input showing $19.99."
TextInput::new(Refund::amount)
    .money("USD")
    .minor_units()
    .min_value(50),
```

Halogen takes the units from ISO 4217, so `1999` is ¥1,999 in yen and 1.999 in Kuwaiti dinars. If someone types more decimals than the currency has, the amount is rounded.

Everything else counts cents, as the column does: the limits, the step, the default, your rules and hooks, and the values that the API and MCP tools read and write. The minimum above is 50 cents, and the message for a smaller amount says 0.50 USD. The arrow keys change the amount by one dollar unless you set `step`.

### Using fixed separators

If everyone should write amounts in the same way, use a money mask with the `mask` method. You choose the thousands separator, the decimal separator and the number of decimals. Here amounts have commas between the thousands and no decimals:

```rs title="src/admin/resources/quotes.rs" preview="An Amount input showing 1,250,000 with VND after it."
use halogen::form::{Form, Money, TextInput};

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct Quote {
    amount: i64,
}

pub fn form(form: Form<Quote>) -> Form<Quote> {
    form.components(
        [TextInput::new(Quote::amount)
            .required()
            .suffix("VND")
            .mask(Money {
                thousands: ',',
                decimal: '.',
                precision: 0,
            })],
    )
}
```

The number of decimals only changes how the amount looks. In this example, the server refuses a fraction because the column holds an integer.

Use an integer or floating-point column for a fixed money mask. A decimal column keeps its value as text.

## Entering text in a fixed pattern

You may guide your team as they type a code using the `mask` method. Pass the pattern to `Pattern::new`. In a pattern, `9` stands for a digit, `a` for an English letter and `*` for either:

```rs title="src/admin/resources/products.rs" preview="A SKU input showing AUD-1001 with a hyphen after the three letters."
TextInput::new(Product::sku)
    .label("SKU")
    .mask(Pattern::new("aaa-9999")),
```

The input adds the other characters by itself, so typing `AUD1001` gives `AUD-1001`. The server checks the whole pattern, including the hyphen.

## Asking for a password

The `password` method hides the characters as someone types. On the edit page, the field starts empty, and leaving it blank keeps the saved password:

```rs title="src/admin/pages/team.rs"
use halogen::form::{Form, Operation, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct TeamMember {
    password: String,
}

pub fn form(form: Form<TeamMember>) -> Form<TeamMember> {
    form.components([TextInput::new(TeamMember::password)
        .password()
        .revealable()
        .required_on(Operation::Create)
        .min_length(12)])
}
```

Give the column the type `PasswordHash`, which hashes the password when it's saved. A plain string is stored as someone typed it.

You may add a button that shows the password using `revealable`. Call it after `password`:

```rs title="src/admin/pages/team.rs" preview="An empty Password input with a button to show the password."
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct TeamMember {
    password: String,
}

pub fn form(form: Form<TeamMember>) -> Form<TeamMember> {
    form.components([TextInput::new(TeamMember::password).password().revealable()])
}
```

### Checking the current password

Before a sensitive change, such as a new email address, you may ask for the signed-in user's own password. Call `current_password` after `password`. Add `required` too, or the user may leave the field blank:

```rs title="src/admin/pages/account.rs"
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Account {
    current_password: String,
}

pub fn form(form: Form<Account>) -> Form<Account> {
    form.components([TextInput::new(Account::current_password)
        .password()
        .current_password()
        .required()])
}
```

Someone without a password doesn't see the field, and [confirms it's them](../users/profile.md#what-counts-as-a-confirmation) before the form is saved.

## Keeping a secret

For a setting such as the key of a payment gateway, use a `Secret` column. The form never sends the saved key to the browser, and leaving the field blank keeps it:

```rs title="src/admin/pages/settings.rs" preview="An empty Payment gateway key input with a reminder that leaving it blank keeps the current key."
use halogen::form::{Form, Secret, TextInput};
use serde::{Deserialize, Serialize};

/// The payment gateway's settings, whose key no page shows back.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct GatewaySettings {
    payment_gateway_key: Option<Secret>,
}

pub fn form(form: Form<GatewaySettings>) -> Form<GatewaySettings> {
    form.components([TextInput::new(GatewaySettings::payment_gateway_key)
        .label("Payment gateway key")
        .helper_text("Leave it blank to keep the current key.")])
}
```

The activity log hides the value too. In your code, wrap a value using `Secret::new` and check for text using `is_empty`. Call `expose` only where you need the original text, such as when you configure the gateway:

```rs title="src/admin/pages/settings.rs"
pub fn configure_gateway(key: String, configure: impl FnOnce(&str)) {
    let key = Secret::new(key);
    if !key.is_empty() {
        configure(key.expose());
    }
}
```

A secret is stored as plain text. If you write your own settings store, encrypt the value when you store it.

## Adding text or an icon beside the input

You may show text before the value using `prefix`. The text isn't saved. Here your team sees `#10263`, and the order number is `10263`:

```rs title="src/admin/resources/orders.rs" preview="A Number input holding 10263 with a # before it."
TextInput::new(Order::number).prefix("#"),
```

To show text after the value, such as a unit, use `suffix`:

```rs title="src/admin/resources/products.rs" preview="A Stock input holding 25 followed by units."
TextInput::new(Product::stock).suffix("units"),
```

To show an icon before the value, use `prefix_icon`:

```rs title="src/admin/resources/customers.rs" preview="An envelope before ethan.carter@example.com in the Email input."
TextInput::new(Customer::email)
    .email()
    .prefix_icon(Icon::Mail),
```

To show it after the value, use `suffix_icon`:

```rs title="src/admin/resources/customers.rs" preview="A Country input with a globe after United States."
TextInput::new(Customer::country).suffix_icon(Icon::Globe),
```

## Copying the value

You may add a button that copies the value using `copyable`. The button only appears when the input has a value:

```rs title="src/admin/resources/customers.rs" preview="A Phone input holding +1 415 555 0142 with a copy button."
TextInput::new(Customer::phone).tel().copyable(),
```

For a button that changes the value, see [form actions](form-actions.md).

## Inserting merge tags

A merge tag stands for a value that you fill in later, such as the first name of a customer in the subject of an email. Pass the names and labels to `merge_tags`:

```rs title="src/admin/actions/send_newsletter.rs" preview="A Subject input with an open Insert a merge tag menu that offers First name and Country."
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

/// What the shop fills in for each customer a newsletter goes to.
#[derive(
    Clone, Copy, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum CustomerTag {
    FirstName,
    Country,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Newsletter {
    pub subject: String,
}

pub fn form(form: Form<Newsletter>) -> Form<Newsletter> {
    form.components([TextInput::new(Newsletter::subject)
        .required()
        .merge_tags(CustomerTag::options())])
}
```

The button in the input writes a tag where the cursor is, such as `{{ first_name }}`. Your team may also type it. If they write a tag that you didn't list, the form shows an error.

The text keeps its tags when it is saved. Fill them in when you use it, with `fill_merge_tags`. Your function receives each tag as a variant of your enum and returns its text:

```rs title="src/mail/newsletter.rs"
use halogen::rich_content::fill_merge_tags;

/// The newsletter's subject for `customer`.
pub fn subject(text: &str, customer: &Customer) -> String {
    fill_merge_tags(text, |tag: CustomerTag| match tag {
        CustomerTag::FirstName => customer.name.split(' ').next().unwrap_or_default(),
        CustomerTag::Country => customer.country.as_str(),
    })
}
```

The result is plain text. Escape it before you put it in HTML. For a message with formatting, use a [rich editor](rich-editor.md#inserting-merge-tags), which has merge tags too.

## Suggesting values

You may offer some common values using `datalist`. The browser suggests the ones that match as someone types:

```rs title="src/admin/resources/customers.rs" preview="An empty Country input with United States, Canada and Mexico available as browser suggestions."
TextInput::new(Customer::country).datalist([
    "United States",
    "Canada",
    "Mexico",
]),
```

Your team may still type another country. To accept only the values you offer, use a [select](select.md).

### Capitalization and autofill

You may ask the keyboard of a phone to capitalize the first letter of each word using `autocapitalize`:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::name).autocapitalize(Autocapitalize::Words),
```

The `autocomplete` method tells the browser which saved value to offer. This input asks for the name of a country:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::country).autocomplete(Autocomplete::CountryName),
```

Browsers may ignore both settings, and neither changes what the server accepts.

## Cleaning text before validation

By default, Halogen trims the spaces from both ends of the text, except in a password. If you turned this off [for the whole panel](fields.md#setting-panel-defaults), you may trim one input using `trim`:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::name).trim(),
```

If the spaces matter, as they may on an engraving, keep them using `without_trim`:

```rs title="src/admin/resources/gifts.rs"
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct GiftInput {
    engraving: String,
}

pub fn form(form: Form<GiftInput>) -> Form<GiftInput> {
    form.components([TextInput::new(GiftInput::engraving).without_trim()])
}
```

You may remove characters anywhere in the text using `strip_characters`. Halogen removes them before it trims and validates the value:

```rs title="src/admin/resources/customers.rs"
TextInput::new(Customer::phone)
    .tel()
    .strip_characters(["(", ")", "-", " "]),
```

## Filling one field from another

You may fill in one field as your team types in another, using `derive_from`. Here a product's slug follows its name:

```rs title="src/admin/resources/products.rs" preview="A Name of Aria Wireless Headphones and the matching Slug aria-wireless-headphones."
TextInput::new(Product::name),
TextInput::new(Product::slug)
    .derive_from(Product::name, Derive::Slug)
    .required()
    .unique(),
```

The slug stops following the name as soon as someone edits it. On the edit page, a saved slug that differs from the name's stays as it is. So does one that the edit page [disables](fields.md#preventing-changes). The server validates the slug like any other value.

To combine several fields, use `derive_from_template`. Each `{}` takes the value of the next field, in order:

```rs title="src/admin/resources/listings.rs" preview="Brand Aria and Name Wireless Headphones combined into the Title Aria Wireless Headphones."
use halogen::form::{Form, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ListingInput {
    name: String,
    brand: String,
    title: String,
}

pub fn form(form: Form<ListingInput>) -> Form<ListingInput> {
    form.components((
        TextInput::new(ListingInput::brand),
        TextInput::new(ListingInput::name),
        TextInput::new(ListingInput::title)
            .derive_from_template((ListingInput::brand, ListingInput::name), "{} {}"),
    ))
}
```

Use one `{}` for each field. A field without a value adds nothing. To write a brace in the result, use `{{` or `}}`.

## Setting a default value

You may fill in the create page using `default`:

```rs title="src/admin/resources/customers.rs" preview="A Country input filled with United States on the create page."
TextInput::new(Customer::country).default("United States"),
```

If the value depends on who opens the form, pass a function to `default_with`:

```rs title="src/admin/resources/orders.rs"
TextInput::new(Order::notes)
    .default_with(async |user: &User| Ok(format!("Taken by {}", user.name))),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A text input also has the [methods fields share](fields.md), [validation rules](validation.md) and [form actions](form-actions.md).

| Option | Method | Does |
|---|---|---|
| Input | `TextInput::new` | Edit a value on one line. |
| Contact details | `email`, `tel`, `url` | Check the format and suggest a keyboard. |
| Numbers | `numeric`, `integer` | Require a number or a whole number. |
| Bounds | `min_value`, `max_value` | Set inclusive limits. |
| Increments | `step`, `multiple_of` | Choose the arrow step or check multiples on the server. |
| Comparisons | `gt`, `gte`, `lt`, `lte` | Compare two numbers. |
| Currency | `money` | Read and format a local amount. |
| Minor units | `minor_units` | Edit an amount stored in cents. |
| Masks | `mask`, `Pattern::new` | Use fixed separators or a text pattern. |
| Passwords | `password`, `revealable`, `current_password` | Mask, reveal or verify a password. |
| Secrets | `Secret::new`, `is_empty`, `expose` | Wrap, check or read a secret. |
| Text | `prefix`, `suffix` | Show text outside the value. |
| Icons | `prefix_icon`, `suffix_icon` | Show an icon inside either end. |
| Clipboard | `copyable` | Add a copy button. |
| Merge tags | `merge_tags`, `rich_content::fill_merge_tags` | Insert values to fill in later. |
| Suggestions | `datalist` | Offer values without limiting the choices. |
| Keyboard | `autocapitalize`, `autocomplete` | Suggest capitalization or autofill. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | Remove characters or keep surrounding spaces. |
| Derived values | `derive_from`, `derive_from_template` | Fill from one or more fields. |
| Initial value | `default`, `default_with` | Prefill the create page. |
