---
title: Confirm before running
description: Add a review step to cancellations, require recent identity confirmation for refunds and show why a user cannot run an action.
type: how-to
related:
  - actions/write-an-action
  - actions/rate-limits
  - testing/authorization
  - users-and-access
prerequisites:
  - concepts/writes
filament: Action
---

Before cancelling an order, let staff check which parcel stays in the warehouse. For a refund, the server also asks for proof that the admin is still at the keyboard. Start with a [record action](write-an-action.md) that authorizes the operation.

## Ask the user to confirm

List `action.NewRecordAction(CancelOrder{})` in the orders table's `RecordActions`. Call [`RequiresConfirmation`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.RequiresConfirmation) on an action with no fields to submit. Name the consequence in the description and the operation on the button:

::include[../../../go/examples/shop/docs/actions/confirmation/admin/cancel_order.go#actions/confirmation/1]{meta='title="admin/cancel_order.go"'}

Without a description, the medium modal asks **Are you sure you would like to do this?** A danger confirmation focuses the heading, which guards against an accidental submission with Enter. An action with fields already gives the user a step to review and submit, as [Ask for input in a modal](modals.md) shows.

## Show the record before the user confirms

[`Content`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.Content) shows a read-only [infolist](../../infolists/index.md) above the buttons, so the team checks the total, destination and notes without leaving the list. List `ReviewOrder{}` in place of `CancelOrder{}`. Embedding `CancelOrder` keeps its policy check and handler:

::include[../../../go/examples/shop/docs/actions/confirmation/admin/details.go#actions/confirmation/2]{meta='title="admin/details.go"'}

Halogen checks access before it loads the record's details. The modal shows its content at once and reads the record alone, so the entries keep to the order's own fields, with no lazy section and no relationship entry.

When the same question fits every order, set a fixed heading. List only one definition under `cancel-order`:

::include[../../../go/examples/shop/docs/actions/confirmation/admin/details.go#actions/confirmation/3]{meta='title="admin/details.go"'}

## Ask for the password first

The refund action records a payment that the store returned to a customer. [`RequiresPasswordConfirmation`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.RequiresPasswordConfirmation) checks the admin's identity before the refund is written:

::include[../../../go/examples/shop/docs/actions/confirmation/admin/refund_order.go#actions/confirmation/4]{meta='title="admin/refund_order.go"'}

The handler records the refund in the order's notes and cancels it. It calls no payment provider: connect your payment workflow before that success message stands for a real refund.

- A successful [password confirmation](../../users-and-access/profile.md#password-confirmation) lasts three hours unless the panel's `PasswordConfirmation` sets another duration.
- When a confirmation is due, the browser follows a redirect to confirm with an enabled second factor or the password. A JSON request receives `423`.
- The user submits the refund again after confirming. The first submission doesn't run on its own, and each submission passes `Authorize` for that order again.
- An AI client can't enter a password, so over MCP the refund answers `password_confirmation_required` and runs in the panel alone. [MCP confirmation](../integrations/mcp-server.md#confirm-destructive-runs) covers the runs that a client confirms.

## Show what a denied user may not do

Halogen hides a denied action by default. When a reason helps the team, return it from the policy with Laravel's `auth.Deny`. [`AuthorizationTooltip`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.AuthorizationTooltip) keeps the disabled trigger in view with that reason:

::include[../../../go/examples/shop/docs/actions/confirmation/admin/restock.go#actions/confirmation/5]{meta='title="admin/restock.go"'}

Here the policy explains who may change stock. A user who may change it still sees a separate restriction on archived products, from `DisabledFunc` and `Tooltip`.

- `AuthorizationNotification` shows the denial in a toast when the user presses the trigger.
- `AuthorizationMessage` gives the tooltip and the toast a message when the denial carries none, such as `auth.Allow(false)`.

The policy also refuses a direct request. Check both paths in an [authorization test](../testing/authorization.md).

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Limit how often an action runs](rate-limits.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
