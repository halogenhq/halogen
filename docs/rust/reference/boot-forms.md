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

Find the message your declaration reports, then correct the configuration it names. The examples use Shop's names; your report names your own types, columns and paths. [Types and boot checks](../concepts/type-safety.md) explains when these checks run.

## Forms

### A column the macro cannot project

```text
ProductResource can't show `sku` on the list page: write its column as `Product::sku` in `table()`
```

Write the model's column directly in `table()`, so the projection can find it. The edit page's projection needs its column in `form()` the same way.

### A unique rule cannot read the column type

```text
ProductResource can't check that `sku` is unique: `Rule::unique` can't look up its column's type
```

Give the field a column type that the unique rule supports, or check uniqueness with a rule of your application.

### Live fields outside a form that sends its state

```text
ShopDashboard's filters can't run the `after_state_updated` of `status`: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state
```

A dashboard's filters, a record page's form and a schema page without `submit` send no state. Move the live field into a form that does, or give the schema page its `submit`: a resource's or a relation manager's create or edit form, a schema page's form that submits and an action's modal [run the hook](../../forms/expressions.md#live-fields), for the items of their repeaters and builders too. The message names an item's field by its path, as `items.product_id`.

### The same form action appears twice

```text
ProductResource's form has the form action `generate-sku` twice: show it once
```

Place the form action once, for example in one suffix action slot.

### A create could leave out a required column

```text
OrderResource: a create could leave out `customer_id`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

Let the create reach the value: show the field on create and require it, give it a default, fill it with `Hidden::fill_on_create`, or make the model's column an `Option` or `#[default]`.

### A field the resource can't save

```text
ProductResource can't save the form field `sku`: write its column as `Product::sku` in `form()`
```

Write the field's typed model column directly in `form()`, so the generated writes can find it.

### An invalid regex

```text
ProductResource: `sku` has an invalid regex `[A-Z`: regex parse error:
    [A-Z
    ^
error: unclosed character class
```

Correct the pattern: `.regex("[A-Z]")` closes this character class.

### Expressions that read one another

```text
ProductResource: the expressions that hide or disable `price`, `stock` read one another in a cycle (`price` → `stock` → `price`), so the form could never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own expressions read it
```

Remove the field's reference to itself, or one edge of the cycle, so that the expressions that hide and disable fields settle.

### A file field's names in a column no field writes

```text
ProductResource: `images` keeps its files' names in `image_names`, which no field of the form writes: add `Hidden::new(..)` of that column beside it
```

Add a `Hidden` field of the column that `store_file_names_in` names.

### A rule for a column the form lacks

```text
ProductResource's `rules` checks `sku`, which the form has no field for, so the rule never sees a value that the form writes: add the field, or remove the rule
```

Add the field that the resource's rule checks, or remove the rule.

### A field using the version name [#a-field-named-version]

```text
ProductResource can't show a field named `version`: the edit page's record holds the record's version there. Add `without_version_check` to `#[halogen::resource]`
```

Rename the field, or opt the resource out of its version check.

### A collaborative field without its drafts

```text
the `products` resource's `description` is collaborative, whose drafts the panel keeps: add `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` writes
```

Install the collaboration store and register `.collaboration_drafts::<CollaborationDraft>()` on the panel before a field collaborates.

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [React to input on the server](../../forms/expressions.md#live-fields)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
