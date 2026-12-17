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

`TextInput` is a field that edits one line: text, a number, a UUID, an IP address, a password or a [secret](#secret).

## Usage

`form.NewTextInput` takes a pointer to a field of the probe that the resource's form function receives. The customer's name and country are required and have length limits. The email address is required and unique among customers. The phone is optional, takes 32 characters at most and has a copy button. The table makes the customer's name searchable.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/1]{meta='title="admin/customers.go"'}

**Binds to:** a field of text, of a signed or unsigned integer type, of `float32` or `float64`, a `numeric.Decimal`, a `uuid.UUID`, a `netip.Addr` or a [`form.Secret`](#secret), or a pointer to one for a nullable column. A type defined over text or a number, such as a `string` enum, binds too. Go's compiler refuses a field of another type, since `NewTextInput` takes a `*V` whose `V` satisfies `form.Scalar`. The column chooses the control: a number column asks for a number, a `uuid.UUID` column requires a UUID, and a `netip.Addr` column an IPv4 or IPv6 address.

**Checked at boot:** what the setters ask of the column.

- A text column refuses `MinValue`, `MaxValue`, `Step`, `MultipleOf` and the comparisons with another field.
- A number column refuses `Password` and the text rules, such as `Email`, `Tel`, `URL`, `Regex`, `IP` and `UUID`.
- `Revealable` and `CurrentPassword` need `Password` or a `form.Secret` field.
- A `crypt.Encrypted` column takes no field at all, since its value never leaves the server.

<details>
<summary>Boot error</summary>

For Shop with a minimum value on a customer's name, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the name field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email addresses](#email) | `Email` | None | Requires an email address and asks the browser for one. |
| [Telephone numbers](#tel) | `Tel` | None | Requires a phone number and shows a telephone keypad. |
| [Web addresses](#url) | `URL` | None | Requires an `http` or `https` URL. |
| [Password entry](#password) | `Password` | None | Masks the input and never fills it with the stored value. |
| [Password visibility](#revealable) | `Revealable` | None | Adds a button that shows and hides the typed password. |
| [Current password verification](#current_password) | `CurrentPassword` | None | Checks a filled value against the saving user's password. |
| [Secrets](#secret) | A `form.Secret` field | None | Masks a key that no page shows back. |
| [Numeric text](#numeric) | `Numeric` | None | Requires text that reads as a number. |
| [Whole numbers](#integer) | `Integer` | None | Requires a whole number. |
| [Minimum value](#min_value) | `MinValue` | `float64` | Sets an inclusive lower bound. |
| [Maximum value](#max_value) | `MaxValue` | `float64` | Sets an inclusive upper bound. |
| [Movement increment](#step) | `Step` | `float64` | Sets how far the Up and Down keys move the value. |
| [Required multiples](#multiple_of) | `MultipleOf` | A number | Requires a multiple of the divisor. |
| [Greater than another field](#gt) | `GT` | A pointer to another number field | Requires a greater number than that field's. |
| [At least another field](#gte) | `GTE` | A pointer to another number field | Requires an equal or greater number. |
| [Less than another field](#lt) | `LT` | A pointer to another number field | Requires a smaller number than that field's. |
| [At most another field](#lte) | `LTE` | A pointer to another number field | Requires an equal or smaller number. |
| [Leading text](#prefix) | `Prefix` | `string` or an `i18n.Label` | Shows text before the input. |
| [Trailing text](#suffix) | `Suffix` | `string` or an `i18n.Label` | Shows text after the input. |
| [Leading icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Shows an icon before the value. |
| [Trailing icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Shows an icon after the value. |
| [Copy button](#copyable) | `Copyable` | None | Adds a button that copies the value. |
| [Leading server action](#prefix_action) | `PrefixAction` | `action.NewFormAction(...)` | Places a form action at the start of the box. |
| [Trailing server action](#suffix_action) | `SuffixAction` | `action.NewFormAction(...)` | Places a form action at the end of the box. |
| [Leading browser action](#prefix_client_action) | `PrefixAction` | A client action | Places a browser action at the start of the box. |
| [Trailing browser action](#suffix_client_action) | `SuffixAction` | A client action | Places a browser action at the end of the box. |
| [Locale-aware currency](#money) | `Money` | `string`, an ISO 4217 code | Reads and shows an amount in the request's formatting locale. |
| [Input masks](#mask) | `Mask` | `schema.Mask` | Writes what is typed through fixed separators or a fixed shape. |
| [Suggested text](#datalist) | `Datalist` | `...string` | Suggests values and accepts others. |
| [Touch-keyboard capitalization](#autocapitalize) | `Autocapitalize` | `schema.Autocapitalize` | Asks a touch keyboard to capitalize. |
| [Browser autofill](#autocomplete) | `Autocomplete` | `schema.Autocomplete` | Names what the browser may fill in. |
| [Whitespace removal](#trim) | `Trim` | None | Trims the text whatever the panel's `FormDefaults` say. |
| [Preserved whitespace](#without_trim) | `WithoutTrim` | None | Keeps the whitespace around the text. |
| [Character removal](#strip_characters) | `StripCharacters` | `...string` | Removes characters before validation. |
| [Derived text](#derive_from) | `DeriveFrom` | A pointer to another field and a `schema.DeriveTransform` | Fills the text from another field. |
| [Text from a template](#derive_from_template) | `DeriveFromTemplate` | A template and pointers to fields | Fills the text from several fields. |
| [Initial value](#default) | `Default` | A value of the column's type | Starts the create page with a value. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the create page's value out for the request. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `Required`. [Validation rules](validation-rules.md#text-rules) lists the text rules, such as `MaxLength`, `Regex` and `UUID`, with their messages, and `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Kinds of input

The column chooses numeric or text entry. These setters ask the browser for a keyboard and add a server rule for one kind of text. Each needs a text column.

### Email addresses [#email]

`Email` asks the browser for an email address and checks its syntax on the server. This customer field is also required and unique.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}

[`TextInput.Email` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Email)

### Telephone numbers [#tel]

`Tel` shows a telephone keypad and checks the number's shape with Filament's pattern. It takes leading plus signs, up to four digits that parentheses may enclose, then digits, spaces, dots, slashes and dashes. This field also takes 32 characters at most.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/4]{meta='title="admin/customers.go"'}

[`TextInput.Tel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Tel)

### Web addresses [#url]

`URL` shows a keyboard for an address and requires an `http` or `https` URL. The field below writes an input struct that an action's modal collects, through the action's `Definition.Schema`. Its website is a pointer, so the rule checks a filled one, and the form limits it to 255 characters.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/5]{meta='title="admin/suppliers.go"'}

[`TextInput.URL` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.URL)

### Password entry [#password]

`Password` masks the input and never fills it with the stored value. A blank password isn't written, so leaving it empty on the edit page keeps the current one. Its column may be tagged `json:"-"`, as a password's hash is, so that neither the record's JSON nor the page's props carry it. A password keeps the whitespace around it, and stays out of the form's [drafts](drafts-and-autosave.md). The browser offers a new password unless `Autocomplete` names another token.

The team member's password below is required on create, with 12 characters at least, and the user may reveal it.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/6]{meta='title="admin/team.go"'}

[`TextInput.Password` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Password)

### Password visibility [#revealable]

`Revealable` adds a button that shows and hides the typed password. Without `Password` or a `form.Secret` field, the boot stops with `the password field reveals a password that it doesn't mask: call Password before Revealable`.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/7]{meta='title="admin/team.go"'}

[`TextInput.Revealable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Revealable)

### Current password verification [#current_password]

`CurrentPassword` checks a filled value against the password of the user who saves the form, and never writes it. The check runs once the rest of the input is valid, and the browser offers the saved password. A wrong one fails with **The password is incorrect.** It needs `Password` or a `form.Secret` field.

Each check spends one of the user's five tries a minute, which the panel's password change shares, and one past them answers `429`. A Precognition request spends none. A resource's form, a schema page and a record page check the field, and an action's modal doesn't. A blank value isn't checked, so add `Required` to refuse one.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/8]{meta='title="admin/account.go"'}

[`TextInput.CurrentPassword` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.CurrentPassword)

### Secrets [#secret]

`form.Secret` is text that a form takes and never shows back, such as a payment gateway's key. A text input over a `form.Secret` field is a password without a `Password` call. It masks the typed text, the page never sends the value to the browser, and a blank input keeps the value that the form started from. The [activity log](../resources/activity-log.md#keep-a-secret-out) stores `[redacted]` in its place. A `*form.Secret` field holds no key until one is typed.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/payment-gateway-key]{meta='title="admin/settings.go"'}

`form.NewSecret` wraps a text, and `Expose` returns it to the code that needs it, such as the gateway's client. `IsZero` tells whether it holds any. Printed with `%v` or `%s` it reads `[redacted]`, and `form.Secret([redacted])` with `%#v`, so a log line can't print it. Its JSON Schema is `{"type":"string","writeOnly":true}`, and an action's modal that `FillFunc` fills leaves it out.

The JSON Schema of the data keeps a `form.Secret` `writeOnly` wherever the data holds one. That covers a pointer, a nested struct, a slice of structs and a map such as `map[string]form.Secret`, since the schema follows the types. A store that finds its secrets by the schema misses none.

A `form.Secret` belongs to the data of a schema page, an action's modal or a page store. It marshals as its plain text, so whatever keeps it decides how to protect it. A model keeps a secret in a [`crypt.Encrypted`](https://laravel.com/go/docs/0.x/encryption#encrypting-model-columns) column of Laravel for Go. The database stores that column encrypted, it refuses to encode as JSON, and the log redacts it. It takes no field, so a page's store or an action's handler writes it from a `form.Secret`, as [the settings' store](../pages/schema-pages.md#read-and-save-through-a-store) does.

A table's rows are what its list, the HTTP API and the MCP server read. The row of a [record store](../resources/record-stores.md) or of a page's [table source](../tables/custom-data.md) holds no `form.Secret`, and the boot refuses one with a problem that names its field:

```text
its rows hold a form.Secret in Key, which the lists, the API and MCP read: keep the secret in the store, out of its rows
```

[`form.Secret` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Secret)

## Numbers

A number column asks for a number with no setter: a whole one on an integer column, and any on a float or a `numeric.Decimal` column. A decimal stays text that reads as a number, so that no float rounds its digits. An integer past what a JavaScript number holds exactly, 2^53 - 1 either way, travels as its text both ways. A value outside the column's type, such as a negative number in an unsigned column, fails validation.

An empty number input sends `null`. A number column that isn't a pointer is therefore required, unless the field has a `Default`.

`MinValue`, `MaxValue` and `Step` take a `float64` whatever the column's number type.

### Numeric text [#numeric]

`Numeric` requires text that reads as a number and shows a keyboard for one. A number column does it without the call. The weight below stays a `string`, which keeps the number as the user typed it.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/9]{meta='title="admin/shipping.go"'}

[`TextInput.Numeric` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Numeric)

### Whole numbers [#integer]

`Integer` requires a whole number, and the input then steps by one. An integer column does it without the call. The postal code below is a `string` of exactly five characters, which keeps a code's leading zeros.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/10]{meta='title="admin/addresses.go"'}

[`TextInput.Integer` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Integer)

### Minimum value [#min_value]

`MinValue` sets an inclusive lower bound, which the control and the server both apply. The stock takes zero units and refuses a negative count.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/11]{meta='title="admin/products.go"'}

[`TextInput.MinValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MinValue)

### Maximum value [#max_value]

`MaxValue` sets an inclusive upper bound. The price takes zero to 10,000 dollars.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/12]{meta='title="admin/products.go"'}

[`TextInput.MaxValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MaxValue)

### Movement increment [#step]

`Step` sets how far the Up and Down keys move the value, here a cent. Only the browser applies it, and `MultipleOf` checks multiples on the server.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/13]{meta='title="admin/products.go"'}

[`TextInput.Step` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Step)

### Required multiples [#multiple_of]

`MultipleOf` requires a multiple of the divisor on the server. The control steps by the divisor too, unless `Step` sets another increment. This stock takes zero or more units in packs of six.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/14]{meta='title="admin/products.go"'}

[`TextInput.MultipleOf` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MultipleOf)

### Greater than another field [#gt]

`GT` requires a number greater than another field's, a pointer to a field whose input the same form holds. A field that isn't a number, on either side, stops the boot. The regular price below must exceed the sale price, so add the sale price's input beside it.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/15]{meta='title="admin/sales.go"'}

[`TextInput.GT` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.GT)

### At least another field [#gte]

`GTE` accepts an equal number too. Use it when the regular price may equal the sale price.

[`TextInput.GTE` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.GTE)

### Less than another field [#lt]

`LT` puts the comparison on the sale price instead, which must stay below the regular price. Equal prices fail. Add the regular price's input to the same form.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/16]{meta='title="admin/sales.go"'}

[`TextInput.LT` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.LT)

### At most another field [#lte]

`LTE` accepts an equal sale price too.

[`TextInput.LTE` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.LTE)

## Look

Affixes and icons decorate the box and stay out of the submitted value. The text of an affix takes words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Leading text [#prefix]

`Prefix` shows `#` before the order number.

::include[../../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/17]{meta='title="admin/orders.go"'}

[`TextInput.Prefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Prefix)

### Trailing text [#suffix]

`Suffix` shows **units** after the stock count.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/18]{meta='title="admin/products.go"'}

[`TextInput.Suffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Suffix)

### Leading icon [#prefix_icon]

`PrefixIcon` draws an icon before the value, after any prefix text, here `schema.IconMail` before the email address.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/19]{meta='title="admin/customers.go"'}

[`TextInput.PrefixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.PrefixIcon)

### Trailing icon [#suffix_icon]

`SuffixIcon` draws an icon after the value, before any suffix text, here `schema.IconGlobe` after the country.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/20]{meta='title="admin/customers.go"'}

[`TextInput.SuffixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.SuffixIcon)

### Copy button [#copyable]

`Copyable` adds a button that copies the phone number to the clipboard.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/21]{meta='title="admin/customers.go"'}

[`TextInput.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Copyable)

## Actions in the box

An action in the box works on the form's unsaved values, and the user saves what it changes with the form. A [form action](form-actions.md) runs on the server, authorized by its type. A client action runs in the browser, with no request. `PrefixAction` and `SuffixAction` take either.

### Leading server action [#prefix_action]

`PrefixAction` with `action.NewFormAction` places a form action at the start of the box.

[`TextInput.PrefixAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.PrefixAction)

### Trailing server action [#suffix_action]

`SuffixAction` places it at the end of the box. A form action is a type that implements `action.Form[M, U]`. `NormalizeSKU`'s `Authorize` lets admins run it, and runs before its `Handle`. `Handle` writes the SKU in capitals through the `form.State` it receives, and returns `action.None()`.

::include[../../../go/examples/shop/docs/forms/text-input/admin/normalize_sku.go#forms/text-input/22]{meta='title="admin/normalize_sku.go"'}

[`TextInput.SuffixAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.SuffixAction)

### Leading browser action [#prefix_client_action]

`PrefixAction` with a client action places it at the start of the box. `action.NewSetClientAction` fills a field from another as a `schema.DeriveTransform` turns it, and `action.NewCopyClientAction` copies a field's value to the clipboard. The save validates a value that it sets as any other.

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

### Trailing browser action [#suffix_client_action]

`SuffixAction` with a client action places it at the end of the box. **Generate from name** fills the slug from the name with `schema.DeriveTransformSlug` when the user presses the wand button, so place the slug input beside the name's.

::include[../../../go/examples/shop/docs/forms/text-input/admin/generate_slug.go#forms/text-input/23]{meta='title="admin/products.go"'}

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

## Typing

These setters help the user type. The server's rules still decide what the field accepts.

### Locale-aware currency [#money]

`Money("USD")` reads the amount in the request's formatting locale, with its decimal and grouping separators. It groups the amount once the input loses focus, shows the currency's symbol where the locale writes it, and submits the number. Use it on a number column. A code that isn't three ASCII letters stops the boot. Text that the locale can't read fails validation and never becomes zero.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/24]{meta='title="admin/products.go"'}

[`TextInput.Money` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Money)

### Input masks [#mask]

`Mask` takes a `schema.Mask`. Its `Money`, a `schema.MaskMoney`, groups a number column's amount with fixed separators whatever the locale, and the form keeps the number. This one groups thousands with commas and puts two decimal places after a dot.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/25]{meta='title="admin/products.go"'}

Its `Pattern` gives a text column a fixed shape. `9` stands for a digit, `a` for a letter and `*` for either, and any other character stands for itself. The server requires a complete match.

[`TextInput.Mask` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Mask)

### Suggested text [#datalist]

`Datalist` suggests three countries as the user types and accepts any other. Each call adds to the earlier ones. To keep the user to declared choices, use a [select](select.md).

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/26]{meta='title="admin/customers.go"'}

[`TextInput.Datalist` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Datalist)

### Touch-keyboard capitalization [#autocapitalize]

`schema.AutocapitalizeWords` asks a touch keyboard to capitalize each word of the customer's name. The other choices are `AutocapitalizeSentences`, `AutocapitalizeCharacters` and `AutocapitalizeNone`. The server doesn't change the case.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/27]{meta='title="admin/customers.go"'}

[`TextInput.Autocapitalize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autocapitalize)

### Browser autofill [#autocomplete]

`schema.AutocompleteCountryName` tells the browser which saved value it may fill in. `schema.AutocompleteOff` asks for no autofill. A password asks for `new-password` unless it names another token, and `CurrentPassword` asks for `current-password`.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/28]{meta='title="admin/customers.go"'}

[`TextInput.Autocomplete` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autocomplete)

## Cleaning the value

The server cleans the text before the form validates it, in a resource's form and an action's modal alike. It removes the characters that `StripCharacters` names, then trims. [Form values and their lifecycle](form-state.md) separates cleaning, binding and persistence.

### Whitespace removal [#trim]

A text field trims the whitespace around its text unless told otherwise. `Trim` keeps that on when the panel's [`FormDefaults`](field-basics.md#the-panels-form-defaults) say `WithoutTrim`. Whitespace alone becomes nil on a pointer column, and a password keeps its spaces.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/29]{meta='title="admin/customers.go"'}

[`TextInput.Trim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Trim)

### Preserved whitespace [#without_trim]

`WithoutTrim` keeps the whitespace around this field's text, whatever the panel's `FormDefaults` say. The engraving below keeps its spaces as the customer typed them.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/30]{meta='title="admin/gifts.go"'}

[`TextInput.WithoutTrim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.WithoutTrim)

### Character removal [#strip_characters]

`StripCharacters` removes every occurrence of each text before trimming and validation. This phone field drops parentheses, dashes and spaces before the `Tel` rule checks it. Each call adds to the earlier ones.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/31]{meta='title="admin/customers.go"'}

[`TextInput.StripCharacters` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.StripCharacters)

## Filling from other fields

The browser fills a derived field as the user types into its sources, until the user edits it. A field whose value differs from the one it would derive when the page opens, such as a slug edited before, starts as edited. The server validates the derived value as any other. [Transform values on the way in and out](transforming-values.md) covers conversions on save.

### Derived text [#derive_from]

`DeriveFrom` fills the slug from the product's name with `schema.DeriveTransformSlug`, which writes `hello-world` for "Hello, World!". The other transforms are `DeriveTransformCopy`, `DeriveTransformLowercase`, `DeriveTransformUppercase` and `DeriveTransformTrim`. The source is a pointer to a field whose input the same form holds. The derived slug still passes `Required` and `Unique`.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/32]{meta='title="admin/products.go"'}

[`TextInput.DeriveFrom` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DeriveFrom)

### Text from a template [#derive_from_template]

`DeriveFromTemplate` fills the field from a template. Each `{}` takes the next field's value, and `{{` and `}}` write a brace. The listing's title below takes the brand, a space and the name. Add inputs for both sources beside the title.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/33]{meta='title="admin/listings.go"'}

A template whose `{}` don't match the fields one for one, or that holds a lone brace, stops the boot.

[`TextInput.DeriveFromTemplate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DeriveFromTemplate)

## Defaults

A default fills the create page, and a create writes it when the request leaves a writable field out. The edit page shows the stored value.

### Initial value [#default]

`Default` takes a value of the column's type. Another type stops the boot. This customer form starts the country at **United States**, which the user can replace.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/34]{meta='title="admin/customers.go"'}

[`TextInput.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the create page's value out for each request, whose user `auth.User` reads from the context. Its `V` must be the column's type, or the type that a pointer column points to, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both. The order's notes start with **Taken by** and the team member's name.

::include[../../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/35]{meta='title="admin/orders.go"'}

[`TextInput.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DefaultFunc)

## Testing

This test creates a customer as a staff member, with spaces around the name. A post from the create page goes on to the new record's edit page, which `AssertRedirectContains` checks, and `AssertDatabaseHas` finds the trimmed name. [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) covers both assertions, and [Test forms](../testing/forms.md) the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/text-input/tests/customers_test.go#forms/text-input/36]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test forms](../testing/forms.md)
