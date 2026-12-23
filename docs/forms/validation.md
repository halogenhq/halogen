---
title: Validation
description: Check what your team enters, from simple text rules to checks against the database.
type: reference
related:
  - forms/fields
  - forms/conditional-fields
  - resources/lifecycle-hooks
  - testing/resources
---

## Introduction

You add validation rules to the fields themselves. The same rules apply when creating a record and when editing one:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/1]{meta='title="src/admin/resources/products.rs" preview="A Price of -5.00 with an error below it saying it must be at least 0."'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/1]{meta='title="app/Admin/ProductResource.php"'}

If a value breaks a rule, Halogen saves nothing and shows the error under the field. The server checks every rule. The browser also checks many of them, so your team often sees a mistake before sending the form.

To require a value on every form, on one page or under a condition, see [requiring a value](fields.md#requiring-a-value). Some fields have rules of their own, such as the bounds of a [number](text-input.md), the interval of a [date](date-time-picker.md), the number of [choices](select.md), the size of a [file](file-upload.md) or the format of a [color](color-picker.md).

## Requiring a value depending on another field [#validation-rules]

You may require a field when another one holds a given value using :rust[`required_if`]:go[`RequiredIf`]:php[`requiredIf`]. In this example, a shipped order needs its shipping date:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/2]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status and an empty Shipped at picker with a required asterisk."'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/2]{meta='title="app/Admin/OrderResource.php"'}

The asterisk appears as soon as someone selects "Shipped", and the server applies the same rule.

If the field is required for every value except one, use :rust[`required_unless`]:go[`RequiredUnless`]:php[`requiredUnless`]. Here every product except a draft needs its cost:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/required-unless]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/required-unless]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/required-unless]{meta='title="app/Admin/ProductResource.php"'}

You may call these methods more than once. The field is then required as soon as one of them asks for it. For a condition on several fields, use :rust[`required_when`]:go[`RequiredWhen`]:php[`requiredWhen`] from the [conditional fields](conditional-fields.md#requiring-or-disabling-a-field) page.

### Requiring a value beside another

Sometimes it only matters whether another field is filled. The :rust[`required_with`]:go[`RequiredWith`]:php[`requiredWith`] method requires a value when the other field has one. For example, a sale price needs the date the sale ends:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/required-with]{meta='title="src/admin/resources/products.rs" preview="A Sale price of 199.00 and an empty Sale ends at picker with a required asterisk."'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/required-with]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/required-with]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`required_without`]:go[`RequiredWithout`]:php[`requiredWithout`] method does the opposite. In this example, a product without a description needs keywords instead:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/required-without]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/required-without]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/required-without]{meta='title="app/Admin/ProductResource.php"'}

### Requiring a value beside a switch

If the other field is a [toggle](toggle.md) or a [checkbox](checkbox.md), use :rust[`required_if_accepted`]:go[`RequiredIfAccepted`]:php[`requiredIfAccepted`]. It requires a value while the other field is on:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/required-if-accepted]{meta='title="src/admin/resources/orders.rs" preview="Gift wrap is on, above an empty Gift message with a required asterisk."'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/required-if-accepted]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/required-if-accepted]{meta='title="app/Admin/OrderResource.php"'}

To require the switch itself to be on, use :rust[`accepted`]:go[`Accepted`]:php[`accepted`]. The :rust[`declined`]:go[`Declined`]:php[`declined`] method requires it to be off. You may see both on the [toggle](toggle.md) page.

## Requiring an empty field

You may refuse a value that makes no sense yet using :rust[`prohibited_if`]:go[`ProhibitedIf`]:php[`prohibitedIf`]. For example, a pending order can't have a shipping date:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/prohibited-if]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/prohibited-if]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/prohibited-if]{meta='title="app/Admin/OrderResource.php"'}

To allow a value in one case only, use :rust[`prohibited_unless`]:go[`ProhibitedUnless`]:php[`prohibitedUnless`]. Here only an active product may have a sale price:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/prohibited-unless]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/prohibited-unless]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/prohibited-unless]{meta='title="app/Admin/ProductResource.php"'}

These rules show an error and leave the field on the page. If your team shouldn't see the field at all, [hide it](conditional-fields.md) instead. To refuse every value, use :rust[`prohibited`]:go[`Prohibited`]:php[`prohibited`] without an argument.

