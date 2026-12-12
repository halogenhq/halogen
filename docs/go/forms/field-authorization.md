---
title: Control who sees and changes a field
description: Decide which order fields a staff member can read or change and when to lock a delivered order.
type: how-to
related:
  - concepts/authorization
  - forms/field-basics
  - forms/expressions
  - forms/hidden
  - testing/authorization
prerequisites:
  - forms/form-state
filament: Field visibility and authorization
---

Use a policy ability when access depends on the signed-in user. Decide first whether the user may read the value. Use [expressions](expressions.md) for conditions that follow other inputs.

## Let only some users change a field

Shop lets every member of staff read the status. Only admins can set it by hand. Pass a function returning `auth.Ability[models.User]` to `EditableFor`.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/1]{meta='title="admin/orders.go"'}

Halogen checks the ability when preparing the form and again when saving. A denied field stays read-only and contributes neither validation nor a write. A create default on that field won't supply a required value for a denied user. Give the column a database default or assign it on the server.

## Show a field to some users

Use `VisibleFor` to withhold the control and its form value. The status stays readable in the example above, but only admins see the shipment time.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/2]{meta='title="admin/orders.go"'}

Check separate table columns and infolist entries when the value itself is private. A form field's ability governs its own presentation and writes.

## Hide a group of fields from some users

Put the ability on a section to apply it to all its children. The same rule works on grids, groups, tabs and wizard steps. Denied children stay out of validation on a direct submission too.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/3]{meta='title="admin/orders.go"'}

## Set a value the user never chooses

For a server timestamp, replace the placement picker with `NewHidden` and `FillOnCreateFunc`. Return the column's type from the callback. The submitted value can't override the assignment, and editing the order preserves it.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/4]{meta='title="admin/orders.go"'}

A [Hidden](hidden.md) field without that callback still takes input from the browser.

## Lock a form

Return a nonempty reason from `FormLockedFunc` to close the order for editing. An empty string leaves it open. Read the user from `ctx` if the lock depends on who's editing.

::include[../../../go/examples/shop/docs/forms/field-authorization/admin/orders.go#forms/field-authorization/5]{meta='title="admin/orders.go"'}

The edit form shows the reason and hides its save controls. An authorized update to a locked record gets a 409 before validation. Halogen checks again with the row locked in the transaction. Delete and record actions have their own authorization.

## What the server enforces

Field access applies on the server, including fields inside list items. Live hooks can read visible state and patch editable fields. Form actions need permission to save. `DehydratedWhenHidden` can keep an expression-hidden value in the write. It can't grant a policy ability.

## See also

- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
