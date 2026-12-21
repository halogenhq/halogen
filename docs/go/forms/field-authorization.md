---
title: Control who sees and changes a field
description: Decide which order fields a staff member can read or change and when to lock a delivered order.
type: how-to
related:
  - concepts/authorization
  - forms/field-basics
  - forms/expressions
  - testing/authorization
prerequisites:
  - forms
filament: Field visibility and authorization
---

Give staff read access to an order's status while you keep changes by hand for admins. Choose a [policy ability](../concepts/authorization.md) by whether a denied user may see the value. Use [expressions](../../forms/expressions.md) for conditions that follow other inputs.

## Let only some users change a field

`setsStatus` returns an `auth.Ability[models.User]` that admins pass. The orders' form passes it to the status buttons' `EditableFor`, which keeps the status visible to every member of staff, and to the shipment time's `VisibleFor`, which leaves the picker out for the others.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/1]{meta='title="admin/orders.go"'}

Halogen checks the ability when it builds the page and again on save. A denied field stays read-only and takes part in neither validation nor the write, its Create default included. When the record needs a status for every user, give the column a database default or assign it on the server.

## Show a field to some users

Use `VisibleFor` when the value itself is private. This form adds the shipment time alone, and a user whom `setsStatus` denies receives neither the picker nor its value.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/2]{meta='title="admin/orders.go"'}

A form field's ability governs that field alone. Restrict the table's column and the infolist's entry too when the value is private.

## Hide a group of fields from some users

Put `VisibleFor` on the **Status** section to restrict both the status buttons and the shipment time. Halogen leaves every child of a denied layout out of the page, the validation and the write, on a direct submit too.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/3]{meta='title="admin/orders.go"'}

A grid, group, fieldset, fused group, flex layout, tab or wizard step takes the same ability.

## Set a value the user never chooses

`form.NewHidden` with `FillOnCreateFunc` assigns `PlacedAt` on the server. The function takes the request's `ctx` and returns a value of the column's type.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/4]{meta='title="admin/orders.go"'}

The assignment shows no input. A submitted timestamp can't replace it, and Edit keeps it. A [Hidden](../../forms/field-basics.md#hidden) field without that function takes its value from the browser.

## Lock a form

Return a reason from `FormLockedFunc` to close a delivered order for editing, and an empty string to leave it open. Read the user from `ctx` when the lock depends on who edits.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/5]{meta='title="admin/orders.go"'}

The edit page shows the reason and hides its save controls. An authorized update of a locked record gets a `409` before validation. Halogen asks again with the record's row locked, inside the transaction. Delete and record actions have their own authorization.

## What the server enforces

Field access applies on the server, to the fields inside list items too. A live hook reads the visible state and changes editable fields alone. Form actions need the page's save authorization. `DehydratedWhenHidden` keeps a value that an expression hides in the write, and grants no ability.

## See also

- Reference: [Field basics](../../forms/field-basics.md)
- Reference: [Validation rules](../../forms/validation.md#validation-rules)
- Explanation: [Form values and their lifecycle](../../forms/index.md#form-state)
- Testing: [Test authorization](../testing/authorization.md)
