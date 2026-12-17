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

`TextInput` edits one line of text, a number, an address or a password.

## Usage

`form.NewTextInput` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/1]{meta='title="admin/customers.go"'}

**Binds to:** a field of text, of a signed or unsigned integer type, of `float32` or `float64`, a `numeric.Decimal`, a `uuid.UUID`, a `netip.Addr` or a [`form.Secret`](#secret), a type defined over text or a number, such as a `string` enum, and a pointer to any of them for a nullable column. Go's compiler refuses a field of another type, since `NewTextInput` takes a `*V` whose `V` satisfies `form.Scalar`.

**Checked at boot:** what the setters ask of the column. A text column refuses `MinValue`, `MaxValue`, `Step`, `MultipleOf` and the comparisons with another field. A number column refuses `Email`, `Password`, `Tel`, `URL`, `IP`, `IPv4`, `IPv6` and `UUID`. `Revealable` and `CurrentPassword` need `Password` or a `form.Secret` field. A `crypt.Encrypted` column takes no field at all, since its value never leaves the server. The server binds the input into the column's type before it validates it.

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
| [Email addresses](#email) | `Email` | None | Requests email entry and validates its syntax on the server. |
| [Telephone numbers](#tel) | `Tel` | None | Requests a telephone keypad and validates the number's shape. |
| [Web addresses](#url) | `URL` | None | Requests URL entry and requires an `http` or `https` address on the server. |
| [Password entry](#password) | `Password` | None | Masks the typed text and leaves the stored value out of the edit page. |
| [Password visibility](#revealable) | `Revealable` | None | Adds a button that shows and hides the typed password. |
| [Current password verification](#current_password) | `CurrentPassword` | None | Checks a filled value against the saving user's password. |
| [Locale-aware currency](#money) | `Money` | `string`, an ISO 4217 code | Shows a number as currency in the request's formatting locale and submits the amount. |
| [Numeric text](#numeric) | `Numeric` | None | Requests a numeric keyboard and requires numeric text. |
| [Whole numbers](#integer) | `Integer` | None | Requires a whole number and steps by one. |
| [Minimum value](#min_value) | `MinValue` | `float64` | Sets an inclusive lower bound, which the server checks as well as the control. |
| [Maximum value](#max_value) | `MaxValue` | `float64` | Sets an inclusive upper bound, which the server checks as well as the control. |
| [Movement increment](#step) | `Step` | `float64` | Sets the amount that one move of the control adds or takes away. |
| [Required multiples](#multiple_of) | `MultipleOf` | A number | Requires a multiple of the divisor on the server. |
| [Greater than another field](#gt) | `GT` | A pointer to another number field | Requires a number greater than the other field's. |
| [At least another field](#gte) | `GTE` | A pointer to another number field | Requires a number greater than or equal to the other field's. |
| [Less than another field](#lt) | `LT` | A pointer to another number field | Requires a number less than the other field's. |
| [At most another field](#lte) | `LTE` | A pointer to another number field | Requires a number less than or equal to the other field's. |
| [Leading text](#prefix) | `Prefix` | `string` or an `i18n.Label` | Shows text before the control, outside the submitted value. |
| [Trailing text](#suffix) | `Suffix` | `string` or an `i18n.Label` | Shows text after the control, outside the submitted value. |
| [Leading icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Draws an icon before the value, after any leading text. |
| [Trailing icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Draws an icon after the value, before any trailing text. |
| [Copy button](#copyable) | `Copyable` | None | Adds a button that copies the value to the clipboard. |
| [Leading server action](#prefix_action) | `PrefixAction` | `action.NewFormAction(...)` | Places a form action inside the box, before the input. |
| [Trailing server action](#suffix_action) | `SuffixAction` | `action.NewFormAction(...)` | Places a form action inside the box, after the input. |
| [Leading browser action](#prefix_client_action) | `PrefixAction` | A client action | Places a client action inside the box, before the input. |
| [Trailing browser action](#suffix_client_action) | `SuffixAction` | A client action | Places a client action inside the box, after the input, such as one that derives a slug from a name. |
| [Input masks](#mask) | `Mask` | `schema.Mask` | Writes a sum with fixed separators, or text of a fixed shape. |
| [Suggested text](#datalist) | `Datalist` | `...string` | Suggests values while accepting others. |
| [Touch-keyboard capitalization](#autocapitalize) | `Autocapitalize` | `schema.Autocapitalize` | Asks a touch keyboard for words, sentences, characters or no capitals. |
| [Browser autofill](#autocomplete) | `Autocomplete` | `schema.Autocomplete` | Names what the browser may fill the input with. |
| [Whitespace removal](#trim) | `Trim` | None | Removes the whitespace around the text before validation. |
| [Preserved whitespace](#without_trim) | `WithoutTrim` | None | Keeps the whitespace around the text, whatever the panel's `FormDefaults` say. |
| [Character removal](#strip_characters) | `StripCharacters` | `...string` | Removes each of the characters before trimming and validation. |
| [Derived text](#derive_from) | `DeriveFrom` | A pointer to another field, a `schema.DeriveTransform` | Fills the text from another field as the user types it. |
| [Text from a template](#derive_from_template) | `DeriveFromTemplate` | A template and pointers to fields | Combines several fields in a template. |
| [Initial value](#default) | `Default` | A value of the column's type | Starts the create page with a value, which a create also writes when the request leaves the field out. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the create page's value out for the request, such as from its user. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`. [Validation rules](validation-rules.md#text-rules) lists the text's `MaxLength`, `MinLength` and `Regex`, and `IP`, `IPv4`, `IPv6` and `UUID`, which require an address or a UUID in a text column. `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Kinds of input

The column chooses numeric or text entry. A `uuid.UUID` column requires a UUID, which the browser checks too, and a `netip.Addr` column an IPv4 or IPv6 address, with no setter. These setters refine the keyboard and add validation for particular values.

### Email addresses [#email]

`Email` requests email entry and validates the address's syntax on the server. It needs a text column.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/3]{meta='title="admin/customers.go"'}

[`TextInput.Email` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Email)

### Telephone numbers [#tel]

`Tel` requests a telephone keypad and validates the number's shape: a leading plus, groups of digits, parentheses, spaces, dots, slashes and dashes.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/4]{meta='title="admin/customers.go"'}

[`TextInput.Tel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Tel)

### Web addresses [#url]

`URL` requests URL entry and requires an `http` or `https` address on the server. The field below writes an input struct that an action's modal collects, through the action's `Definition.Schema`:

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/5]{meta='title="admin/suppliers.go"'}

[`TextInput.URL` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.URL)

### Password entry [#password]

`Password` masks the typed text and never fills the input with the record's value. Its column may be tagged `json:"-"`, as a password's hash is, so that neither the record's JSON nor the page's props carry it. A blank submission isn't written, so leaving the field empty on the edit page keeps the current password. A password keeps its whitespace, whatever the trimming, and stays out of the form's remembered drafts. The team member's password below is required on create, at least 12 characters long:

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/6]{meta='title="admin/team.go"'}

[`TextInput.Password` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Password)

### Password visibility [#revealable]

`Revealable` adds a button that shows and hides the typed password. It needs `Password` or a `form.Secret` field, without which the boot stops.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/7]{meta='title="admin/team.go"'}

[`TextInput.Revealable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Revealable)

### Current password verification [#current_password]

`CurrentPassword` checks a filled value against the password of the user who saves the form, once the rest of the input is valid, and never writes it. A wrong one fails with "The password is incorrect." A resource's form, a schema page and a record page check it, and an action's modal doesn't. A user has five tries a minute, which a Precognition request doesn't spend. Add `Required` to refuse an empty value. It needs `Password`, and asks the browser for the current password.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/8]{meta='title="admin/account.go"'}

[`TextInput.CurrentPassword` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.CurrentPassword)

### Secrets [#secret]

`form.Secret` is text that a form takes and never shows back, such as a payment gateway's key. A text input over a `form.Secret` field is a password without a `Password` call: it masks the typed text, the page never sends the value to the browser, and a blank input keeps the value that the form started from. The [activity log](../resources/activity-log.md#keep-a-secret-out) stores `[redacted]` in its place. A `*form.Secret` field holds no key until one is typed.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/payment-gateway-key]{meta='title="admin/settings.go"'}

`form.NewSecret` wraps a text, `Expose` returns it to the code that needs it, such as the gateway's client, and `IsZero` tells whether it holds any. Printed with `%v` or `%s` it reads `[redacted]`, and `form.Secret([redacted])` with `%#v`, so a log line can't print it. Its JSON Schema is `{"type":"string","writeOnly":true}`, and an action's modal that `FillFunc` fills leaves it out.

The JSON Schema of the data keeps a `form.Secret` `writeOnly` wherever the data holds one: behind a pointer, in a nested struct, a slice of structs or a map such as `map[string]form.Secret`, since it follows the types, so a store that finds its secrets by the schema misses none.

A `form.Secret` belongs to the data of a schema page, an action's modal or a page store. It marshals as its plain text, so whatever keeps it decides how to protect it. A model keeps a secret in a [`crypt.Encrypted`](https://laravel.com/go/docs/0.x/encryption#encrypting-model-columns) column of Laravel for Go, which the database stores encrypted, which refuses to encode as JSON and which the log redacts. That column takes no field, so a page's store or an action's handler writes it from a `form.Secret`, as [the settings' store](../pages/schema-pages.md#read-and-save-through-a-store) does.

A table's rows are what its list, the HTTP API and the MCP server read, so the row of a [record store](../resources/record-stores.md) or of a page's [table source](../tables/custom-data.md) holds no `form.Secret`. The boot refuses one, with a problem that names its field:

```text
its rows hold a form.Secret in Key, which the lists, the API and MCP read: keep the secret in the store, out of its rows
```

[`form.Secret` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Secret)

## Numbers

A number column takes numeric entry with no setter: a whole number on an integer column, and a number on a float or a `numeric.Decimal` column. A decimal stays text that reads as a number, so that no float rounds its digits. An integer past what a JavaScript number holds exactly, 2^53 - 1 either way, reaches the browser as its text and comes back as text, which the server reads into the column's type. An unsigned column refuses a negative number, and any integer column a number outside its type's range. A non-nullable number column writes 0 for an empty input, so add `Required` or a `Default` where 0 isn't what an empty input means.

### Numeric text [#numeric]

`Numeric` requests a numeric keyboard and requires numeric text. A text column keeps its text.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/9]{meta='title="admin/shipping.go"'}

[`TextInput.Numeric` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Numeric)

### Whole numbers [#integer]

`Integer` requires a whole number and steps by one. A text column still stores text, which keeps an identifier's leading zeros, as a postal code's:

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/10]{meta='title="admin/addresses.go"'}

[`TextInput.Integer` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Integer)

### Minimum value [#min_value]

`MinValue` sets an inclusive lower bound, which the server checks as well as the control. The stock below takes zero units and refuses a negative count:

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/11]{meta='title="admin/products.go"'}

[`TextInput.MinValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MinValue)

### Maximum value [#max_value]

`MaxValue` sets an inclusive upper bound, which the server checks as well as the control.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/12]{meta='title="admin/products.go"'}

[`TextInput.MaxValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MaxValue)

### Movement increment [#step]

`Step` sets the amount that one move of the control adds or takes away. Only the browser checks it, and `MultipleOf` requires multiples on the server.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/13]{meta='title="admin/products.go"'}

[`TextInput.Step` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Step)

### Required multiples [#multiple_of]

`MultipleOf` requires a multiple of the divisor on the server. The control steps by the divisor too, unless `Step` sets another increment.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/14]{meta='title="admin/products.go"'}

[`TextInput.MultipleOf` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.MultipleOf)

### Greater than another field [#gt]

`GT` requires a number greater than another field's, a pointer to a number field of the same form. A field that isn't a number, on either side, stops the boot.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/15]{meta='title="admin/sales.go"'}

[`TextInput.GT` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.GT)

### At least another field [#gte]

`GTE` requires a number greater than or equal to another number field's.

[`TextInput.GTE` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.GTE)

### Less than another field [#lt]

`LT` requires a number less than another number field's. Equal prices fail:

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/16]{meta='title="admin/sales.go"'}

[`TextInput.LT` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.LT)

### At most another field [#lte]

`LTE` requires a number less than or equal to another number field's.

[`TextInput.LTE` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.LTE)

## Look

These setters change how the control looks and leave the stored value alone. The text around it takes words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Leading text [#prefix]

`Prefix` shows text before the control, which the submitted value leaves out.

::include[../../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/17]{meta='title="admin/orders.go"'}

[`TextInput.Prefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Prefix)

### Trailing text [#suffix]

`Suffix` shows text after the control, which the submitted value leaves out.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/18]{meta='title="admin/products.go"'}

[`TextInput.Suffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Suffix)

### Leading icon [#prefix_icon]

`PrefixIcon` draws an icon before the value, after any leading text.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/19]{meta='title="admin/customers.go"'}

[`TextInput.PrefixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.PrefixIcon)

### Trailing icon [#suffix_icon]

`SuffixIcon` draws an icon after the value, before any trailing text.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/20]{meta='title="admin/customers.go"'}

[`TextInput.SuffixIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.SuffixIcon)

### Copy button [#copyable]

`Copyable` adds a button that copies the value to the clipboard.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/21]{meta='title="admin/customers.go"'}

[`TextInput.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Copyable)

## Actions in the box

An action in the box works on the form's unsaved values. A [form action](form-actions.md) runs on the server, authorized by its type. A client action runs in the browser, with no request.

### Leading server action [#prefix_action]

`PrefixAction` with `action.NewFormAction` places a form action inside the box, before the input. It changes the form's unsaved state, and the resource's save writes the change.

[`TextInput.PrefixAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.PrefixAction)

### Trailing server action [#suffix_action]

`SuffixAction` places a form action inside the box, after the input. A form action is a type that implements `action.Form[M, U]`: its `Authorize` runs before its `Handle`, which reads and sets the form's values through the `form.State` it receives.

::include[../../../go/examples/shop/docs/forms/text-input/admin/normalize_sku.go#forms/text-input/22]{meta='title="admin/normalize_sku.go"'}

[`TextInput.SuffixAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.SuffixAction)

### Leading browser action [#prefix_client_action]

`PrefixAction` with a client action, from `action.NewSetClientAction` or `action.NewCopyClientAction`, places it inside the box, before the input. A value that it sets still passes validation on save.

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

### Trailing browser action [#suffix_client_action]

`SuffixAction` with a client action places it inside the box, after the input, such as one that derives the slug from the name again:

::include[../../../go/examples/shop/docs/forms/text-input/admin/generate_slug.go#forms/text-input/23]{meta='title="admin/products.go"'}

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

## Typing

These setters help the user type, and the server's validation decides whether it accepts the value.

### Locale-aware currency [#money]

`Money` shows a number as currency in the request's formatting locale and submits the amount. A code that isn't three ASCII letters stops the boot. Input that doesn't read as a number fails validation rather than becoming zero.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/24]{meta='title="admin/products.go"'}

[`TextInput.Money` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Money)

### Input masks [#mask]

`Mask` takes a `schema.Mask`: its `Money` writes a sum on a number column with fixed separators, and its `Pattern` writes text of a fixed shape, in which `9` stands for a digit, `a` for a letter and `*` for either. The server requires a pattern to be filled whole.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/25]{meta='title="admin/products.go"'}

[`TextInput.Mask` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Mask)

### Suggested text [#datalist]

`Datalist` suggests values as the user types and accepts values outside the list. To keep the user to declared choices, use a [select](select.md).

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/26]{meta='title="admin/customers.go"'}

[`TextInput.Datalist` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Datalist)

### Touch-keyboard capitalization [#autocapitalize]

`Autocapitalize` asks a touch keyboard for `schema.AutocapitalizeWords`, `AutocapitalizeSentences`, `AutocapitalizeCharacters` or `AutocapitalizeNone`. It guides typing and doesn't change the stored text.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/27]{meta='title="admin/customers.go"'}

[`TextInput.Autocapitalize` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autocapitalize)

### Browser autofill [#autocomplete]

`Autocomplete` names the value with an HTML autocomplete token, such as `schema.AutocompleteCountryName`. A password asks for `new-password` unless it sets another, and `schema.AutocompleteOff` asks for no autofill.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/28]{meta='title="admin/customers.go"'}

[`TextInput.Autocomplete` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autocomplete)

## Cleaning the value

Cleaning runs before a form validates its input, a resource's form and an action's modal alike. [Form values and their lifecycle](form-state.md) separates cleaning, binding and persistence.

### Whitespace removal [#trim]

`Trim` removes the whitespace around the text before validation, which a text field does unless the panel's `FormDefaults` say `WithoutTrim`. A nullable column's text that nothing is left of becomes nil, and a password keeps its spaces.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/29]{meta='title="admin/customers.go"'}

[`TextInput.Trim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Trim)

### Preserved whitespace [#without_trim]

`WithoutTrim` keeps the whitespace around this field's text, whatever the panel's `FormDefaults` say.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/30]{meta='title="admin/gifts.go"'}

[`TextInput.WithoutTrim` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.WithoutTrim)

### Character removal [#strip_characters]

`StripCharacters` removes every occurrence of each character before trimming and validation. Each call adds to the earlier ones.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/31]{meta='title="admin/customers.go"'}

[`TextInput.StripCharacters` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.StripCharacters)

## Filling from other fields

A derived field follows its sources until the user edits it. [Transform values on the way in and out](transforming-values.md) covers what happens on save.

### Derived text [#derive_from]

`DeriveFrom` fills the text from another field with `schema.DeriveTransformSlug`, `DeriveTransformCopy`, `DeriveTransformLowercase`, `DeriveTransformUppercase` or `DeriveTransformTrim`. An edit by hand stops the derivation in the browser. The derived text still passes the field's rules, such as a required and unique slug.

::include[../../../go/examples/shop/docs/forms/text-input/admin/products.go#forms/text-input/32]{meta='title="admin/products.go"'}

[`TextInput.DeriveFrom` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DeriveFrom)

### Text from a template [#derive_from_template]

`DeriveFromTemplate` combines fields in a template, each `{}` taking the next field, and `{{` and `}}` write a brace. A template whose `{}` don't match its fields stops the boot.

::include[../../../go/examples/shop/docs/forms/text-input/admin/inputs.go#forms/text-input/33]{meta='title="admin/listings.go"'}

[`TextInput.DeriveFromTemplate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DeriveFromTemplate)

## Defaults

A default fills the create page and the writable fields that a create's request leaves out. It never replaces a value on the edit page.

### Initial value [#default]

`Default` sets the create page's value, which a create also writes when the request leaves the field out. The edit page shows the stored value. A value that isn't of the column's type stops the boot.

::include[../../../go/examples/shop/docs/forms/text-input/admin/customers.go#forms/text-input/34]{meta='title="admin/customers.go"'}

[`TextInput.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the create page's value out for the request, whose user `auth.User` reads from the context. Its `V` must be the column's type or the type a nullable column points to, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both.

::include[../../../go/examples/shop/docs/forms/text-input/admin/orders.go#forms/text-input/35]{meta='title="admin/orders.go"'}

[`TextInput.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.DefaultFunc)

## Testing

Submit an accepted value and a rejected value, then read the record again to check what was saved. A form post from the create page goes on to the new record's edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectContains`, and `AssertDatabaseHas` reads the row:

::include[../../../go/examples/shop/docs/forms/text-input/tests/customers_test.go#forms/text-input/36]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test forms](../testing/forms.md)
