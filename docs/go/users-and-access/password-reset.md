---
title: Let users reset a password
description: Send a single-use recovery link, customize the request and reset forms, and test delivery without sending mail.
type: how-to
related:
  - users-and-access/panel-access
  - users-and-access/customize-auth-pages
  - deployment/workers
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: passwordReset
---

A team member who forgets their password can choose **Forgot password?** on the login page. Configure mail and a queue worker first. Laravel for Go keeps reset tokens in the default cache. If you run several servers, use a store they all share.

## Enable the recovery pages

Call `PasswordReset` on the panel that handles recovery. Laravel for Go builds the link from the route named `password.reset`, so give that route to one panel in your application.

::include[../../../go/examples/shop/docs/users-and-access/password-reset/admin/panel.go#users-and-access/password-reset/1]{meta='title="admin/panel.go"'}

Both recovery pages ask for an email address, whatever `LoginField` your team logs in with. Laravel for Go finds the member with `FindByEmail` of the application's user provider, and its `auth.ModelUsers` reads the `email` column. The user model implements `mail.Recipient` to tell the mailer where to deliver the link. Shop imports `go.laravel.com/mail` in `models/user.go` and uses the member's email address.

::include[../../../go/examples/shop/models/user.go#users-and-access/password-reset/2]{meta='title="models/user.go"'}

If the user type lacks that method, registration fails with this message.

```text
halogen: the admin panel resets passwords by email, but its user type isn't a mail.Recipient: give it a MailAddress method
```

## Follow the reset flow

1. The member submits their email address at `/admin/forgot-password`. The panel dispatches `halogen.PasswordResetRequested` for a valid request. If the account exists and the [panel access ability](panel-access.md) allows it, the panel queues `auth.ResetPasswordEmail`.
2. The member opens `/admin/reset-password/{token}`. The link carries the address in its `email` query parameter. With tenants the path is `/admin/{token}/reset-password`. Opening the form checks the token and panel access without spending the token.
3. The member enters the replacement password twice. The form posts to `/admin/reset-password`. A successful reset consumes the token, ends the member's other sessions, dispatches `halogen.PasswordReset` and redirects to login.

A link lasts 60 minutes. A repeat request within 60 seconds sends no further message. A replacement link invalidates the earlier one. Opening an invalid, used or expired link shows **This link has expired**.

The request form gives the same answer for a queued message, an unknown address, denied access, a repeat request or a queue failure.

> If an account matches, we've emailed it a link to reset its password.

The panel waits at least 500 ms from the start of a request for a link, including one with invalid input. `Panel.Timebox` changes that minimum for login and link requests. A request that takes longer finishes without an extra wait and logs a warning.

Each form allows two submissions per minute per IP address. The reset form also allows two per minute per email address, with its capitals and accents left out. Over a limit the email field reports the wait immediately.

## Change the paths or forms

Set `RequestPasswordResetRouteSlug` for the request page and `ResetPasswordRouteSlug` for the reset page and its emailed links. Give each a distinct path segment.

For extra fields, call `PasswordResetPages(request, reset)`. Build each page with `halogen.NewAccountPage[D]()`, where `D` holds that page's additional input. Its `Form` appears above the built-in fields. Leave `email` to the panel, along with `password`, `password_confirmation` and `token` on the reset page.

Use `AuthenticateFunc` to check the validated extra input before account lookup or token verification. The panel still handles the limits and password confirmation.

## Diagnose delivery failures

Check application errors first. The panel reports a failure to queue mail without revealing it to the requester. Run `laravel queue:work` on the configured connection and check the mailer's destination. Shop uses the log mailer for local development. Keep recovery links out of production logs.

`halogen.PasswordResetRequested` carries the address of each request, and `halogen.PasswordReset` the member whose password changed. Laravel for Go's own `auth.PasswordResetLinkSent` fires only when a link goes out, so a request that the panel refused dispatches none.

In a test, use `mailtest.New(client)` and read the queued `auth.ResetPasswordEmail`. Open its URL with the query intact, submit the token, then open the link again and assert that `isExpired` is true. Use `halogentest.AssertSecurityEvent` with `eventtest.New(client)` to check both of the panel's events. Laravel for Go's [password reset guide](https://laravel.com/go/docs/0.x/passwords) covers the token and mail APIs.

## See also

- How-to: [Require verified email addresses](email-verification.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Run and develop a panel](../getting-started/development.md)
