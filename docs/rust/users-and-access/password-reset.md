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

Both recovery pages ask for an email address, whatever your users log in with. Laravel for Rust finds the account through `UserProvider::find_by_email`, which needs nothing more on a model that logs in by email. When `#[auth(username)]` marks another field, implement `find_by_email` in the application's own user provider. Until you do, no request sends a link, and the panel reports an error that names the method.

Laravel for Rust queues `ResetPasswordEmail` to the user's email address with their name. The token belongs to the address that the user entered, and the link carries it.

## Follow the reset flow

The link on the login form opens `{panel}/forgot-password`. An accepted request always shows **If an account matches, we've emailed it a link to reset its password.** Unknown addresses, denied admission, repeat requests within a minute and queue failures get the same answer.

Link requests wait for the [login timebox](login.md#make-every-attempt-take-as-long), 500 milliseconds by default. If lookup and queueing take longer, the panel logs a warning and responds when they finish.

The emailed link opens `{panel}/reset-password/{token}`. It works once and expires after 60 minutes. An invalid or expired token shows **This link has expired** and offers another request. A successful reset changes the password, ends other sessions and returns the user to login.

Each form allows two requests per minute per network, an IPv4 address or an IPv6 `/64`. The reset form also limits each email address to two per minute, with its capitals and accents left out. Over the limit, the form keeps its input and shows the wait immediately.

## Change the paths or forms

Set `request_password_reset_route_slug` for the request form and `reset_password_route_slug` for the form linked in the email. Choose distinct segments that leave resource and page slugs available.

Use `password_reset_pages::<Q, R>()` to provide your own `RequestPasswordReset` and `ResetPassword` types. [Custom reset forms](customize-auth-pages.md#replace-the-password-reset-pages) retain token handling, limits and the timebox.

## Diagnose delivery failures

Check application error reports for queue failures. The browser message can't confirm delivery. Run `cargo run -- queue:work` or use a synchronous queue locally. Check that the public application URL points to the panel's host.

`halogen::events::PasswordResetRequested` carries the address of each request, and `PasswordReset` the user whose password changed. Laravel's own `PasswordResetLinkSent` fires only when a link goes out, so a request that the panel refused dispatches none.

Use event fakes for these events. Follow the emailed link in an account test and check that a second use fails.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Configure login](login.md)
- **How-to** [Verify replacement email addresses](email-change.md)
- **Testing** [Test account flows](../testing/accounts.md)
