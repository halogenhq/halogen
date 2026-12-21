---
title: Validation
description: Choose field rules, constrain database checks, replace messages and validate on blur.
type: reference
related:
  - forms/field-basics
  - forms/expressions
  - test-and-deploy/test-resources
---

Declare rules on the fields that collect the values so Create and Edit can report errors beside the inputs.

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/1]{meta='title="admin/products.go"'}

## Validation rules [#validation-rules]

Use [Field basics](field-basics.md) for unconditional, operation-specific and expression-based requirements. Laravel rules keep their names as described in [Setter grammar](setters.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Conditional | `required_if`, `required_unless` | `RequiredIf`, `RequiredUnless` | Require input when another value matches or unless it matches. |
| Presence | `required_with`, `required_without` | `RequiredWith`, `RequiredWithout` | Require input when another field is filled or blank. |
| Acceptance | `required_if_accepted` | `RequiredIfAccepted` | Require input when another boolean is true. |
| Agreement | `accepted`, `declined` | `Accepted`, `Declined` | Require true or false. |
| Confirmation | `confirmed` | `Confirmed` | Match the field with the `_confirmation` suffix. |
| Comparison | `same`, `different` | `Same`, `Different` | Match another field or differ from it. |
| Exclusion | `prohibited`, `prohibited_if`, `prohibited_unless` | `Prohibited`, `ProhibitedIf`, `ProhibitedUnless` | Require an empty field always, on a match or unless another value matches. |
| Mutual exclusion | `prohibits` | `Prohibits` | Require the other field to be empty when this one is filled. |
| Siblings | `distinct` | `Distinct` | Reject repeated values across repeater items. |

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/2]{meta='preview="A Shipped status select and Shipped at picker with a required asterisk."'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/2]{meta='title="admin/orders.go"'}

### Text rules

| Option | Rust | Go | Does |
|---|---|---|---|
| Characters | `min_length`, `max_length`, `length` | `MinLength`, `MaxLength`, `Length` | Set a minimum, maximum or exact length. |
| Patterns | `regex`, `not_regex` | `Regex`, `NotRegex` | Require or forbid a match. |
| Alphabet | `alpha`, `alpha_num`, `alpha_dash`, `ascii` | `Alpha`, `AlphaNum`, `AlphaDash`, `ASCII` | Allow letters, add numbers, allow dashes and underscores too, or require ASCII. |
| Beginning | `starts_with`, `doesnt_start_with` | `StartsWith`, `DoesntStartWith` | Require or exclude a prefix. |
| Ending | `ends_with`, `doesnt_end_with` | `EndsWith`, `DoesntEndWith` | Require or exclude a suffix. |
| Set | `one_of`, `not_one_of` | `OneOf`, `NotOneOf` | Include or exclude a list of values. |
| Identifiers | `uuid`, `ulid` | `UUID`, `ULID` | Check an identifier's format. |
| Network | `ip`, `ipv4`, `ipv6`, `mac_address` | `IP`, `IPv4`, `IPv6`, `MACAddress` | Check an IP address, a specific version or a MAC address. |
| Structured text | `json`, `hex_color` | `JSON`, `HexColor` | Check JSON syntax or a hexadecimal color. |

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/3]{meta='title="admin/categories.go"'}

For specialized rules, see [email, phone, URL, password and numeric inputs](text-input.md), [choice counts](select.md), [date comparisons and intervals](date-time-picker.md), [file types, sizes and dimensions](file-upload.md) and [colors](slider.md#color-picker).

### Database checks

| Option | Rust | Go | Does |
|---|---|---|---|
| Uniqueness | `unique`, `unique_where` | `Unique`, `UniqueWhere` | Check the model's column across all applicable rows or restrict the query. |
| Other column | `unique_in`, `unique_in_where` | `UniqueIn`, `UniqueInWhere` | Check a specified column, optionally within a scope. |
| Existence | `exists_in`, `exists_in_where` | `ExistsIn`, `ExistsInWhere` | Require a matching row, optionally within a scope. |

### Keep a value unique

Use :rust[`unique`]:go[`Unique`] for a SKU. Edit excludes the record being edited. Scope the check when a name must be unique only among certain records. Back the rule with the corresponding database constraint so concurrent writes can't introduce duplicates.

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/4]{meta='title="admin/categories.go"'}

## Add application rules

Attach a Laravel rule directly with :rust[`rule`]:go[`Rules`]. For checks that depend on the user or record, use the resource's :rust[`rules` hook]:go[`RulesFunc`].

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/6]{meta='title="admin/orders.go"'}

## Explain a rejection

Use :rust[`validation_attribute`]:go[`ValidationAttribute`] for the name substituted into `:attribute`. Customize a single kind of error with :rust[`validation_message`]:go[`ValidationMessage`]. Keep placeholders such as `:max` so the message follows the rule.

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/7]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/7]{meta='title="admin/orders.go"'}

<details>
<summary>Customize a maximum length error</summary>

::include[../../rust/examples/shop/docs/forms/src/validation/validation_rules.rs#forms/validation/validation-rules-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/validation-rules/admin/products.go#forms/validation/validation-rules-1]{meta='title="admin/products.go"'}

</details>

## Validate a field as the user leaves it

Use :rust[`live_validation`]:go[`LiveValidation`] for early feedback through Precognition. The request checks the input without saving. To opt out of panel-wide checks on blur, use :rust[`without_live_validation`]:go[`WithoutLiveValidation`].

::include[../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/8]{meta='title="admin/products.go"'}
