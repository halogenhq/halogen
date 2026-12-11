---
title: Form boot errors
description: Find exact diagnostics, their causes and configuration fixes for this declaration area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message reported by your declaration, then correct the named configuration. Examples use Shop names; your report substitutes application types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Forms

### A column the macro cannot project

```text
ProductResource can't show `sku` on the list page: write its column as `Product::sku` in `table()`
```

Write the model column directly in `table()` so projection can identify it; Edit projection requires its column in `form()`.

### A unique rule cannot read the column type

```text
ProductResource can't check that `sku` is unique: `Rule::unique` can't look up its column's type
```

Use a column type supported by the unique rule, or replace that rule with an application rule.

### Live fields outside a resource form

```text
ShopDashboard's filters can't run the `after_state_updated` of `status`: only a resource's create and edit forms send their state
```

Place live state hooks in a resource Create or Edit form; dashboard filters do not send that state.

### The same form action appears twice

```text
ProductResource's form has the form action `generate-sku` twice: show it once
```

Place the form action once, for example in one suffix action slot.

### A create could leave out a required column

```text
OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

Make the required value reachable on Create, give it a default, fill it through `Hidden::fill_on_create`, or make the model column optional/defaulted.

### A field the resource can't save

```text
ProductResource can't save the form field `sku`: write its column as `Product::sku` in `form()`
```

Write the field’s typed model column directly in `form()` so generated writes can identify it.

### An invalid regex

```text
ProductResource: `sku` has an invalid regex `[A-Z`: regex parse error:
    [A-Z
    ^
error: unclosed character class
```

Correct the regex before registering the form; `.regex("[A-Z]")` closes this character class.

### Expressions that read one another

```text
ProductResource: the expressions that hide or disable `price`, `stock` read one another in a cycle (`price` → `stock` → `price`), so the form could never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own expressions read it
```

Remove self-reference or a dependency edge so visibility and disabled expressions form no cycle.

### A file field's names in a column no field writes

```text
ProductResource: `images` keeps its files' names in `image_names`, which no field of the form writes: add `Hidden::new(..)` of that column beside it
```

Add a `Hidden` field for the filename column and select it through `store_file_names_in`.

### A rule for a column the form lacks

```text
ProductResource's `rules` checks `sku`, which the form has no field for, so the rule never sees a value that the form writes: add the field, or remove the rule
```

Add the field checked by the resource rule or delete the unused rule.

### A field using the version name [#a-field-named-version]

```text
ProductResource can't show a field named `version`: the edit page's record holds the record's version there. Add `without_version_check` to `#[halogen::resource]`
```

Rename the conflicting field or explicitly opt out of version checking on the resource.

### A collaborative field without its drafts

```text
the `products` resource's `description` is collaborative, whose drafts the panel keeps: add `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` writes
```

Install the collaboration store and register `.collaboration_drafts::<CollaborationDraft>()` before using collaborative fields.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
