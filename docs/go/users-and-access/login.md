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

A panel has a login page from the start, which takes staff back to the page they asked for. Decide first [who may use the panel](panel-access.md), and give the application its session authentication.

## Use the built-in login

The page is at `/admin/login` in a panel named `admin`. A guest who opens any other page of the panel lands there, and returns to the page they wanted once they log in. A user who is already logged in goes from the login page to the panel's home.

The form asks for the login, the password and **Remember me**. The login is the user's `email`, as in Shop, unless the panel's `LoginField` names another column. The inputs carry the `username` and `current-password` autocomplete tokens for password managers. An unknown account, a wrong password and a user whom the panel's access rule refuses all read **These credentials do not match our records.** With a [second factor](mfa.md) set up, the right credentials lead to its challenge. With a [passkey login](mfa.md#sign-in-with-a-passkey), the page also offers **Sign in with a passkey**, and the login field offers the device's passkeys as the browser autofills it.

The form works before the panel's JavaScript has loaded, and without it. The root view writes it into the page's HTML with its CSRF token, and the browser submits it as a plain form post. A success redirects to the intended page. A failure returns with its error and the login that was typed, never the password. When the script starts, it takes over the form with what the user has typed and the field they are in.

**Remember me** sets a cookie that logs the user in again for 400 days. `RememberFor` on the [`auth.Session`](https://laravel.com/go/docs/0.x/authentication#remembering-users) of the application's web group shortens that, for the application's login and the panel's alike. The cookie stands in for the password alone, so a second factor's challenge still shows.

**Log out** in the user menu ends the session and the user's remembered logins on every device, and returns to the login page.

## Limit failed logins

Five failures a minute are allowed from one network, an IPv4 address or an IPv6 `/64` as Laravel's own limits count, whatever the logins. `LoginRateLimit` takes another of Laravel Go's `rate.Limit`:

::include[../../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

A second limit allows five failures a minute for one login from one network, and can't be changed. It reads `Ana@example.com`, `ana@example.com` and `ána@example.com` as one login, since a database may match them to one account. A refusal by a [check of your own](customize-auth-pages.md#check-the-request-before-credentials) counts as a failure too, and a refused passkey counts against the first limit alone, since it names no login. A success clears the second limit and leaves the first as it is.

Past either limit, the panel refuses the attempt before it reads the password, dispatches `Lockout`, and shows the wait under the login field without emptying the form. `r.IP()` has to be the client's address for this to work. Behind a load balancer, [trust it as a proxy](https://laravel.com/go/docs/0.x/middleware#trusting-proxies), or every visitor shares one limit.

## Make every attempt take as long

An unknown login can be refused before any password is hashed, so the time of an answer could tell an attacker which accounts exist. The panel therefore holds each login attempt, each passkey sign-in and each request for a [reset link](password-reset.md), until its timebox has passed since the request began. A success waits as a failure does. The timebox is 500 milliseconds unless `Timebox` sets it:

::include[../../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}

Choose more than the slowest attempt takes on your servers, which is one password check at the application's hashing cost with the user's queries. An attempt that runs past the timebox answers when it is done, and logs the warning `Panel request overran its timebox` with both times. An attempt past a limit answers at once, since the limits don't depend on whether the account exists.

A timebox of zero or less fails the boot:

```text
halogen: the admin panel: the timebox 0s isn't positive: give Timebox a millisecond or more
```

## Move the login page

`LoginRouteSlug("sign-in")` serves the page at `{panel}/sign-in`. The slug is one path segment, different from those of the panel's other account pages, resources, pages and clusters. A slash fails the boot:

```text
halogen: the admin panel: the login page's slug "sign/in" isn't one path segment of letters, digits, - and _
```

To change the form itself, such as its notice, its fields' order or their help, [give the panel a page of your own](customize-auth-pages.md). `WithoutRevealablePasswords` takes the button that shows a password off every built-in account form. A password field of a resource has its own setting.

## Share an application login

`WithoutLogin` sends the panel's guests to the application's own login page, the route named `login`. `auth.RedirectIntended` returns them to the page they asked for. An Inertia visit loads the panel's page in full, so the application's answer may be any page.

The panel's access rule, its second factors and its email verification apply to a user who logged in there as well.

## Observe failures and success

The panel dispatches `halogen.LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut`, each with the panel and the IP address and none with a password, and logs each one. `LoggedIn.Remembered` is true for a user whom the remember cookie brought back, before any second factor's challenge. When that user returns through one of the application's own pages, the panel has no login to report.

Laravel Go's events of package `auth` fire beside them, once each, so a listener on those hears the application's login and the panel's. An attempt dispatches `auth.AttemptingLogin`, then `auth.LoggedIn` or `auth.LoginFailed`. An attempt past a limit dispatches `auth.LoginThrottled` alone. `auth.LoginFailed` names the `User` when the panel refused them, and has none after a wrong password.

[Server events](../reference/events.md) lists the events. An [account test](../testing/accounts.md) checks them with Laravel Go's event fake, for a wrong password and for a user whom the panel refuses.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Customize account forms](customize-auth-pages.md)
- How-to: [Let users reset a password](password-reset.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Reference: [Server events](../reference/events.md)
