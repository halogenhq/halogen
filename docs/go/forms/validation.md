---
title: Validate input
description: Check submitted values and return errors beside their fields.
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

Put rules beside the [fields](field-basics.md) they check. When the user submits a form, Halogen returns errors beside those fields and writes nothing. [Validation rules](validation-rules.md) lists each setter with its arguments and default message.

## Add rules to a field

Put requirements and constraints on the field that receives each value. This product form checks the name, a derived slug, the SKU's characters and a price of zero or more. Binding the input into the model's field types also refuses values that don't fit them. Browser constraints guide entry, while the server decides what it accepts. The slug's pattern accepts letters, marks and digits of any script, because the derivation keeps them.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/1]{meta='title="admin/products.go"'}

## Require a value

Use `Required()` for both Create and Edit, or `RequiredOn(schema.OperationCreate)` for creation alone, with the operation from package `schema`. Conditional requirements compare another field's value (`RequiredIf`, `RequiredUnless`), check its presence (`RequiredWith`, `RequiredWithout`, `RequiredIfAccepted`) or evaluate an expression (`RequiredWhen`). The first five add to the field's `RequiredWhen`, and any match requires a value. `RequiredWhen` replaces the conditions set before it. Declare the field that a condition reads in the same form. Input of whitespace alone is empty, since the panel trims text before it checks it.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/2]{meta='title="admin/orders.go"'}

## Check the text [#text-rules]

Choose text constraints from [TextInput](text-input.md)'s setters: length, patterns, choices and formats, with Laravel for Go's rules for the character classes, prefixes and suffixes that no setter covers. This category slug refuses the store's reserved paths. `Regex` checks the [pattern](validation-rules.md#text-rules) in the browser and on the server, so anchor it to the whole value and use syntax that both Go's `regexp` package and JavaScript's `v` flag accept. Escape a literal hyphen in a character class where needed.

::include[../../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/3]{meta='title="admin/categories.go"'}

## Keep a value unique

`Unique()` checks the model's connection and table and leaves out the edited record. `UniqueWhere` narrows that query, a function of the model's `*model.Builder`, and keeps the exclusion. The example checks the names of top-level categories and words its own error. Use `Distinct()` for repeated values among sibling repeater items or builder blocks, in place of a database check.

::include[../../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/4]{meta='title="admin/categories.go"'}

A [schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values) or a [record page](../resources/record-pages.md#choose-related-records-check-unique-values-and-upload-files) has no model of its own, so name the column with `UniqueIn(func(p *models.Product) *string { return &p.SKU })`, and narrow its query with `UniqueInWhere`. A check against the record's own model leaves that record out.

## Check a value against another table

Use `ExistsIn(func(c *models.Category) *int64 { return &c.ID })` to require a matching category. Halogen resolves the pointer on the category's probe at boot. `ExistsInWhere` takes the same column function and a second function that narrows the query.

For a relationship that users choose, use [Select](select.md) with `Relationship`. The related resource's scope decides which records the field offers and accepts.

## Compare with other fields

`Same` and `Different` take a pointer to the other field. `Confirmed` requires the same value in a field named after the column with the `_confirmation` suffix, such as an [extra input](extra-inputs.md). Prohibition rules require an empty field always (`Prohibited`), under an equality (`ProhibitedIf`, `ProhibitedUnless`), or require another field to be empty while this one is filled (`Prohibits`). Numeric comparisons are `TextInput`'s `GT`, `GTE`, `LT` and `LTE`, and date comparisons the date picker's `After`, `AfterOrEqual`, `Before` and `BeforeOrEqual`.

## Add any other rule

Pass Laravel for Go's `validation.Rule` values to `Rules` when the field has no matching setter. A `rule.Check`'s own `Message` words its error. Such a rule adds no browser constraint, so prefer a field's setter where one exists. The example requires an SKU in capitals with Laravel for Go's `rule.Uppercase`.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/5]{meta='title="admin/products.go"'}

## Check what depends on the user or the record

`RulesFunc` adds the rules that a function returns for one column, from the request's context, which carries the user, and the record being saved. Create passes a `nil` record. These rules join the field's rules and keep its exclusions, and an error the function returns fails the request. A rule for a column that the form never writes stops the boot. For a decision about the whole write, use a [lifecycle hook](../resources/lifecycle-hooks.md) such as `MutateBeforeSave` or `BeforeSave`.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/6]{meta='title="admin/orders.go"'}

## Word the messages

A rule's message is a `validation.*` key of [Halogen's catalog](../panels/languages.md#load-an-interface-catalog), read in the request's locale: `validation.max.string` for `Max` on text, `validation.after` for `After`, and so on. Its English is the framework's own message, and a panel's translations word it in their language.

`ValidationAttribute` replaces the name that errors use. `ValidationMessage(form.RuleKind, message)` replaces a known rule's text, over the catalog's, and expands placeholders such as `:attribute`. Give each message the correction that its constraint asks for. The example names the shipment date and says why it's required.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/7]{meta='title="admin/orders.go"'}

## Validate a field as the user leaves it

`LiveValidation()` checks a changed field on blur, through a Precognition request to the store or update route. The request authorizes and validates without writing, uniqueness included. Its answer clears the errors that the user corrected, and the page doesn't check an unchanged value again. A current password is checked on submit alone. The panel's `FormDefaults(halogen.NewFormDefaults().LiveValidation())` turns it on for every field, and a field opts out with `WithoutLiveValidation()`. Resource and relation manager forms take it, while an action's modal validates when the action runs. Each user shares a budget of 60 requests a minute across the panel.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/8]{meta='title="admin/products.go"'}

## How errors show

Server errors show beside their controls. A failed submit focuses the first invalid field, tabs count their errors and a wizard opens the first invalid step. The browser's own validation bubbles stay hidden. While the form submits, the button keeps its focus and width, shows progress and blocks a second submit.

## Troubleshooting

Check that the field takes part in the write before you debug a rule. A value that access or the field's state leaves out never reaches validation.

### An invalid pattern prevents boot

Correct the pattern that the boot error names, in the syntax of Go's `regexp` package. Balance the brackets, and use a raw string literal when backslashes read better that way. For Shop's product form whose first field, the SKU, has the pattern `[A-Z`, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the pattern "[A-Z" doesn't compile: error parsing regexp: missing closing ]: `[A-Z`
```

### The browser accepts a value the server refuses, or the other way round

Compare whole-value matching and the character classes in both engines. The browser uses JavaScript's `v` flag, and the pattern must stay valid for Go's `regexp` too.

### A derived slug fails its own pattern

A slug derived from Café keeps its accented letter. An `a-z` pattern refuses it, so use the Unicode classes of the opening product form.

### A field with rules is never validated

Check the pages the field is hidden on, disabling, read-only access and the field's abilities (`VisibleFor`, `EditableFor`). `DehydratedWhenHidden` keeps the values that an expression hides, and bypasses none of the other exclusions. `RulesFunc`'s rules keep the same boundaries.

## See also

- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- Testing: [Test forms](../testing/forms.md)
