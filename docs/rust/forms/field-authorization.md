---
title: Control who sees and changes a field
description: Use policy abilities to decide which field values a user receives and which submitted values may change.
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

Give staff read access to an order's status while reserving manual changes for admins. Choose a [policy ability](../concepts/authorization.md) according to whether a denied user may see the value.

## Let only some users change a field

`sets_status` takes `&User` and returns `user.is_admin()`. `OrderResource` uses it twice. `ToggleButtons::editable_for` keeps status visible to staff, while `DateTimePicker::visible_for` omits the shipping date for them.

::include[../../../rust/examples/shop/docs/forms/src/field_authorization.rs#forms/field-authorization/1]{meta='title="src/admin/resources/orders.rs"'}

The status choices, colours and icons come from `OrderStatus` through `HasOptions`, `HasColor` and `HasIcon`. The ability can return `bool` or `Access` and can run asynchronously. Halogen checks it when building the page and again on save.

A denied field skips validation and assignment, including its Create default. If the record needs a status for every user, supply it through the model, a hook or a server assignment.

## Show a field to some users

Use `visible_for` when the value itself is private. This `Form<Order>` adds only the shipping date. Users who fail `sets_status` receive neither the picker nor its value.

::include[../../../rust/examples/shop/docs/forms/src/field_authorization.rs#forms/field-authorization/2]{meta='title="src/admin/resources/orders.rs"'}

The restriction applies on Create, Edit and View, in simple-resource modals and option forms, and during URL prefill. Supplying the key directly doesn't grant access.

## Hide a group of fields from some users

Put `Section::visible_for` on **Status** to restrict both the status buttons and shipping date. Halogen excludes all children of a denied layout from the page, validation and writes.

::include[../../../rust/examples/shop/docs/forms/src/field_authorization.rs#forms/field-authorization/3]{meta='title="src/admin/resources/orders.rs"'}

You can also restrict a grid, group, fieldset, fused group, flex layout, tab or wizard step.

## Set a value the user never chooses

`Hidden::fill_on_create` assigns `Order::placed_at` on the server. The callback accepts the panel's `&User` and uses the clock for the timestamp.

::include[../../../rust/examples/shop/docs/forms/src/field_authorization.rs#forms/field-authorization/4]{meta='title="src/admin/resources/orders.rs"'}

The assignment exposes no input. A submitted timestamp can't replace it, and Edit preserves it. A different user type causes a server error on Create. Use a separate read-only field outside Create to display the time. An ordinary [hidden input](../../forms/field-basics.md#hidden) carries client data.

## Lock a form

Return an `Option<String>` from `form_locked` to explain why an order can't change. This resource returns a reason for `OrderStatus::Delivered` and `None` for other statuses.

::include[../../../rust/examples/shop/docs/forms/src/field_authorization.rs#forms/field-authorization/5]{meta='title="src/admin/resources/orders.rs"'}

Edit and simple-resource modals show the reason and remove save controls, shortcuts and autosave. An authorized update on a locked form returns `409` before validation. Halogen rechecks the decision under the record lock in the transaction.

The hook can run asynchronously and inspect the user. Delete and record actions have separate access checks.

## What the server enforces

Use an ability to keep data out of page props. [Expressions](../../forms/expressions.md) react to values the browser already holds. `dehydrated_when_hidden` can retain an expression-hidden value, but can't override a denial, operation restriction or disabled or read-only field.

The same checks apply to list items. Live hooks read visible state and can change only editable fields. Server form actions require the page's save authorization.

## See also

- Reference: [Field basics](../../forms/field-basics.md)
- Reference: [Validation rules](../../forms/validation.md#validation-rules)
- Explanation: [Form values and their lifecycle](../../forms/index.md#form-state)
- Testing: [Test forms](../testing/forms.md)
