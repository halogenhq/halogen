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

An admin who cancels an order must have confirmed their identity recently. The panel asks for it on a page of its own, then brings the admin back to the order.

## Protect the action

Add `RequiresPasswordConfirmation` to the [record action](../actions/write-an-action.md). Keep the decision about who can cancel an order in `Authorize`:

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/cancel_order.go#users-and-access/password-confirmation/1]{meta='title="admin/cancel_order.go"'}

Include `action.NewRecordAction(CancelOrder{})` in the orders resource's `RecordActions`. The two checks serve different purposes. [`RequiresConfirmation`](../actions/confirmation.md) asks the admin to agree to each cancellation. `RequiresPasswordConfirmation` checks how long ago the signed-in user last proved who they are.

The panel authorizes first. Without a recent confirmation, `Handle` doesn't run: a JSON request gets a `423`, and an Inertia visit goes to `/admin/confirm-password`, outside the tenant's path even when the order belongs to a tenant.

After the confirmation, the browser returns to the page that it came from. For a record action submitted from the list, the return URL carries the action's name and the record's key, which open the modal again. The admin submits the cancellation once more. The panel keeps no copy of the submitted body.

Code of your own, such as a custom page's handler, asks for the same confirmation with `accounts.RequirePasswordConfirmation(ctx)` from `halogenhq.dev/halogen/accounts`. It returns `nil` within the window and the `423` otherwise, after which the panel sends the visit to confirm and back. The panel asks for it itself before every [change of a second factor](mfa.md#confirm-before-a-factor-changes) and before it creates a [personal access token](../../integrations/access.md#let-users-create-tokens).

## What counts as a confirmation

The confirm page asks for the best proof that the user has:

| The user has | They confirm with |
|---|---|
| A [second factor](mfa.md) | Its code, a passkey or a recovery code. The password doesn't pass. |
| A password and no second factor | The password |
| Neither, as after [social login](social-login.md) | Their last login, for as long as a confirmation lasts |

A login counts for the last group alone, whose `AuthPassword` returns an empty string. Once it's too old, the confirm page offers to log in again. Anyone else confirms even right after a login, since a stolen session holds that login too. The one exception is the [set-up that the panel requires](mfa.md#confirm-before-a-factor-changes).

A return with a remember cookie isn't a login here, and neither is an impersonation. An application with its [own login page](customize-auth-pages.md#delegate-login-to-the-application) records its logins itself.

## Choose a timeout

A confirmation lasts three hours. `Panel.PasswordConfirmation` takes a `time.Duration` for everything that the panel protects:

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/panel.go#users-and-access/password-confirmation/2]{meta='title="admin/panel.go"'}

The time since the confirmation must be less than the timeout, so zero leaves no window. A negative duration fails the boot:

```text
halogen: PasswordConfirmation needs a non-negative timeout
```

The session keeps the user's key with the confirmation's time. An admin who starts [impersonating a colleague](impersonation.md) leaves their own confirmation behind, and the check reads the colleague's.

## Handle failed answers

A user gets five answers a minute on this panel from one network, an IPv4 address or an IPv6 `/64`, and a right one clears the count. An answer counts before the panel checks it, so requests sent at once get no more tries. A second limit counts failed confirmations by network across users, under the panel's `LoginRateLimit`. Over either limit, the answer field shows how long to wait.

A wrong answer dispatches `accounts.PasswordConfirmationFailed`, and a right one `accounts.PasswordConfirmed`. Both carry the panel, the user and the IP address.

## Test the requirement

`halogentest.ConfirmPassword` posts the password from the browser that submits the action. For a user with a second factor, post `provider` and `code`, or a `recovery_code`, to the confirm route instead:

::include[../../../go/examples/shop/docs/users-and-access/password-confirmation/admin/password_test.go#users-and-access/password-confirmation/3]{meta='title="admin/password_test.go"'}

Test the action with the clock frozen. Check the order after the `423` and again after the confirmation: it stays open until the next submission. Move the clock by fifteen minutes and try another open order to check that the confirmation expires. [Test account flows](../testing/accounts.md#confirm-the-password) covers `halogentest.WithPasswordConfirmed`, which starts a session that already confirmed.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Confirm an action](../actions/confirmation.md)
- Reference: [Security events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