### Filling one field or the other

Sometimes your team may fill either of two fields, but never both. The :rust[`prohibits`]:go[`Prohibits`]:php[`prohibits`] method requires the other field to be empty while this one has a value. :rust[In this example, a category has at most one of a color and an image:]:go[In this example, a category has at most one of a color and an image:]:php[In this example, a category has at most one of a color and an icon:]

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/prohibits]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/prohibits]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/prohibits]{meta='title="app/Admin/CategoryResource.php"'}

## Comparing with another field

You may require two fields to differ using :rust[`different`]:go[`Different`]:php[`different`]. For example, keywords that only repeat the name don't help anyone search:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/different]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/different]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/different]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`same`]:go[`Same`]:php[`same`] method takes another field too, and requires both values to match. To ask someone to type an email address twice, use :rust[`confirmed`]:go[`Confirmed`]:php[`confirmed`]. It compares the field with the one whose name ends in `_confirmation`, as shown under [extra inputs](fields.md#extra-inputs).

You may also compare two [numbers](text-input.md#comparing-two-numbers) or two [dates](date-time-picker.md#comparing-with-another-picker). :rust[In a repeater, `distinct` requires a [different value in each item](repeater.md#requiring-different-values). It ignores empty values. The panel doesn't start if you use it outside a repeater or a [builder](builder.md).]:go[In a repeater, `Distinct` requires a [different value in each item](repeater.md#requiring-different-values). It ignores empty values. The panel doesn't start if you use it outside a repeater or a [builder](builder.md).]

## Checking text

These rules belong to the [text input](text-input.md), the [textarea](textarea.md) and the [Markdown editor](markdown-editor.md).

### Limiting the length

You may set the shortest and longest text using :rust[`min_length`]:go[`MinLength`]:php[`minLength`] and :rust[`max_length`]:go[`MaxLength`]:php[`maxLength`]. For an exact number of characters, use :rust[`length`]:go[`Length`]:php[`length`]:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/lengths]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/customers.go#forms/validation/lengths]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/lengths]{meta='title="app/Admin/CustomerResource.php"'}

### Limiting the characters

The :rust[`alpha_dash`]:go[`AlphaDash`]:php[`alphaDash`] method accepts letters, numbers, dashes and underscores. This keeps spaces and symbols out of a product code:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/characters]{meta='title="src/admin/resources/products.rs" preview="An SKU input holding AUD-1001, which takes letters, numbers, dashes and underscores."'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/characters]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/characters]{meta='title="app/Admin/ProductResource.php"'}

For letters and numbers without the dashes, use :rust[`alpha_num`]:go[`AlphaNum`]:php[`alphaNum`]. For letters alone, use :rust[`alpha`]:go[`Alpha`]:php[`alpha`]. If the text goes to a system that doesn't read accents or other scripts, use :rust[`ascii`]:go[`ASCII`]:php[`ascii`].

### Matching a pattern

If your codes have a fixed shape, you may describe it as a regular expression using :rust[`regex`]:go[`Regex`]:php[`regex`]. This one accepts `AUD-1001`:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/pattern]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/pattern]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/pattern]{meta='title="app/Admin/ProductResource.php"'}

:::rust
Start the pattern with `^` and end it with `$`. The browser always checks the whole text, while the server accepts one matching part, so without them the two may disagree. In brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.
:::

:::go
Start the pattern with `^` and end it with `$`. The browser always checks the whole text, while the server accepts one matching part, so without them the two may disagree. In brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.
:::

:::php
Write the pattern without PHP's delimiters. Start it with `^` and end it with `$`. The browser always checks the whole text, while the server accepts one matching part, so without them the two may disagree. In brackets, write a dash as `\-`, or the browser may ignore the pattern. If a pattern isn't valid, the panel doesn't start.
:::

To refuse a pattern, use :rust[`not_regex`]:go[`NotRegex`]:php[`notRegex`]. Only the server checks it.

If you [fill a slug from a name](text-input.md#filling-one-field-from-another), remember that a name may use any script. The following pattern accepts what Halogen writes, such as `tai-nghe-không-dây`:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/slug]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/slug]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/slug]{meta='title="app/Admin/ProductResource.php"'}

### Checking the start and the end

You may require a prefix using :rust[`starts_with`]:go[`StartsWith`]:php[`startsWith`], and refuse an ending using :rust[`doesnt_end_with`]:go[`DoesntEndWith`]:php[`doesntEndWith`]. Each one takes a list, and one match is enough:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/affixes]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/affixes]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/affixes]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`doesnt_start_with`]:go[`DoesntStartWith`]:php[`doesntStartWith`] and :rust[`ends_with`]:go[`EndsWith`]:php[`endsWith`] methods work the same way.

