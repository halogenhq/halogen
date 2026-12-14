---
title: "Require verified email addresses"
description: Keep unverified users at an email prompt until the application verifies their address through a signed link.
type: how-to
related:
  - users-and-access/login
  - users-and-access/registration
  - users-and-access/email-change
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: emailVerification
---

Send unverified team members to an email prompt before they can open protected pages. Start with [login](login.md), mail delivery and a worker for verification mail.

## Enable the verified-address gate

Keep the renderer on your panel. This version of `panel()` enables password recovery and adds the verification gate with `email_verification()`.

::include[../../../rust/examples/shop/docs/users-and-access/src/email_verification.rs#users-and-access/email-verification/1]{meta='title="src/admin/mod.rs"'}

Derive `MustVerifyEmail` alongside `Authenticatable` on `User`. The derive reads `email` and `email_verified_at`. Implement `From<&User> for Address` to address the message.

::include[../../../rust/examples/shop/docs/users-and-access/src/email_verification.rs#users-and-access/email-verification/2]{meta='title="src/models/user.rs"'}

Admit unverified team members in the [panel rule](panel-access.md). Denying them there prevents them from reaching the prompt.

## Register the application’s verification handler

The panel supplies the prompt and resend routes. Your application handles the signed link in `VerificationEmail`. Register the following routes through the application's web routing in `src/app.rs`, with authentication on the verification route.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/email_verification.rs#users-and-access/email-verification/3]{meta='title="src/http.rs"'}

The route includes the user ID and email hash and allows six requests per minute. The marked `verify` handler takes `EmailVerification<User>` and awaits `verify()`. It redirects to the intended page, falling back to `home`, which sends users to `/admin`.

Keep these application routes separate from the panel stack. Register the marked handler for the verifying user type so Laravel for Rust can generate the signed link.

## Handle the prompt and resend

Unverified users visiting a protected page go to `{panel}/verify-email`. JSON requests receive `403`. **Resend verification email** allows two requests per minute per user. A verified user visiting the prompt returns to the intended page.

With registration enabled, the panel signs the user in and sends the first link when the prompt opens. If a profile save directly replaces the address, clear `email_verified_at` to require verification again.

## Distinguish address replacement

The gate checks the address already on the account. [Verify email changes](email-change.md) to keep the original address until the replacement passes verification and send a reversal link to the original inbox.

Test a direct visit before verification, a JSON request, a resend and the signed callback. Check where the user lands after verification.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Let users sign up](registration.md)
- **Testing** [Test account flows](../testing/accounts.md)
