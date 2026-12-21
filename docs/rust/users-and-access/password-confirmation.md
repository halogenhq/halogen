---
title: "Ask for the password again"
description: Require a password or second factor before cancelling an order and set how long the panel accepts that confirmation.
type: how-to
related:
  - actions/confirmation
  - actions/reference
  - users-and-access/mfa
  - testing/accounts
prerequisites:
  - actions/write-an-action
---

An admin who cancels an order must have confirmed their identity recently. The panel asks for it on a page of its own, then brings the admin back to the order.

## Protect the action

`CancelOrder` is a [record action](../actions/write-an-action.md) of the orders with no input. `requires_confirmation()` asks the admin to agree to each cancellation, and `requires_password_confirmation()` checks how long ago the signed-in user last proved who they are:

::include[../../../rust/examples/shop/docs/users-and-access/src/password_confirmation.rs#users-and-access/password-confirmation/1]{meta='title="src/admin/actions/cancel_order.rs"'}

Add it to the orders resource's record actions. `authorize` keeps the decision about who cancels which order: an admin, and an order that is pending or processing.

The panel authorizes first. Without a recent confirmation, `handle` doesn't run: a JSON request gets a `423`, and an Inertia visit goes to `{panel}/confirm-password`, outside the tenant's path even when the order belongs to a tenant.

After the confirmation, the browser returns to the page that it came from. A record action submitted from the list opens its modal again, and the admin submits the cancellation once more. The panel keeps no copy of the submitted body.

The panel asks for the same confirmation before every [change of a second factor](mfa.md#confirm-before-a-factor-changes) and before it creates a [personal access token](../../integrations/access.md#let-users-create-tokens).

## What counts as a confirmation

The confirm page asks for the best proof that the user has:

| The user has | They confirm with |
|---|---|
| A [second factor](mfa.md) | Its code, a passkey or a recovery code. The password doesn't pass. |
| A password and no second factor | The password |
| Neither, as after [social login](social-login.md) | Their last login, for as long as a confirmation lasts |

A login counts for the last group alone, whose `auth_password()` is `None`. Once it's too old, the confirm page offers to log in again. Anyone else confirms even right after a login, since a stolen session holds that login too. The one exception is the [set-up that the panel requires](mfa.md#confirm-before-a-factor-changes).

A return with a remember cookie isn't a login here, and neither is an impersonation. An application with its [own login page](customize-auth-pages.md#delegate-login-to-the-application) records its logins itself.

## Choose a timeout

A confirmation lasts three hours, as Laravel's `auth.password_timeout`. `Panel::password_confirmation` takes another length of time for everything that the panel protects, such as 15 minutes with `laravel::time::ToSpan` in scope:

::include[../../../rust/examples/shop/docs/users-and-access/src/password_confirmation.rs#users-and-access/password-confirmation/2]{meta='title="src/admin/mod.rs"'}

A timeout shorter than a second panics as the panel builds. The session keeps the user's key with the confirmation's time, so an admin who starts [impersonating a colleague](impersonation.md) leaves their own confirmation behind, and the check reads the colleague's.

## Handle failed answers

A user gets five answers a minute from one network, an IPv4 address or an IPv6 `/64`, and a right one clears the count. An answer counts before the panel checks it, so requests sent at once get no more tries. Wrong answers also count by network, up to the [login limit](login.md#limit-failed-logins) that `Panel::login_rate_limit` sets. Over either limit, the answer field shows how long to wait.

A right answer dispatches `PasswordConfirmed`, and a wrong one `PasswordConfirmationFailed`. Both carry the panel, the user and the IP address.

## Test the requirement

The test fakes events, posts Olivia's password as the signed-in user, checks the redirect to `/admin` and matches the actor of `PasswordConfirmed`:

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/password_confirmation.rs#users-and-access/password-confirmation/3]{meta='title="tests/accounts.rs"'}

A test of `CancelOrder` itself starts from [`with_password_confirmed(&user)`](../testing/accounts.md#confirm-the-password). Move the clock past the timeout, and check that a refused run leaves the order open.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Confirm an action](../actions/confirmation.md)
- **Reference** [Security events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
