---
title: Validate input
description: Validate input before persistence and attach server errors to the fields users need to correct.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Validation
---

Put rules beside the [fields](field-basics.md) they check. When the user submits a form, Halogen returns errors beside those fields and refuses the write. See [Validation rules](validation-rules.md) for method arguments and default messages.

## Add rules to a field

In `ProductResource::form`, require a name, slug, SKU and price. The slug follows the name until the user edits it. Both slug and SKU must be unique. A price of zero passes.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/1]{meta='title="src/admin/resources/products.rs"'}

`SLUG` allows the letters, marks and numbers that `Derive::Slug` keeps, with single dashes between groups. The SKU uses `alpha_dash` and a 32-character limit. Halogen also checks that each value decodes as its column type.

## Require a value

Use `required` on both Create and Edit or `required_on(Operation::Create)` for Create alone. To require a shipment date when an order ships, include the status select and pass `OrderStatus::Shipped` to `required_if`.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/2]{meta='preview="A Shipped status select and Shipped at picker with a required asterisk."'}

Any matching requirement makes the value mandatory. Whitespace alone leaves a trimmed text field empty.

## Check the text [#text-rules]

This category form accepts lowercase ASCII letters and digits in dash-separated groups. `not_one_of` reserves four paths for the store.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/3]{meta='title="src/admin/resources/categories.rs"'}

For a [pattern](validation-rules.md#text-rules) the browser also checks, anchor the Rust expression to the whole input. Choose syntax compatible with JavaScript's `v` flag.

## Keep a value unique

`unique` checks the model's table and connection, excluding the edited record. `unique_where` keeps that exclusion and adds a filter. This rule checks for a matching name among categories without a parent.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/4]{meta='title="src/admin/resources/categories.rs"'}

For a [schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values) or [record page](../../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files), name a column with `unique_in(Product::sku)`. Use `unique_in_where` to narrow the query. A check against the record's own model excludes that record. To prevent duplicates among sibling items, use `distinct`.

## Check a value against another table

`exists_in(Category::id)` checks compatible column types and requires a matching row. Narrow the query with `exists_in_where`. A [relationship select](relationship-select.md) also enforces the related resource's listing policy and scope.

## Compare with other fields

Use `same` or `different` with a typed column. `confirmed` looks for a matching [extra input](extra-inputs.md) ending in `_confirmation`. Prohibition rules require an empty value under the conditions you specify. Numeric and date comparisons take another compatible field.

## Add any other rule

Import `laravel::validation::Rule` to add a server rule without a field method. Here `Rule::uppercase()` checks the SKU. Set a custom message on the rule itself. This adds no browser constraint.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/5]{meta='title="src/admin/resources/products.rs"'}

## Check what depends on the user or the record

`OrderResource::rules` takes `&User` and `Option<&Order>` and returns `Rules<Order>`. Create passes `None`. Admins get no additional rules. For staff, `Rule::not_one_of` rejects a submitted status of `OrderStatus::Cancelled`.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/6]{meta='title="src/admin/resources/orders.rs"'}

Resource rules supplement field rules for writable values. A rule targeting a column the form never writes stops boot. For a decision about the entire write, use a [lifecycle hook](../../resources/lifecycle-hooks.md).

## Word the messages

A rule's message is a `validation.*` key of [Halogen's catalog](../panels/languages.md#load-an-interface-catalog), read in the request's locale: `validation.max.string` for `max_length`, `validation.after` for `after`, and so on. Its English is the framework's own message, and a panel's translations word it in their language.

Name the shipment date with `validation_attribute`. Override `RuleKind::Required` with `validation_message`, which wins over the catalog's message. When a shipped order lacks a date, the user sees **A shipped order needs its ship date.**

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/7]{meta='title="src/admin/resources/products.rs"'}

## Validate a field as the user leaves it

Add `live_validation` to check a changed SKU on blur. The Precognition request uses the save route and checks authorization and uniqueness without writing. Correcting the value clears the error. Leaving it unchanged avoids another check.

::include[../../../rust/examples/shop/docs/forms/src/validation.rs#forms/validation/8]{meta='title="src/admin/resources/products.rs"'}

The panel can enable live validation by default and a field can opt out. Resource, relation manager, schema page and record page forms support it. An action modal validates on run. Current-password checks wait for submit. The panel allows 60 Precognition requests per user per minute.

## How errors show

A failed submit focuses the first invalid control. Tabs count their errors and a wizard opens the first step with an error. Inline messages replace browser validation bubbles. During submission the button keeps its width and focus, shows progress and blocks another submit.

## Troubleshooting

First check whether the value participates in the write. Then check the input the rule receives.

### An invalid pattern prevents boot

Find the field named in the boot error. Balance the brackets in the Rust expression. A raw string can make escapes clearer.

```text
`sku` has an invalid regex `[A-Z`: regex parse error: …
```

### The browser accepts a value the server refuses, or the other way round

Match the entire string on both sides. Check character classes, especially literal hyphens, against the browser's `v` syntax and Rust's regex syntax.

### A derived slug fails its own pattern

`Café` produces `café`. An `a-z` range excludes the last letter. Use the Unicode classes in `SLUG` above.

### A field with rules is never validated

Check field abilities, operation restrictions and disabled or read-only state. `dehydrated_when_hidden` retains a value only when an expression hides it. Resource rules respect those exclusions too.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
