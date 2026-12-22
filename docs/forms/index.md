---
title: Forms
description: Build a form from typed fields, follow a value through validation and choose a layout.
type: explanation
related:
  - forms/field-basics
  - forms/validation
  - forms/expressions
  - test-and-deploy/test-resources
---

A resource form defines what users can enter on Create and change on Edit. Start with the values the record stores. Pick a field for each value, then decide which values a user may change.

:::rust
Pass the model's typed columns to field constructors in the resource's `form` method. Return the form with its components in reading order.
:::

:::go
Give the resource's `Form` callback a model probe. Pass pointers to its fields to the constructors. The panel resolves those pointers to columns at boot.
:::

::include[../../rust/examples/shop/docs/forms/src/index.rs#forms/index/2]{meta='title="src/admin/resources/customers.rs" preview="A customer’s edit form with Name, Email, Phone and Country inputs holding Ethan Carter’s details, the required ones marked with an asterisk."'}

::include[../../go/examples/shop/docs/forms/index/admin/customers.go#forms/index/2]{meta='title="admin/customers.go"'}

Use [Field basics](field-basics.md) for labels, initial values, conditions and actions. The [setter grammar](setters.md) applies throughout the panel.

## Form state [#form-state]

Consider a product SKU. You can show it in capitals when the form opens, reject a duplicate when the user leaves the field and clean up whitespace before saving. Each change belongs at a different point.

1. **Fill the form.** Create starts from defaults. Edit loads the record. A hydration hook can change a typed value before the field formats it for display.
2. **React to input.** [Expressions](expressions.md) read current values in the browser. Use a live hook when a change needs the server, such as looking up a customer's country.
3. **Prepare the submission.** Halogen checks which fields the user can write. It cleans text and converts displayed values to the values the rules should check.
4. **Validate and save.** [Validation](validation.md) reports errors against the affected fields. A final transformation can change a validated value before the record is written.

::include[../../rust/examples/shop/docs/forms/src/index/form_state.rs#forms/index/form-state-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/index/form-state/admin/products.go#forms/index/form-state-1]{meta='title="admin/products.go"'}

For changes that involve several fields, use [resource hooks](../resources/lifecycle-hooks.md). :rust[`mutate_before_fill`]:go[`MutateBeforeFill`] prepares Edit data. :rust[`mutate_before_create` and `mutate_before_save`]:go[`MutateBeforeCreate` and `MutateBeforeSave`] prepare the write.

A display transformation alone doesn't update the database. Pair the two directions when a field displays a different unit from the one the model stores. See [Transform values](expressions.md#transforming-values).

Use [extra inputs](field-basics.md#extra-inputs) for a decision such as whether to email a confirmation. The hook can read it without adding a column to the order. Action modals can also collect typed input independently of a record.

[Drafts and autosave](drafts-and-autosave.md) covers interrupted edits. [Translatable fields](translatable-fields.md) covers records with a value for each language.

## Fields

- Collect [text, numbers and codes](text-input.md).
- Choose from a [list](select.md) or find [related records](relationship-select.md).
- Show [all choices together](checkbox-list.md) or edit a [boolean](toggle.md).
- Pick [dates and times](date-time-picker.md), [ranges, colors and icons](slider.md).
- [Upload files](file-upload.md) or [edit formatted content and code](rich-editor.md).
- Store [tags and key-value pairs](tags-input.md) or [repeat forms and blocks](repeater.md).

## Layout

Start with [columns and groups](layout.md). Use [sections, tabs and steps](sections.md) when a user needs to work through a longer form.

## Why the same declaration drives both sides

If the user marks an order as shipped, the browser can ask for the shipping date immediately. The server must still check that condition when a request arrives without the date.

Like Filament, Halogen puts that condition on the field. A typed expression gives the browser and server the same rule to evaluate. A server callback can read a record or query a database, so the browser sends a request to run it. Choose an expression when the answer is already in the form.

Keep permission decisions in [field authorization](../users-and-access/authorization.md). Verify allowed and rejected submissions with [form tests](../test-and-deploy/test-resources.md#forms).