### Allowing or refusing words

If some words are reserved, you may refuse them using :rust[`not_one_of`]:go[`NotOneOf`]:php[`notOneOf`]. For example, the store already has pages at these addresses:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/3]{meta='title="app/Admin/CategoryResource.php"'}

The :rust[`one_of`]:go[`OneOf`]:php[`oneOf`] method accepts the listed words alone. If your team should pick one of them, a [select](select.md) is easier to use.

### Checking a format

For common formats, you don't need to write a pattern. Each of these methods takes no argument:

- :rust[`uuid` and `ulid`]:go[`UUID` and `ULID`]:php[`uuid` and `ulid`] check an identifier.
- :rust[`ip` checks an IP address, and `ipv4` and `ipv6` check one version of it.]:go[`IP` checks an IP address, and `IPv4` and `IPv6` check one version of it.]:php[`ip` checks an IP address, and `ipv4` and `ipv6` check one version of it.]
- :rust[`mac_address`]:go[`MACAddress`]:php[`macAddress`] checks the address of a network device.
- :rust[`json`]:go[`JSON`]:php[`json`] checks that the text is valid JSON.
- :rust[`hex_color`]:go[`HexColor`]:php[`hexColor`] checks a color such as `#1d4ed8`.

For an email address, a phone number or a URL, use the methods of the [text input](text-input.md#asking-for-an-email-address-phone-number-or-url).

## Keeping a value unique [#keep-a-value-unique]

You may refuse a value that another record already has using :rust[`unique`]:go[`Unique`]:php[`unique`]:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/unique]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/unique]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/unique]{meta='title="app/Admin/ProductResource.php"'}

When your team edits a product, Halogen ignores that product, so it may keep its own code.

:::warning
Also add a unique index to the column. Two people may save the same value at the same moment, and only the database can refuse the second one.
:::

If the value only needs to be unique among some records, limit the check using :rust[`unique_where`]:go[`UniqueWhere`]:php[`uniqueWhere`]. Here a category can't take the name of a top-level one:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/4]{meta='title="src/admin/resources/categories.rs" preview="A category named Audio with an error saying a top-level category has this name."'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/4]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/4]{meta='title="app/Admin/CategoryResource.php"'}

### Checking another table

You may look for the value in another model using :rust[`unique_in`]:go[`UniqueIn`]:php[`uniqueIn`]. In this example, a customer can't use the email address of a team member:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/unique-in]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/customers.go#forms/validation/unique-in]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/unique-in]{meta='title="app/Admin/CustomerResource.php"'}

:rust[This also helps on a [page of your own](../panels/custom-pages.md), whose form belongs to no model.]:go[This also helps on a [page of your own](../panels/custom-pages.md), whose form belongs to no model.] In a panel with [tenants](../users/tenancy.md), Halogen checks the current tenant's records when a resource of that model belongs to a tenant.

To limit the check, use :rust[`unique_in_where`]:go[`UniqueInWhere`]:php[`uniqueInWhere`]. Here a category can't take the address of an active product:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/unique-in-where]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/unique-in-where]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/unique-in-where]{meta='title="app/Admin/CategoryResource.php"'}

## Checking that a record exists

A [relationship select](relationship-select.md) already checks the record someone chooses. If your team types a number instead, you may check it using :rust[`exists_in`]:go[`ExistsIn`]:php[`existsIn`]:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/exists-in]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/exists-in]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/exists-in]{meta='title="app/Admin/OrderResource.php"'}

To limit which records qualify, use :rust[`exists_in_where`]:go[`ExistsInWhere`]:php[`existsInWhere`]. This form only takes customers in the United States:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/exists-in-where]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/exists-in-where]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/exists-in-where]{meta='title="app/Admin/OrderResource.php"'}

## Using your own rules [#add-application-rules]

You may add any Laravel rule to a field using :rust[`rule`]:go[`Rules`]:php[`rule`]. Halogen has no method for capitals, so this field uses Laravel's rule:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/5]{meta='title="app/Admin/ProductResource.php"'}

