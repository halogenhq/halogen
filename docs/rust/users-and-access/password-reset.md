---
title: "Let users reset a password"
description: Send queued recovery links with one answer and one timing for every request, single-use tokens, expiry and the end of other sessions.
type: how-to
related:
  - users-and-access/login
  - users-and-access/customize-auth-pages
  - deployment/workers
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: passwordReset
---

Let staff request a password reset by email from [login](login.md). Configure mail delivery and a queue worker before offering recovery.

## Enable the recovery pages

Add `Panel::password_reset` to your panel alongside the renderer. Users get a **Forgot password?** link on the login form.

::include[../../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/1]{meta='title="src/admin/mod.rs"'}

The user model supplies the mail recipient. This example derives `Authenticatable` and `MustVerifyEmail`, skips the password and remember token during serialization, and implements `From<&User> for Address`.

::include[../../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/2]{meta='title="src/models/user.rs"'}

Laravel for Rust queues `ResetPasswordEmail` to the user's email address with their name. The token belongs to the login value. Keep that value unchanged throughout the reset.

## Follow the reset flow

The link on the login form opens `{panel}/forgot-password`. An accepted request always shows **If an account matches, we've emailed it a link to reset its password.** Unknown accounts, denied admission, repeat requests within a minute and queue failures get the same answer.

Link requests wait for the [login timebox](login.md#make-every-attempt-take-as-long), 500 milliseconds by default. If lookup and queueing take longer, the panel logs a warning and responds when they finish.

The emailed link opens `{panel}/reset-password/{token}`. It works once and expires after 60 minutes. An invalid or expired token shows **This link has expired** and offers another request. A successful reset changes the password, ends other sessions and returns the user to login.

Each form allows two requests per minute per IP address. The reset form also limits each login to two per minute. Over the limit, the form keeps its input and shows the wait immediately.

## Change the paths or forms

Set `request_password_reset_route_slug` for the request form and `reset_password_route_slug` for the form linked in the email. Choose distinct segments that leave resource and page slugs available.

Use `password_reset_pages::<Q, R>()` to provide your own `RequestPasswordReset` and `ResetPassword` types. [Custom reset forms](customize-auth-pages.md#replace-the-password-reset-pages) retain token handling, limits and the timebox.

## Diagnose delivery failures

Check application error reports for queue failures. The browser message can't confirm delivery. Run `cargo run -- queue:work` or use a synchronous queue locally. Check that the public application URL points to the panel's host.

Use event fakes for `PasswordResetRequested` and `PasswordReset`. Follow the emailed link in an account test and check that a second use fails.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Configure login](login.md)
- **How-to** [Verify replacement email addresses](email-change.md)
- **Testing** [Test account flows](../testing/accounts.md)
