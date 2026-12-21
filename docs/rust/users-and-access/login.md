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

Return staff to the page they asked for after they sign in. Configure the session guard and [panel admission](panel-access.md) first. Apply the login settings below to your existing panel with its renderer.

## Use the built-in login

A guest visiting a protected page goes to `/admin/login` by default. After login, the panel redirects to the intended page. A signed-in user visiting the login page goes home.

The form asks for the model's login field, a password and **Remember me**. Shop uses email. The form trims the login and supplies `username` and `current-password` autocomplete hints.

The server includes the form and CSRF token in the initial HTML. Users can submit before JavaScript loads or with scripts disabled. A failed post returns the login and error to the form and discards the password. When the renderer takes over, it preserves typed input and focus.

Unknown accounts, incorrect passwords and denied admission all produce **These credentials do not match our records.** Users with an active second factor must pass its challenge before login completes. With a [passkey login](mfa.md#sign-in-with-a-passkey), the page also offers **Sign in with a passkey**, and the login field offers the device's passkeys as the browser autofills it.

**Remember me** keeps the user signed in after the browser closes, with a cookie that lasts 400 days. To shorten that for the application's own login and the panel's alike, call `remember_for` where the application registers its [session guard](https://laravel.com/rust/docs/0.x/authentication#remembering-users). The cookie skips the password and leaves a second factor's challenge in place.

**Log out** posts to `{panel}/logout`, ends the session and returns to login. It also ends the user's remembered logins on every device.

## Limit failed logins

The default allows five failures per minute per network: an IPv4 address, or an IPv6 `/64`, as Laravel's own limits count. To allow ten, import `laravel::rate_limit::Limit` and pass `Limit::per_minute(10)` to `Panel::login_rate_limit`.

::include[../../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/1]{meta='title="src/admin/mod.rs"'}

A separate limit allows five failures per minute for each login and network. It counts `Ana@example.com`, `ana@example.com` and `ána@example.com` as one login, since a database can match all three to one account. A refusal by a custom authentication check counts against both limits, and a refused passkey against the network's alone, since it names no login. Success clears the pair's failures and leaves the network's count intact.

Over either limit, the panel skips the password check and shows the wait under the login field. The form keeps its input. Configure trusted proxies so `request.ip()` identifies the client. Otherwise everyone behind a proxy can share one limit.

## Make every attempt take as long

A lookup that finds no account can finish before a password check would. To reduce that timing difference, the panel waits until 500 milliseconds have elapsed for the password step, a passkey sign-in and [reset link requests](password-reset.md).

To set an 800 millisecond budget, import `laravel::time::ToSpan` and pass the span to `Panel::timebox`.

::include[../../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/2]{meta='title="src/admin/mod.rs"'}

Measure a full password check and its queries on your servers. Choose a budget above the slowest attempt. Success and failure both wait out the budget. An overrun returns when the work finishes and logs `Panel request overran its timebox` with the budget and elapsed time.

Rate-limited attempts return immediately. A nonpositive span or one containing months or years panics during construction.

## Move the login page

Set `login_route_slug("sign-in")` to serve `{panel}/sign-in`. Give each account page a distinct segment that doesn't collide with a resource, page or cluster. A slash fails boot.

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

Use `without_revealable_passwords()` to hide password reveal buttons on all built-in account forms. Resource fields control their own buttons.

## Share an application login

Call `without_login()` to send guests to the application handler marked `#[laravel::auth::page(login)]`. Redirect to the intended page after authentication. Panel login links then point to the panel root, which sends guests to that handler.

To keep panel authentication and change the fields, [customize the account forms](customize-auth-pages.md). Enable [email verification](email-verification.md) separately.

## Observe failures and success

Listen for `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` of `halogen::events`, which name the panel and the IP address and omit passwords. `LoggedIn::remembered` is true when a remember cookie brought the user back, before any second factor's challenge. A user who first returns to one of the application's own pages is logged in there, and the panel records no login.

Laravel's own events of `laravel::auth::events` fire once beside them, so one listener hears the application's login and the panel's. An attempt dispatches `AttemptingLogin`, then `LoggedIn` or `LoginFailed`. One over a limit dispatches `LoginThrottled` alone. `LoginFailed::user` holds a user whom the panel denied, and is `None` after a wrong password.

In [account tests](../testing/accounts.md), check both events and session state for a wrong password and for a user denied admission.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Let users reset a password](password-reset.md)
- **How-to** [Configure second factors](mfa.md)
- **Reference** [Account events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
