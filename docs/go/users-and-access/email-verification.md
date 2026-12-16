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

Ask users to prove that they own their email address before the panel's pages open. Configure the panel's login, mail delivery and a user model that implements Laravel for Go's `auth.MustVerifyEmail`.

## Enable the verified-address gate

Call `EmailVerification` on the panel:

::include[../../../go/examples/shop/docs/users-and-access/email-verification/admin/panel.go#users-and-access/email-verification/1]{meta='title="admin/panel.go"'}

The user type implements `auth.MustVerifyEmail` with value receivers, as Laravel for Go's [verification guide](https://laravel.com/go/docs/0.x/verification#setting-up-verification) writes it, and `mail.Recipient`, whose `MailAddress` is where the links go. Shop's `User` keeps the time of the verification in its nullable `email_verified_at` column:

::include[../../../go/examples/shop/models/user.go#users-and-access/email-verification/2]{meta='title="models/user.go"'}

A user type without either fails the panel's boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel verifies email addresses, but User isn't an auth.MustVerifyEmail: give it HasVerifiedEmail and EmailForVerification methods with value receivers
```

Keep the panel's access rule open to unverified team accounts. The access rule runs before the verification gate, so an account that it refuses never reaches the prompt.

## Register the application’s verification handler

The link in Laravel for Go's `auth.VerificationEmail` opens the application's route named `verification.verify`, with the user's ID and a hash of their address in its `{id}` and `{hash}` parameters. Its handler calls `auth.VerifyEmail`, which checks the signed link and stores the verification, and then sends the user to the panel's prompt, which brings them back to the page they asked for:

::include[../../../go/examples/shop/docs/users-and-access/email-verification/verification/verification.go#users-and-access/email-verification/3]{meta='title="verification/verification.go"'}

Register it with the application's web routes, throttled so that no one can guess links:

::include[../../../go/examples/shop/docs/users-and-access/email-verification/routes/web.go#users-and-access/email-verification/3]{meta='title="routes/web.go"'}

These routes run the application's web stack, apart from the panel's own. `auth.VerifyEmail` reads the user from the session guard of that stack, so `bootstrap/app.go` appends `auth.Session` to it beside the routes:

::include[../../../go/examples/shop/docs/users-and-access/email-verification/bootstrap/app.go#users-and-access/email-verification/3]{meta='title="bootstrap/app.go"'}

An expired or changed link gets a `403`, and so does a link sent to another user or to an address other than the user's current one.

## Handle the prompt and resend

An unverified visit to the panel goes to `{panel}/verify-email`, which keeps a `GET` as the page to return to. A request that expects JSON gets a `403` with **Your email address is not verified.** A verified user returns to the page they asked for.

**Resend verification email** takes two requests a minute per user and queues another message. A third gets a `429` with a **Too many attempts** toast. The mails go through the queue, so a [worker](../deployment/workers.md) must run.

A save of the panel's profile asks the prompt for a link. When the save leaves the address unverified, the next visit leads to the prompt, which sends the link to the new address as it shows.

## Distinguish address replacement

The gate checks the stored address. A profile that writes a new address clears `email_verified_at`, and the gate then asks for a verification again. `auth.VerifyEmail` matches a link against the user's current address, so a link mailed to the old address stops working once the address changes. [Verify email changes](email-change.md) keeps the old address until the new one is verified.

Test an unverified request, a resend and the signed callback. Follow the redirect after the verification, and check that a JSON caller gets a status instead of the prompt. A test that opens the link logs in through the panel's form, so that the session's user is the one that the link verifies, and reads the link from `mailtest`'s queued `auth.VerificationEmail`. [Test account flows](../testing/accounts.md) covers the panel's other flows.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Decide who may use a panel](panel-access.md)
- How-to: [Let users sign up](registration.md)
- Testing: [Test account flows](../testing/accounts.md)
