---
title: "Configure login"
description: Configure the panel's login page, its redirects, remember-me, its limits on failed attempts and how long each attempt takes.
type: how-to
related:
  - users-and-access/customize-auth-pages
  - users-and-access/password-reset
  - users-and-access/mfa
  - concepts/security
  - testing/accounts
prerequisites:
  - users-and-access
filament: login
---

Give staff a password login that returns them to the page they asked for. Configure [panel admission](panel-access.md) and the application's session authentication first.

## Use the built-in login

The panel serves `/admin/login` by default. A guest who opens a protected page is sent there, and a successful login returns them to that page. A user who is already logged in and opens the login page goes to the panel's home.

The form asks for the user model's login column, `email` unless the panel's `LoginField` names another, the password and **Remember me**. Shop logs in by email. The inputs carry the `username` and `current-password` autocomplete tokens, so password managers fill them. An unknown account, a wrong password and a user whom the panel's rule refuses all see **These credentials do not match our records.** With second factors configured, correct credentials start a challenge instead of completing the login.

The page works from its first paint. The panel's root view draws the form in the page's HTML, with its CSRF token, and the browser can fill it and submit it as a plain form post before the panel's JavaScript has loaded, or without it. That post goes to the same route: a success redirects to the intended page, and a failure comes back to the login page with its error and the login that was typed, never the password. Once the panel's script runs, it replaces the form with its own and keeps what the user typed and where the focus was.

**Remember me** keeps the user logged in after the browser closes, with a cookie that lasts 400 days. Set `RememberFor` on the application's [`auth.Session`](https://laravel.com/go/docs/0.x/authentication#remembering-users) to shorten that for its own login and the panel's alike. The panel reads it from `auth.Session` in the application's web group. The cookie skips the password and leaves a second factor's challenge in place.

**Log out** in the user menu posts to `{panel}/logout`, ends the session and returns to the login page. It also ends the user's remembered logins on every device.

## Limit failed logins

Change the shared budget per address with `LoginRateLimit`, which takes Laravel for Go's `rate.Limit`:

::include[../../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

The default allows five failures a minute per IP address. A second, fixed budget allows five failures a minute for each pair of login and address. It counts `Ana@example.com`, `ana@example.com` and `ána@example.com` as one login, since a database can match all three to one account. A refusal by the [login page's own check](https://pkg.go.dev/halogenhq.dev/halogen#AccountPage.AuthenticateFunc) counts as a failure. A success clears the pair's failures, but not the address's.

Over either budget, the attempt is refused before the password is checked, and the panel dispatches `Lockout`. The form keeps its input and shows the wait under the login field. Trust the load balancer as a proxy, as Laravel for Go's [middleware guide](https://laravel.com/go/docs/0.x/middleware#trusting-proxies) shows, so that `r.IP()` is the client's address rather than the proxy's, which would give every visitor one shared budget.

## Make every attempt take as long

The time a login takes can tell an attacker whether an account exists: an unknown login answers before any password is hashed. The panel holds the password step of every login attempt, and every request for a [reset link](password-reset.md), until its timebox has passed since the request started, whether it found an account, checked a password or failed. The timebox is 500 milliseconds unless `Timebox` sets it:

::include[../../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}

Set it above the slowest attempt on your servers: one password check at the application's hashing cost, with the user's queries. An attempt that takes longer answers as soon as it is done and logs the warning `Panel request overran its timebox`, with the budget and the time it took, so raise the timebox when you see it. Nothing answers early: a success waits as a failure does. An attempt over a rate limit answers at once, since the limits count by address and login whether or not the account exists.

A timebox that isn't positive fails the boot:

```text
halogen: the admin panel: the timebox 0s isn't positive: give Timebox a millisecond or more
```

## Move the login page

`LoginRouteSlug("sign-in")` serves the page at `{panel}/sign-in`. Each account page's slug is one path segment, distinct from the panel's resources, pages and clusters. A slash fails the boot:

```text
halogen: the admin panel: the login page's slug "sign/in" isn't one path segment of letters, digits, - and _
```

`WithoutRevealablePasswords` hides the button that reveals a password on every built-in account form. A resource's password fields set their own.

## Share an application login

`WithoutLogin` sends guests of protected pages to the application's own login page, the route named `login`. Return the guest to the page they asked for with `auth.RedirectIntended` once it authenticates them. An Inertia visit loads the panel's page in full, which the application then takes there.

To keep the panel's handling of credentials while adding fields or a check, give the panel a login page of your own with `Login`, whose components show above the login fields and whose `AuthenticateFunc` checks a login before its password. [Password recovery](password-reset.md) and [verified addresses](email-verification.md) are separate flows that a panel turns on.

## Observe failures and success

`halogen.LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` name the panel and the IP address, without passwords, and the panel logs each. `LoggedIn.Remembered` is true when a remember cookie brought the user back, before any second factor's challenge. A user who first returns to one of the application's own pages is logged in there, and the panel records no login.

Laravel for Go's own events of package `auth` fire once beside them, so one listener hears the application's login and the panel's. An attempt dispatches `auth.AttemptingLogin`, then `auth.LoggedIn` or `auth.LoginFailed`. One over a budget dispatches `auth.LoginThrottled` alone. `auth.LoginFailed`'s `User` is a user whom the panel denied, and nil after a wrong password.

Test a wrong password and a user whom the panel refuses with Laravel for Go's event fake and session assertions. [Server events](../reference/events.md) lists the events.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Let users reset a password](password-reset.md)
- Reference: [Server events](../reference/events.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
