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

Shop uses the default login column, `email`. Set `LoginField` to use another column. The form also asks for a password and offers **Remember me**. The `username` and `current-password` autocomplete hints identify the inputs to password managers.

The initial HTML includes the form and CSRF token. A plain form post works before JavaScript loads or with scripts disabled. On failure, the form shows the error and keeps the login, discarding the password. The renderer preserves input and focus when it takes over.

Unknown accounts, wrong passwords and denied panel access all produce **These credentials do not match our records.** If the user has a [second factor](mfa.md), login finishes after the challenge.

**Remember me** restores a login after the session ends, even across browser restarts. The cookie lasts 400 days and replaces only the password step. To shorten its lifetime for both the application and panel, set `RememberFor` on the web group's [`auth.Session`](https://laravel.com/go/docs/0.x/authentication#remembering-users).

**Log out** in the user menu posts to `{panel}/logout`. It ends the session, revokes remembered logins across devices and returns to the login page.

## Limit failed logins

Halogen groups failed attempts by network. It counts each IPv4 address separately and groups IPv6 addresses by `/64`. A single host can use many addresses in that prefix. Switching between them doesn't reset the count. If `r.IP()` returns a value that can't be parsed as an address, Halogen counts that value separately.

The network limit defaults to five failures per minute across all logins. Pass a Laravel for Go `rate.Limit` to `LoginRateLimit` to change it.

::include[../../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

A second, fixed limit allows five failures per minute for one login on that network. Halogen groups `Ana@example.com`, `ana@example.com` and `ána@example.com` because the database can match them to one account. A [custom authentication check](customize-auth-pages.md#check-the-request-before-credentials) that refuses access counts against both limits. Success clears only the count for that login and network.

At either limit, Halogen skips the password check, dispatches `Lockout` and shows the wait under the login field without clearing the form. [Configure trusted proxies](https://laravel.com/go/docs/0.x/middleware#trusting-proxies) so `r.IP()` identifies the client. Otherwise everyone behind the proxy can share a limit.

## Make every attempt take as long

Looking up an unknown account can take less time than checking a password. To reduce what response times reveal, Halogen sets a default timebox of 500 milliseconds for both successful and failed password checks and for [reset link requests](password-reset.md).

Use `Timebox` to set the duration.

::include[../../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}

Measure the slowest password check at your hashing cost, including user queries. Choose a timebox above that duration. If work overruns, the panel responds when it finishes and logs `Panel request overran its timebox` with both times. Attempts that hit a limit return immediately because the limit is independent of account existence.

A zero or negative timebox fails at boot.

```text
halogen: the admin panel: the timebox 0s isn't positive: give Timebox a millisecond or more
```

## Move the login page

Call `LoginRouteSlug("sign-in")` to serve `{panel}/sign-in`. Choose one segment distinct from every other account page, resource, page and cluster. A slash fails at boot.

```text
halogen: the admin panel: the login page's slug "sign/in" isn't one path segment of letters, digits, - and _
```

To change the notice, field order or help while keeping panel authentication, [customize the account forms](customize-auth-pages.md). `WithoutRevealablePasswords` hides password reveal buttons on all built-in account forms. Resource fields have separate settings.

## Share an application login

Call `WithoutLogin` to send guests to your application's route named `login`. Use `auth.RedirectIntended` to return them to their destination. An Inertia visit loads the destination in full, so the application can serve any login page.

Panel access checks and second factors still apply. The panel also enforces its email verification rule.

## Observe failures and success

Listen for `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` in `halogen`. The panel logs each event. Events include the panel and IP information and omit passwords. `LoggedIn.Remembered` marks a return through the remember cookie before any second factor challenge. If the application restores the user on its own page first, the panel reports no login.

Laravel's `auth` events let a single listener cover application and panel logins. Each fires once. An attempt emits `AttemptingLogin`, then `LoggedIn` or `LoginFailed`. A throttled attempt emits only `LoginThrottled` on Laravel's side. `auth.LoginFailed.User` identifies a user denied panel access. A wrong password leaves it `nil`.

Check [account events](../reference/events.md) and session state in [account tests](../testing/accounts.md) for both a wrong password and denied admission. Use Laravel for Go's event fake.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Customize account forms](customize-auth-pages.md)
- How-to: [Let users reset a password](password-reset.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Reference: [Server events](../reference/events.md)
