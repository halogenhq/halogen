---
title: Ask for the password again
description: Require a password or second factor before cancelling an order and set how long the panel accepts that confirmation.
type: how-to
related:
  - actions/confirmation
  - actions/write-an-action
  - users-and-access/impersonation
  - testing/accounts
prerequisites:
  - actions/write-an-action
---

An admin who cancels an order must have confirmed their identity recently. The panel asks for the password if the admin has no second factor. Otherwise it asks for one of their [second factors](mfa.md), by a code or a passkey.

## Protect the action

Add `RequiresPasswordConfirmation` to the [record action](../actions/write-an-action.md). Keep the decision about who can cancel an order in `Authorize`.

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/cancel_order.go#users-and-access/password-confirmation/1]{meta='title="admin/cancel_order.go"'}

Include `action.NewRecordAction(CancelOrder{})` in the orders resource's `RecordActions`. The two checks serve different purposes. [`RequiresConfirmation`](../actions/confirmation.md) asks the admin to agree to each cancellation. `RequiresPasswordConfirmation` checks the age of the signed-in user's last identity confirmation.

Halogen checks authorization first. If the admin needs to confirm, the handler doesn't run. A JSON request receives `423`. An Inertia visit goes to `/admin/confirm-password`, outside the tenant path even when the order belongs to a tenant.

After confirmation the browser returns to the originating page. For a record action submitted from the list, Halogen includes the action name and record key in the return URL to reopen the modal. The admin submits the cancellation again. Halogen keeps no copy of the submitted action body.

Code of your own, such as a custom page's handler, asks for the same confirmation with `accounts.RequirePasswordConfirmation(ctx)` from Halogen's `halogenhq.dev/halogen/accounts`. It returns `nil` within the window and the `423` otherwise, after which the panel sends the visit to confirm and back.

## Choose a timeout

The default is three hours. Pass a `time.Duration` to `Panel.PasswordConfirmation` to shorten the window for every protected action on the panel.

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/panel.go#users-and-access/password-confirmation/2]{meta='title="admin/panel.go"'}

The session holds the user key and confirmation time. The elapsed time must be less than the timeout, so zero leaves no valid window. A negative duration fails the boot check with `halogen: PasswordConfirmation needs a non-negative timeout`.

An admin who starts [impersonating a colleague](impersonation.md) leaves their own confirmation behind. The check uses the colleague's identity.

## Handle failed answers

A user and IP address get five answers per minute on this panel, and a right one clears the count. An answer counts before the panel checks it, so requests sent at once get no more tries. A second limit counts failed confirmations by IP address across users and uses the panel's `LoginRateLimit` setting. Over either limit, the answer field shows how long to wait.

A wrong answer dispatches `accounts.PasswordConfirmationFailed`, and a right one `accounts.PasswordConfirmed`. Both events identify the panel, user and IP address.

## Test the requirement

Use `halogentest.ConfirmPassword` on the same browser that submits the action. For a user with a second factor, post `provider` and `code` to the confirmation route.

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/password_test.go#users-and-access/password-confirmation/3]{meta='title="admin/password_test.go"'}

Test the action with the clock frozen. Check the order after the `423` and again after confirmation. It should stay open until the next submission. Advance the clock by fifteen minutes and try another open order to check expiry.

## See also

- Explanation: [Users and access](index.md)
- Testing: [Test account flows](../testing/accounts.md)
- How-to: [Trace requests and audit security](../deployment/observability.md)
