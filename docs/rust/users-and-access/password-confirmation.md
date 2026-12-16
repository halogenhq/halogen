---
title: "Ask for the password again"
description: Require a recent identity confirmation before a sensitive action and configure how long that confirmation lasts.
type: how-to
related:
  - actions/confirmation
  - actions/reference
  - users-and-access/mfa
  - testing/accounts
prerequisites:
  - actions/write-an-action
---

Require an admin to confirm their identity before cancelling an open order. Start with a [record action](../actions/write-an-action.md) that checks both the user and the order.

## Protect the action

`CancelOrder` implements `Action<OrderResource>` with no input. Its definition asks for consent on each run with `requires_confirmation()`. It also calls `requires_password_confirmation()` to check how recently the user proved their identity.

::include[../../../rust/examples/shop/docs/users-and-access/src/password_confirmation.rs#users-and-access/password-confirmation/1]{meta='title="src/admin/actions/cancel_order.rs"'}

Register the action in the resource's record actions. Only an admin can cancel a pending or processing order. The handler saves `OrderStatus::Cancelled` and returns the order number in a success message.

Without recent confirmation, the handler does no work. JSON requests get `423`. Browser requests go to `{panel}/confirm-password`, even from a tenant page.

Success returns users to the originating page. A record action opened from a list reopens its modal. The user submits again to run it.

The panel protects two operations of its own in the same way: every [change of a second factor](mfa.md#confirm-before-a-factor-changes) and the creation of a personal token.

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

The default window is three hours. To shorten it to 15 minutes, import `laravel::time::ToSpan` and add `Panel::password_confirmation` to the builder with your renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/password_confirmation.rs#users-and-access/password-confirmation/2]{meta='title="src/admin/mod.rs"'}

Use a positive fixed span. Months, years and nonpositive durations panic during construction. The session stores the user key and confirmation time, so [impersonation](impersonation.md) doesn't transfer the actor's confirmation.

## Handle failed answers

Each user and IP pair gets five answers per minute, and a right one clears the count. An answer counts before the panel checks it, so requests sent at once get no more tries. Wrong answers also count against the shared [IP login limit](login.md#limit-failed-logins). Over either limit, the answer field shows the wait.

`PasswordConfirmed` and `PasswordConfirmationFailed` record the user and client IP. Each operation still checks its own authorization.

## Test the requirement

Fake events and post Olivia's password as the signed-in user. The test checks the redirect to `/admin` and matches the actor on `PasswordConfirmed`.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/password_confirmation.rs#users-and-access/password-confirmation/3]{meta='title="tests/accounts.rs"'}

For a separate test of `CancelOrder`, supply `with_password_confirmed(&user)`. Advance the clock past the timeout and check that a refused run leaves the order unchanged.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Confirm an action](../actions/confirmation.md)
- **Testing** [Test account flows](../testing/accounts.md)
