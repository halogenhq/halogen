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

Set validation rules on each input that contributes to the write. Check submitted values against the model, related records and the current user before saving.

Before you start, declare the resource's [fields](field-basics.md). [TextInput](text-input.md) lists the text and number setters with their arguments.

## Add rules to a field

Put requirements and constraints on the field receiving each value. This product form checks names, a derived slug, SKU syntax and a nonnegative price. Validation failure writes nothing. Binding the input into the model's field types also rejects values that don't fit them. Browser constraints guide entry, while the server decides acceptance. The slug pattern accepts Unicode letters, marks and digits because the derivation preserves them.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/1]{meta='title="admin/products.go"'}

## Require a value

Use `Required()` for both Create and Edit or `RequiredOn(schema.OperationCreate)` for creation alone, with the operation from package `schema`. Conditional requirements can compare another field's value (`RequiredIf`, `RequiredUnless`), inspect its presence (`RequiredWith`, `RequiredWithout`, `RequiredIfAccepted`) or evaluate an expression (`RequiredWhen`). The first five accumulate onto the field's `RequiredWhen`, and any matching one requires a value; `RequiredWhen` replaces the conditions set before it. Declare the referenced field in the same form. Whitespace-only input is empty, since the panel trims text before it checks it.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/2]{meta='title="admin/orders.go"'}

## Check the text [#text-rules]

Choose text constraints from [TextInput](text-input.md)'s setters: length, patterns, choices and formats, with Laravel for Go's rules for the character classes, prefixes and suffixes that no setter covers. This category slug rejects reserved store paths. `Regex` checks the pattern in the browser and on the server, so anchor it to the whole value and use syntax that both Go's `regexp` package and JavaScript's `v` flag accept. Escape literal hyphens in character classes where needed.

::include[../../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/3]{meta='title="admin/categories.go"'}

## Keep a value unique

`Unique()` checks the model's connection and table while excluding the edited record. `UniqueWhere` narrows that query, a function of the model's `*model.Builder`, without removing the exclusion. The example checks top-level category names and gives a field-specific error. Use `Distinct()` for repeated values among sibling repeater items or builder blocks instead of a database uniqueness rule.

::include[../../../go/examples/shop/docs/forms/validation/admin/categories.go#forms/validation/4]{meta='title="admin/categories.go"'}

## Check a value against another table

Use `ExistsIn(func(c *models.Category) *int64 { return &c.ID })` to require a matching category. Halogen resolves the pointer on the category probe at boot. `ExistsInWhere` takes the same column function and a second function that narrows the query.

For a relationship that users choose, use `Select` with `Relationship`. The related resource’s scope determines which records the field offers and accepts.

## Compare with other fields

`Same` and `Different` take a pointer to the other field. `Confirmed` requires the same value in a field named after the column with the `_confirmation` suffix. Prohibition rules require an empty field unconditionally (`Prohibited`), under an equality (`ProhibitedIf`, `ProhibitedUnless`), or empty another field while this one is filled (`Prohibits`). Numeric comparisons are `TextInput`'s `GT`, `GTE`, `LT` and `LTE`, and date comparisons the date picker's `After`, `AfterOrEqual`, `Before` and `BeforeOrEqual`.

## Add any other rule

Pass Laravel for Go's `validation.Rule` values to `Rules` when the field has no matching setter. A `rule.Check`'s own `Message` configures its error. An arbitrary rule adds no browser constraint, so prefer a field setter where one exists. The example requires an uppercase SKU without inventing another field option.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/5]{meta='title="admin/products.go"'}

## Check what depends on the user or the record

`RulesFunc` adds the rules that a function returns for one column, from the request's context, which carries the user, and the record being saved. Create passes a `nil` record. These rules join the field's rules rather than bypassing field exclusions, and an error fails the request. A rule for a column the form never writes stops boot. Put whole-write database decisions in a `MutateBeforeSave` or `BeforeSave` hook.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/6]{meta='title="admin/orders.go"'}

## Word the messages

`ValidationAttribute` replaces the name used in errors. `ValidationMessage(form.RuleKind, message)` replaces a known rule's text and expands placeholders such as `:attribute`. Give messages a corrective action tied to the constraint. The example names the shipment date and explains why it is required.

::include[../../../go/examples/shop/docs/forms/validation/admin/orders.go#forms/validation/7]{meta='title="admin/orders.go"'}

## Validate a field as the user leaves it

Enable `LiveValidation()` to check a changed field on blur through a Precognition request to the store or update route. The request authorizes and validates without writing, including uniqueness checks. Responses clear corrected errors and avoid rechecking unchanged values. Current-password checks run only on submit. The panel's `FormDefaults(halogen.NewFormDefaults().LiveValidation())` enables live validation for every field, and a field opts out with `WithoutLiveValidation()`. Resource and relation-manager forms support it; action modals validate on execution. Each user shares a budget of 60 requests per minute across the panel.

::include[../../../go/examples/shop/docs/forms/validation/admin/products.go#forms/validation/8]{meta='title="admin/products.go"'}

## How errors show

Server errors appear beside controls. A failed submit focuses the first invalid field, tabs count their errors and a wizard opens the first invalid step. Browser validation bubbles remain hidden. During submission, the button retains its focus and width, shows progress and blocks duplicate submission.

## Troubleshooting

Check field participation before debugging a rule. A value excluded by access or field state does not reach validation.

### An invalid pattern prevents boot

Correct the pattern that the boot error names, in the syntax of Go's `regexp` package. Balance brackets, and use a raw string literal when backslashes are easier to read that way. `laravel.New` returns, for Shop's product form whose first field, the SKU, has the pattern `[A-Z`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the pattern "[A-Z" doesn't compile: error parsing regexp: missing closing ]: `[A-Z`
```

### The browser accepts a value the server refuses, or the other way round

Compare whole-value matching and character-class syntax in both engines. The browser uses JavaScript's `v` flag; the pattern must also remain valid for Go's `regexp`.

### A derived slug fails its own pattern

A slug derived from Café retains its accented letter. An `a-z` pattern rejects it; use the Unicode classes in the opening product form.

### A field with rules is never validated

Check operation hiding, disabling, read-only access and field abilities (`VisibleFor`, `EditableFor`). `DehydratedWhenHidden` retains expression-hidden values only; it does not bypass the other exclusions. `RulesFunc` rules obey the same boundaries.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [TextInput](text-input.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
