---
title: Profile
description: Let users edit their details, verify an email change, confirm sensitive actions and delete their own accounts.
type: how-to
related:
  - users-and-access/login
  - users-and-access/registration
  - users-and-access/mfa
  - users-and-access/impersonation
  - testing/accounts
---

Register a [schema page](../rust/pages/schema-pages.md) as the profile to give each signed-in user a place to edit their own details.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/panel.go#users-and-access/profile/3]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Profile page | `profile` | `Profile` | Links the page from the user menu. |
| Password check | `current_password` | `CurrentPassword` | Checks a supplied password against the signed-in user's hash. |
| Address replacement | `email_change_verification` | `EmailChangeVerification` | Keeps the stored address until verification. |
| Confirmation window | `password_confirmation` | `PasswordConfirmation` | Sets how long a confirmation lasts. |
| Account closure | `account_deletion`, `account_deletion_for` | `AccountDeletion`, `AccountDeletionFor` | Enables deletion for everyone or for users a policy allows. |

## Edit account details

Generate the page with :rust[`cargo run -- make:halogen-page Profile --profile`]:go[`laravel make:halogen-page Profile --profile`]. Read the user's details in :rust[`mount`]:go[`MountFunc`] and save them in :rust[`submit`]:go[`SubmitFunc`]. Leave the current password empty. Require it only when the email changes.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/2]{meta='title="src/admin/pages/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/profile.go#users-and-access/profile/2]{meta='title="admin/profile.go"'}

The panel puts the profile first in the user menu. To manage [tokens and connected clients](../rust/integrations/access.md), add :rust[`AiAccess`]:go[`form.NewAIAccess`] to the form.

:::warning
If you write a replacement address directly, clear `email_verified_at` in the same write. Otherwise the account retains verification for an address the user hasn't verified.
:::

## Update the password

Enter the current password once and the replacement twice. The password form submits separately to `PUT {panel}/password`. It shares a limit of five attempts per user per minute with the current password check on the profile.

## Email change

Enable the flow and configure a [queue worker](../rust/deployment/workers.md) for both messages.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/email-change-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/panel.go#users-and-access/profile/email-change-1]{meta='title="admin/panel.go"'}

Implement :rust[`HasEmailChangeVerification` with `change_email` and `find_for_email_change`]:go[`accounts.HasEmailChangeVerification` with `ChangeEmail`]. Store the address and verification timestamp together. Keep a unique index on the address.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/email-change-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/profile/email-change-2]{meta='title="models/accounts.go"'}

Call :rust[`halogen::auth::request_email_change`]:go[`accounts.RequestEmailChange`] after checking uniqueness and the current password. A user can request two changes per minute.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/email-change-3]{meta='title="src/admin/pages/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/profile.go#users-and-access/profile/email-change-3]{meta='title="admin/profile.go"'}

The replacement address receives a verification link valid for one hour. Only the intended signed-in user can verify. The original address receives a reversal link valid for 24 hours. It works without a session and can block a pending change or undo a completed one.

Both links share a limit of six visits per minute per user and six per network. The panel emits `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. Check the stored address before and after opening the links.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/email-change-4]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/email-change/admin/profile_test.go#users-and-access/profile/email-change-4]{meta='title="admin/profile_test.go"'}

## Password confirmation

Require a recent identity check before cancelling an order. :rust[`requires_confirmation`]:go[`RequiresConfirmation`] asks whether to proceed. :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`] checks who is proceeding.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/password-confirmation-1]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/cancel_order.go#users-and-access/profile/password-confirmation-1]{meta='title="admin/cancel_order.go"'}

Authorization runs first. Without confirmation a JSON request gets `423`. The browser goes to `{panel}/confirm-password` and returns to the originating page. Submit the action again. The panel doesn't replay the request body.

:go[Use `accounts.RequirePasswordConfirmation(ctx)` in your own handler.]

### What counts as a confirmation

Users with an active [second factor](mfa.md) confirm with it. Other users enter their password. Only a user with neither can rely on a recent login. A remember cookie and impersonation don't qualify.

The default window is three hours for the same user in the same session. :rust[Choose at least one second.]:go[A negative duration fails boot. Zero leaves no window.]

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/password-confirmation-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/panel.go#users-and-access/profile/password-confirmation-2]{meta='title="admin/panel.go"'}

A user gets five attempts per minute from one network. A correct answer clears that count. Wrong answers also count toward the [network limit](login.md#limit-failed-logins). Listen for `PasswordConfirmed` and `PasswordConfirmationFailed` in :rust[`halogen::events`]:go[`accounts`].

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/profile.rs#users-and-access/profile/password-confirmation-3]{meta='title="tests/accounts.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/password-confirmation/admin/password_test.go#users-and-access/profile/password-confirmation-3]{meta='title="admin/password_test.go"'}

## Delete the account

:::warning
Deleting an account also removes records whose foreign keys cascade on deletion. Review those relationships before enabling this option.
:::

:::rust
Implement `HasAccountDeletion::delete_account` on the user.
:::

::include[../../rust/examples/shop/src/models/user.rs#users-and-access/profile/delete-account]{meta='title="src/models/user.rs"'}

:::go
Use `OnAccountDeletion` for cleanup before `model.Delete`. Enable deletion on the same panel.
:::

Restrict deletion to staff so admins must arrange a handover.

::include[../../rust/examples/shop/docs/users-and-access/src/profile.rs#users-and-access/profile/delete-account-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/profile/admin/panel.go#users-and-access/profile/delete-account-panel]{meta='title="admin/panel.go"'}

Deletion requires a profile and recent confirmation. A denied user sees the reason in place of the button. A direct request returns `403`. Impersonators can't delete the account.

The panel dispatches `AccountDeleted` and deletes the user in one transaction. It then ends the session and returns to login.