Only the server checks a rule added this way. If a method above does the same, prefer it, since the browser may check it too.

### Depending on the user or the record

Some rules depend on who is saving. :rust[You may return them from the resource's `rules` hook, which receives the user and the record.]:go[You may return them from the resource's `RulesFunc` method, which receives the context and the record.]:php[You may write one as a function, as you would for any Laravel form.] In this example, only an admin may cancel an order:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/6]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The record is `None` when creating one. Start with `Rules::new()`, and call `field` with each column you want to check and a list of its rules. `Rule::one_of` and `Rule::not_one_of` take values of the column's type. For any other Laravel rule, pass it to `Rule::from`.
:::

:::go
The record is `nil` when creating one. The first argument is the column to check. To check several columns, call the method once for each.
:::

:::php
The server runs your function when someone saves the form, so it may read the user. If a rule depends on the saved record, check it in a [hook](../resources/lifecycle-hooks.md) instead.
:::

:::rust
These rules are added to those of the field. The form must have a field for the column, or the panel doesn't start.
:::

:::go
These rules are added to those of the field. The form must have a field for the column, or the panel doesn't start.
:::

## Changing the error message

You may replace the message of one kind of rule using :rust[`validation_message`]:go[`ValidationMessage`]:php[`validationMessage`]. The :rust[`validation_attribute`]:go[`ValidationAttribute`]:php[`validationAttribute`] method changes what the message calls the field, which is its label by default:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/7]{meta='title="src/admin/resources/orders.rs" preview="A Shipped order with no date and the error A shipped order needs its ship date."'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/7]{meta='title="app/Admin/OrderResource.php"'}

Halogen puts the field's name in place of `:attribute`. The message for a required value covers every way of requiring it, such as :rust[`required_on` and `required_if`]:go[`RequiredOn` and `RequiredIf`]:php[`requiredOn` and `requiredIf`].

:rust[Other rules have placeholders of their own.]:go[Other rules have placeholders of their own.]:php[Other rules have placeholders of their own.] For example, `:max` stands for the limit, so the message stays right if you change it:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/length-message]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/length-message]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/length-message]{meta='title="app/Admin/ProductResource.php"'}

A kind has the name of its rule's method: :rust[`RuleKind::StartsWith` for `starts_with`, `RuleKind::Uuid` for `uuid`]:go[`form.RuleKindStartsWith` for `StartsWith`, `form.RuleKindUUID` for `UUID`]:php[`RuleKind::StartsWith` for `startsWith`, `RuleKind::Uuid` for `uuid`]. These cover more than one method:

| Kind | Rust | Go | PHP |
|---|---|---|---|
| Required | `RuleKind::Required` | `form.RuleKindRequired` | `RuleKind::Required` |
| `unique` and its variants | `RuleKind::Unique` | `form.RuleKindUnique` | `RuleKind::Unique` |
| `exists_in` and its variants | `RuleKind::Exists` | `form.RuleKindExists` | `RuleKind::Exists` |
| A pattern or a phone number | `RuleKind::Regex` | `form.RuleKindRegex` | `RuleKind::Regex` |
| Listed words and the options of a select | `RuleKind::OneOf` | `form.RuleKindOneOf` | `RuleKind::OneOf` |

:::rust
A rule added with `rule` has no kind. To change its message, call `message` on the Laravel rule itself.
:::

:::go
The largest length, number and number of items share one kind, and so do the smallest ones. If a field has two of them, your message replaces both.
:::

:::php
The largest length, number and number of items share one kind, `RuleKind::Max`, and the smallest ones share `RuleKind::Min`. If a field has two of them, your message replaces both.

A rule added with `rule` has no kind. To word its error, give the message in the rule itself.
:::

## Checking a field as your team leaves it

By default, the server checks the form when it's submitted. The :rust[`live_validation`]:go[`LiveValidation`]:php[`liveValidation`] method checks one field as soon as someone changes it and moves on. This is useful for a value that may already be taken:

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/validation.php#forms/validation/8]{meta='title="app/Admin/ProductResource.php"'}

It uses Laravel's Precognition, so the request runs the rules and saves nothing. You may [do the same for the whole panel](fields.md#setting-panel-defaults), and turn it off for one field using :rust[`without_live_validation`]:go[`WithoutLiveValidation`]:php[`withoutLiveValidation`].

