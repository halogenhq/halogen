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

Configure session authentication and [panel access](panel-access.md) before you set up login. The panel returns staff to the page they requested after they sign in.

## Use the built-in login

Guests who open a protected page go to `/admin/login` on the default panel. If a signed-in user visits the login page, the panel sends them home.

The form uses the model's login field and trims its value. Shop uses email. The form also asks for a password and offers **Remember me**. The `username` and `current-password` autocomplete hints identify the inputs to password managers.

The initial HTML includes the form and CSRF token. A plain form post works before JavaScript loads or with scripts disabled. On failure, the form shows the error and keeps the login, discarding the password. The renderer preserves input and focus when it takes over.

Unknown accounts, wrong passwords and denied panel access all produce **These credentials do not match our records.** If the user has a [second factor](mfa.md), login finishes after the challenge.

**Remember me** restores a login after the session ends, even across browser restarts. The cookie lasts 400 days and replaces only the password step. To shorten its lifetime for both the application and panel, call `remember_for` when registering the [session guard](https://laravel.com/rust/docs/0.x/authentication#remembering-users).

**Log out** in the user menu posts to `{panel}/logout`. It ends the session, revokes remembered logins across devices and returns to the login page.

## Limit failed logins

Halogen groups failed attempts by network. It counts each IPv4 address separately and groups IPv6 addresses by `/64`. A single host can use many addresses in that prefix. Switching between them doesn't reset the count. Halogen treats an IPv4-mapped IPv6 address as its IPv4 address.

The network limit defaults to five failures per minute across all logins. To allow ten, import `laravel::rate_limit::Limit` and pass `Limit::per_minute(10)` to `Panel::login_rate_limit`.

::include[../../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/1]{meta='title="src/admin/mod.rs"'}

A second, fixed limit allows five failures per minute for one login on that network. Halogen groups `Ana@example.com`, `ana@example.com` and `ána@example.com` because the database can match them to one account. A [custom authentication check](customize-auth-pages.md#check-the-request-before-credentials) that refuses access counts against both limits. Success clears only the count for that login and network.

At either limit, Halogen skips the password check, dispatches `Lockout` and shows the wait under the login field without clearing the form. Configure trusted proxies so `request.ip()` identifies the client. Otherwise everyone behind the proxy can share a limit.

## Make every attempt take as long

Looking up an unknown account can take less time than checking a password. To reduce what response times reveal, Halogen sets a default timebox of 500 milliseconds for both successful and failed password checks and for [reset link requests](password-reset.md).

Import `laravel::time::ToSpan` and pass an 800 millisecond span to `Panel::timebox` to increase the wait.

::include[../../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/2]{meta='title="src/admin/mod.rs"'}

Measure the slowest password check at your hashing cost, including user queries. Choose a timebox above that duration. If work overruns, the panel responds when it finishes and logs `Panel request overran its timebox` with both times. Attempts that hit a limit return immediately because the limit is independent of account existence.

A nonpositive span or a span containing months or years panics during construction.

## Move the login page

Call `login_route_slug("sign-in")` to serve `{panel}/sign-in`. Choose one segment distinct from every other account page, resource, page and cluster. A slash fails at boot.

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

To change the notice, field order or help while keeping panel authentication, [customize the account forms](customize-auth-pages.md). `without_revealable_passwords()` hides password reveal buttons on all built-in account forms. Resource fields have separate settings.

## Share an application login

Call `without_login()` and handle guests in the application with `#[laravel::auth::page(login)]`. Panel login links point to the panel root, which redirects guests to that handler. After login, redirect to the intended page.

Panel access checks and second factors still apply. Enable [email verification](email-verification.md) separately.

## Observe failures and success

Listen for `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` in `halogen::events`. Events include the panel and IP information and omit passwords. `LoggedIn::remembered` marks a return through the remember cookie before any second factor challenge. If the application restores the user on its own page first, the panel reports no login.

Listen to `laravel::auth::events` to cover both application and panel logins. Each fires once. An attempt emits `AttemptingLogin`, then `LoggedIn` or `LoginFailed`. A throttled attempt emits only `LoginThrottled` on Laravel's side. `LoginFailed::user` identifies a user denied panel access. A wrong password leaves it `None`.

Check [account events](../reference/events.md) and session state in [account tests](../testing/accounts.md) for both a wrong password and denied admission.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Let users reset a password](password-reset.md)
- **How-to** [Configure second factors](mfa.md)
- **Reference** [Account events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
