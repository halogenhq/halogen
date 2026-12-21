---
title: Form boot errors
description: Match a form's boot error to the field, hook or panel setting that Register refuses, and fix the declaration.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find the message that your panel's `Register` returns, then change the declaration it names. `laravel.New` puts `laravel: the package *halogen.Panel[shop/models.User]: ` before the report's first line, and each line names its panel and resource, as the messages below show with Shop's names. A form's own problems follow `its form:`, with the path of the component that holds them, such as `the form's component 1:`. [Types, boot checks and request checks](../concepts/type-safety.md) explains when these checks run.

## Forms

### A column the table can't read [#a-column-the-macro-cannot-project]

Go has no macro that reads the table's columns. The resource's `Table` function receives `p`, a probe of the model, and the list reads the columns whose fields' pointers come from it. A pointer taken from any other value, such as a package-level `var sample models.Product`, names no column of the probe:

```text
halogen: the admin panel's products resource: its table: the table's column 1: a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

Take each column's pointer from the function's argument, as `table.NewTextColumn(&p.SKU)`. The Edit page reads the record by the fields of the `Form` function's probe the same way. A field whose JSON name differs from its column fails too, since the form and the table use the column's name:

```text
halogen: the admin panel's products resource: its table: the table's column 1: Product's sku column is "SKU" in JSON: tag it json:"sku", the name its form and table use
```

### A unique rule with no column to check [#a-unique-rule-cannot-read-the-column-type]

`Unique()` queries the column through its field's own type, so any column of the model takes it. The panel refuses a uniqueness that no query of the model can check. A field of a repeater's items lives inside a JSON column:

```text
halogen: the admin panel's customers resource: its form: the form's component 1: the label field of the addresses repeater's items can't be unique, which only a model's column can be
```

A dashboard's filters and a page's form have no table to look in:

```text
halogen: the admin panel's dashboard at "": its filters can't have the unique rule of status, which needs a table
```

Check the value with `Distinct()` across a repeater's items, with `UniqueIn` [on a page](boot-resources.md#a-unique-rule-without-its-column), or with a rule of your application. A `UniqueWhere` narrows a query of the resource's own model, and one written over another model fails the boot with `its sku field's UniqueWhere narrows a query of another model than Product: write it over *model.Builder[Product]`.

### Live fields outside a form that sends its state

A field's `AfterStateUpdated` runs on the server when the form sends its values, as [React to input on the server](../../forms/expressions.md#live-fields) shows. The forms of a resource and of a relation manager send them, and so do an action's modal and a schema page's form with a submit handler. A schema page without one shows its form read-only, as Shop's settings page would without its `SubmitFunc`:

```text
halogen: the settings page: its read-only form can't run the AfterStateUpdated of store_name: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state
```

A record page's form never sends its state, [with a submit handler or without](boot-resources.md#a-record-pages-form-that-sends-no-state). Neither do a dashboard's filters:

```text
halogen: the admin panel's dashboard at "": its filters can't run the AfterStateUpdated of status: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state
```

Move the live field into a resource's form or a schema page that saves, or give the schema page its submit handler. The message names the field by its column, and a field of a list's items by its path.

### The same form action appears twice

```text
halogen: the admin panel's orders resource: its form has the use-customer-country form action twice: show it once
```

Place [the form action](../../forms/field-basics.md#form-actions) once, for example in the shipping country's suffix slot alone. A schema page's form reports the same problem after `halogen: the settings page:`.

### A create could leave out a required column

The model requires a column whose field isn't a pointer, has no `db:",default"` tag, and isn't the key or a timestamp. When a create can leave its field out, the panel refuses the form:

```text
halogen: the admin panel's orders resource: its form: a create could leave out customer_id, whose column the model requires: show the field on create, with no expression or policy that hides or locks it, and make it Required or RequiredOn(schema.OperationCreate), give it a Default, set it with a Hidden field's FillOnCreateFunc, or make the column a pointer or tag it db:",default"
```

Let the create reach the value. Shop's order form makes `form.NewSelect(&o.CustomerID)` `Required()`. A field with a `VisibleWhen`, `HiddenWhen`, `DisabledWhen`, `VisibleFor` or `EditableFor` counts as one that a create can leave out, so give it a `Default` or fill it with a `Hidden` field instead. The check skips a resource with `WithoutCreatePage`, one over a record store, and one whose [`CreateRecordFunc`](../../resources/lifecycle-hooks.md#assign-an-order-number) sets the columns itself.

### A field the resource can't save

The form writes the columns whose fields' pointers come from the `Form` function's probe. A pointer to anything else, such as another product's field, gives the form nothing to save:

```text
halogen: the admin panel's products resource: its form: the form's component 1: a field of type string isn't a column of Product: pass a pointer to one of its columns' fields, such as &p.Name
```

Take the pointer from the function's `p *models.Product`, as `form.NewTextInput(&p.SKU)`. A field of a `crypt.Encrypted` column fails the boot too, since its value never leaves the server: write it from an action's input or a hook. [Compiler diagnostics](compile-errors.md) lists the mistakes that `go build` finds first.

### An invalid regex

```text
halogen: the admin panel's products resource: its form: the form's component 1: the pattern "[A-Z" doesn't compile: error parsing regexp: missing closing ]: `[A-Z`
```

Close the character class, as `Regex("^[A-Z]+$")` does. Go's `regexp` package compiles the pattern at boot, and the browser checks the whole value against it, so anchor it for both to agree.

### Expressions that read one another

```text
halogen: the admin panel's products resource: its form: the expressions that hide or disable price, stock read one another in a cycle (price → stock → price), so the form could never settle which fields it submits: a field's VisibleWhen, HiddenWhen and DisabledWhen can't read the field itself, nor a field whose own expressions read it
```

Remove the field's reference to itself, or one edge of the cycle, so that the [expressions](../../forms/expressions.md) that hide and disable fields settle. `RequiredWhen` takes no part in the cycle, since requiring a field doesn't change its value.

### A file field's names in a column no field writes

```text
halogen: the admin panel's products resource: its form: the manual file upload keeps its files' names in manual_name, which no field of the form writes
```

Keep a field of the column that `StoreFileNamesIn` names. Shop's product form puts `form.NewHidden(&p.ManualName)` beside its [file upload](../../forms/file-upload.md).

### A rule for a column the form lacks

```text
halogen: the admin panel's products resource: its RulesFunc checks the sku column, which no field of its form writes: add a field of the column to the form, or remove the rules
```

Add the field that the resource's `RulesFunc` checks, or remove the rule. [Authorize a resource](../../users-and-access/authorization.md#add-user-dependent-validation) shows a `RulesFunc` that depends on the user.

### A field using the version name [#a-field-named-version]

```text
halogen: the admin panel's products resource: its form has a field named version, the key that a save's version takes: rename its column, or opt out with WithoutVersionCheck
```

Rename the column, or call `WithoutVersionCheck()` on the resource, which gives up [the check of concurrent edits](../../resources/lifecycle-hooks.md#stale-saves).

### A collaborative field without its drafts

```text
halogen: the admin panel's products resource's description editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel
```

Run `laravel halogen:install --collaboration`, which writes the draft store and its migration. Then register `CollaborationDrafts` on the panel before a rich editor [collaborates](../../panels/collaboration.md#collaborative-editing).

## See also

- Reference: [Diagnose a failed boot](boot-errors.md)
- How-to: [Validate input](../../forms/validation.md)
- How-to: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
