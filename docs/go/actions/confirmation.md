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

Before cancelling an order, let staff check which parcel will stay in the warehouse. For a refund, the server can also require proof that the admin is still at the keyboard. Start with a [record action](write-an-action.md) that authorizes the operation.

## Ask the user to confirm

Register `action.NewRecordAction(CancelOrder{})` in the orders table's `RecordActions`. Call [RequiresConfirmation](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.RequiresConfirmation) when there are no fields to submit. Name the consequence in the description and the operation on the button.

::include[../../../go/examples/shop/docs/actions/confirmation/admin/cancel_order.go#actions/confirmation/1]{meta='title="admin/cancel_order.go"'}

Without a description the medium modal asks **Are you sure you would like to do this?** A danger confirmation focuses the heading to avoid an accidental submission with Enter. An action with fields already gives the user a chance to review and submit.

## Show the record before the user confirms

Use [Content](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.Content) to display a read-only infolist above the buttons. The team can check the total, destination and notes without leaving the list. Register `ReviewOrder{}` in place of `CancelOrder{}`. Embedding `CancelOrder` keeps its policy check and handler.

::include[../../../go/examples/shop/docs/actions/confirmation/admin/details.go#actions/confirmation/2]{meta='title="admin/details.go"'}

Halogen checks access before loading record details. Keep the entries on the order itself. Modal content can't load sections lazily.

When the same question is enough for every order, choose a fixed heading. Register only one definition under `cancel-order`.

::include[../../../go/examples/shop/docs/actions/confirmation/admin/details.go#actions/confirmation/3]{meta='title="admin/details.go"'}

## Ask for the password first

The refund action records a payment the store has returned to a customer. Use [RequiresPasswordConfirmation](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.RequiresPasswordConfirmation) to check the admin's session before writing the refund.

::include[../../../go/examples/shop/docs/actions/confirmation/admin/refund_order.go#actions/confirmation/4]{meta='title="admin/refund_order.go"'}

A successful check lasts three hours by default. Set the interval with the panel's `PasswordConfirmation`. When confirmation is due, the browser follows a redirect to confirm with an enabled second factor or the password. A JSON request receives `423`.

Ask the user to submit the refund again after confirming. The original submission doesn't run automatically. Each submission still has to pass `Authorize` for that order.

## Show what a denied user may not do

Halogen hides denied actions by default. When a reason would help the team, return it with Laravel's `auth.Deny` in the policy. [AuthorizationTooltip](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.AuthorizationTooltip) keeps the disabled trigger visible with that reason.

::include[../../../go/examples/shop/docs/actions/confirmation/admin/restock.go#actions/confirmation/5]{meta='title="admin/restock.go"'}

Here the policy explains who can change stock. Even a user who can change it sees a separate restriction on archived products.

Use `AuthorizationNotification` to show the denial in a toast when the user presses the trigger. The policy also refuses a direct request. Check both paths in an [authorization test](../testing/authorization.md).

## See also

- How-to: [Write an action](write-an-action.md)
- How-to: [Limit how often an action runs](rate-limits.md)
- Explanation: [The life of a write](../concepts/writes.md)
