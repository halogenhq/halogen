---
title: Let users reset a password
description: Email a single-use recovery link, set its paths and forms, and test the flow without sending mail.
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

A team member who forgets their password chooses **Forgot password?** on the login page and receives a link by email. Configure the mailer and a [queue worker](../deployment/workers.md) first. Laravel for Go keeps the reset tokens in the default cache, which several servers must share.

## Enable the recovery pages

Call `PasswordReset` on the panel that handles the recovery. Laravel for Go builds the emailed link from the route named `password.reset`, so one panel of an application offers it:

::include[../../../go/examples/shop/docs/users-and-access/password-reset/admin/panel.go#users-and-access/password-reset/1]{meta='title="admin/panel.go"'}

Both pages work with an email address, whatever `LoginField` the team logs in with. The account is the one that `FindByEmail` of the application's user provider returns, and `auth.ModelUsers` looks in the `email` column. The mail goes to the address that the user type gives as a `mail.Recipient`. Shop's model returns its own:

::include[../../../go/examples/shop/models/user.go#users-and-access/password-reset/2]{meta='title="models/user.go"'}

A user type without that method fails the boot:

```text
halogen: the admin panel resets passwords by email, but its user type isn't a mail.Recipient: give it a MailAddress method
```

## Follow the reset flow

1. The member submits their address at `/admin/forgot-password`, and the panel dispatches `halogen.PasswordResetRequested`. When the account exists and the [panel's access rule](panel-access.md) lets it in, the panel queues `auth.ResetPasswordEmail`.
2. The link opens `/admin/reset-password/{token}` with the address in its `email` parameter, or `/admin/{token}/reset-password` in a panel whose tenants come right after its path, as in `/admin/{tenant}`. Opening it checks the token and the access, and leaves the token valid.
3. The member types the new password twice. The panel saves it, spends the token, ends the member's other sessions, dispatches `halogen.PasswordReset` and goes to the login page.

A link lasts 60 minutes, and a later one replaces it. A second request within 60 seconds sends nothing. A link that is spent, replaced, expired or made up opens **This link has expired**.

The request form gives one answer for a link that went out, an unknown address, a refused user, an early repeat and a mail that failed to queue:

> If an account matches, we've emailed it a link to reset its password.

Its answer also takes at least 500 ms, so its time tells nothing either. `Timebox` sets that minimum for the login and for this form, as [Configure login](login.md#make-every-attempt-take-as-long) explains.

Each form takes two submissions a minute from one network, an IPv4 address or an IPv6 `/64`. The form that sets the password takes two a minute for one email address as well, whatever its capitals and accents. Past a limit, the email field says how long to wait.

## Change the paths or forms

`RequestPasswordResetRouteSlug` names the path of the form that asks for a link, and `ResetPasswordRouteSlug` the path that the link opens. Each is one path segment that nothing else in the panel uses.

`PasswordResetPages` takes the place of `PasswordReset` when you give the panel [two pages of your own](customize-auth-pages.md#replace-the-password-reset-pages). Those pages arrange the fields, ask for more input and check a request before the account or the token is looked at. Tokens, limits and the single answer stay the panel's.

## Diagnose delivery failures

Look in the application's error reports first: a mail that can't be queued is reported there, and the browser never shows it. Then check that `laravel queue:work` runs on the configured connection, and where the mailer delivers. The link has the scheme and the host that the request arrived with, so an application behind a load balancer has to [trust its proxies](https://laravel.com/go/docs/0.x/middleware#trusting-proxies). Shop's log mailer writes each link to the log, which suits development alone.

`halogen.PasswordResetRequested` carries the address of every request, and `halogen.PasswordReset` the member whose password changed. Laravel for Go's `auth.PasswordResetLinkSent` fires only when a link goes out.

In a test, `mailtest.New(client)` holds the queued `auth.ResetPasswordEmail`. Open its URL with the query, submit the token, then open the link again and check that `isExpired` is true. `halogentest.AssertSecurityEvent` reads the panel's events from `eventtest.New(client)`. [Test account flows](../testing/accounts.md) covers the other flows, and Laravel for Go's [password guide](https://laravel.com/go/docs/0.x/passwords) the tokens and the mail.

## See also

- How-to: [Customize account forms](customize-auth-pages.md)
- How-to: [Require verified email addresses](email-verification.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Testing: [Test account flows](../testing/accounts.md)