## Available methods

These methods work on any field, except the one for lists:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Required by value | `required_if`, `required_unless` | `RequiredIf`, `RequiredUnless` | `requiredIf`, `requiredUnless` | Require a value when another field holds a value, or unless it does. |
| Required by presence | `required_with`, `required_without` | `RequiredWith`, `RequiredWithout` | `requiredWith`, `requiredWithout` | Require a value when another field is filled or blank. |
| Required by a switch | `required_if_accepted` | `RequiredIfAccepted` | `requiredIfAccepted` | Require a value while a switch is on. |
| Empty | `prohibited`, `prohibited_if`, `prohibited_unless` | `Prohibited`, `ProhibitedIf`, `ProhibitedUnless` | `prohibited`, `prohibitedIf`, `prohibitedUnless` | Refuse a value always, on a match or unless there is one. |
| One of two | `prohibits` | `Prohibits` | `prohibits` | Require the other field to be empty. |
| Comparison | `same`, `different` | `Same`, `Different` | `same`, `different` | Match another field or differ from it. |
| Unique | `unique`, `unique_where` | `Unique`, `UniqueWhere` | `unique`, `uniqueWhere` | Refuse a value another record has. |
| Unique elsewhere | `unique_in`, `unique_in_where` | `UniqueIn`, `UniqueInWhere` | `uniqueIn`, `uniqueInWhere` | Refuse a value found in another model. |
| Existing | `exists_in`, `exists_in_where` | `ExistsIn`, `ExistsInWhere` | `existsIn`, `existsInWhere` | Require a value found in another model. |
| List | `distinct` | `Distinct` |  | Require a different value in each item. Only for a field inside a repeater or a builder. |
| Laravel rules | `rule` | `Rules` | `rule` | Add a rule of Laravel or your own. |
| Name | `validation_attribute` | `ValidationAttribute` | `validationAttribute` | Change what messages call the field. |
| Message | `validation_message` | `ValidationMessage` | `validationMessage` | Replace the message of a kind of rule. |
| Timing | `live_validation`, `without_live_validation` | `LiveValidation`, `WithoutLiveValidation` | `liveValidation`, `withoutLiveValidation` | Check the field as someone leaves it, or on submission. |

These methods belong to the fields that hold text:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Length | `min_length`, `max_length`, `length` | `MinLength`, `MaxLength`, `Length` | `minLength`, `maxLength`, `length` | Set the shortest, longest or exact length. |
| Characters | `alpha`, `alpha_num`, `alpha_dash`, `ascii` | `Alpha`, `AlphaNum`, `AlphaDash`, `ASCII` | `alpha`, `alphaNum`, `alphaDash`, `ascii` | Limit the characters. |
| Pattern | `regex`, `not_regex` | `Regex`, `NotRegex` | `regex`, `notRegex` | Require or refuse a pattern. |
| Start | `starts_with`, `doesnt_start_with` | `StartsWith`, `DoesntStartWith` | `startsWith`, `doesntStartWith` | Require or refuse a prefix. |
| End | `ends_with`, `doesnt_end_with` | `EndsWith`, `DoesntEndWith` | `endsWith`, `doesntEndWith` | Require or refuse an ending. |
| Words | `one_of`, `not_one_of` | `OneOf`, `NotOneOf` | `oneOf`, `notOneOf` | Accept or refuse listed words. |
| Identifiers | `uuid`, `ulid` | `UUID`, `ULID` | `uuid`, `ulid` | Check an identifier. |
| Network | `ip`, `ipv4`, `ipv6`, `mac_address` | `IP`, `IPv4`, `IPv6`, `MACAddress` | `ip`, `ipv4`, `ipv6`, `macAddress` | Check an address. |
| Other formats | `json`, `hex_color` | `JSON`, `HexColor` | `json`, `hexColor` | Check JSON or a color. |

These belong to a switch, a text input or the resource:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Agreement | `accepted`, `declined` | `Accepted`, `Declined` | `accepted`, `declined` | Require a switch to be on or off. |
| Confirmation | `confirmed` | `Confirmed` | `confirmed` | Match the field ending in `_confirmation`. |
| Resource rules | `rules`, `Rules::new`, `field` | `RulesFunc` |  | Add rules for the user or the record. |
