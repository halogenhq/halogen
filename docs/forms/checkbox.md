---
title: Checkbox
description: Let your team answer yes or no with a checkbox, or confirm a statement.
type: reference
related:
  - forms/toggle
  - forms/checkbox-list
  - forms/fields
  - forms/validation
filament: Checkbox
api:
  rust: halogen::form::Checkbox
  go: halogenhq.dev/halogen/form.Checkbox
---

## Introduction

A checkbox lets your team answer yes or no. You may add one by passing a boolean column to :rust[`Checkbox::new`]:go[`form.NewCheckbox`]:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-1]{meta='title="src/admin/resources/orders.rs" preview="A checked Gift wrap checkbox with a line about the packing slip under its label."'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/orders.go#forms/toggle/checkbox-1]{meta='title="admin/orders.go"'}

A checked box saves `true`, and an unchecked box saves `false`.

A [toggle](toggle.md) saves the same values, so you may choose the one that reads better. A toggle suits a setting, such as whether a product is featured. A checkbox suits a statement that someone confirms. To let your team check several options, use a [checkbox list](checkbox-list.md).

Like every field, a checkbox also has methods such as :rust[`label`]:go[`Label`] and :rust[`helper_text`]:go[`HelperText`]. You may read about them on the [fields page](fields.md).

## Checking the box in advance

By default, the box starts unchecked on the create page. You may start with it checked using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-3]{meta='title="src/admin/resources/orders.rs" preview="A checked Gift wrap checkbox."'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/orders.go#forms/toggle/checkbox-3]{meta='title="admin/orders.go"'}

If the answer depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]. In this example, the box starts checked for an admin:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-default-with]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/orders.go#forms/toggle/checkbox-default-with]{meta='title="admin/orders.go"'}

A default is only used when creating a record. It never changes a record that already exists.

## Requiring the box to be checked

Sometimes a form should only go through when someone agrees to a statement. You may require this using the :rust[`accepted`]:go[`Accepted`] method. In this example, an action asks about the refund before it cancels an order:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-4]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/cancel_order.go#forms/toggle/checkbox-4]{meta='title="admin/cancel_order.go"'}

Halogen checks this on the server when the form is submitted. If the box isn't checked, an error appears below it.

:::warning
The :rust[`required`]:go[`Required`] method doesn't do this. An unchecked box still sends `false`, which counts as a value.
:::

### Requiring the box to be unchecked

You may also ask for the opposite using the :rust[`declined`]:go[`Declined`] method. Here, the person cancelling an order must confirm that its parcel hasn't left:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/checkbox.rs#forms/toggle/checkbox-declined]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/checkbox/admin/cancel_order.go#forms/toggle/checkbox-declined]{meta='title="admin/cancel_order.go"'}

This only checks the answer. If the action should look at the parcel itself, check that in the action.

A checkbox can't be both accepted and declined. If you call both methods, the panel doesn't start.

## Available methods

This table lists every method on this page. A checkbox also has the [methods that all fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Starting state | `default`, `default_with` | `Default`, `DefaultFunc` | Check the box in advance on the create page. |
| Agreement | `accepted` | `Accepted` | Require the box to be checked. |
| Refusal | `declined` | `Declined` | Require the box to be unchecked. |
