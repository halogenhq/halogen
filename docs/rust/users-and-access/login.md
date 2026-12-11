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

Give staff a password login that returns them to the page they asked for. Configure [panel admission](panel-access.md) and the application's session guard first.

## Use the built-in login

The panel serves `/admin/login` by default. A guest who opens a protected page is sent there, and a successful login returns them to that page. A user who is already logged in and opens the login page goes to the panel's home.

The form asks for the user model's login column, the password and **Remember me**. Shop logs in by email. The login is trimmed, and the inputs carry the `username` and `current-password` autocomplete tokens, so password managers fill them. **Remember me** keeps the user logged in after the browser closes. An unknown account, a wrong password and a user whom the panel's rule refuses all see **These credentials do not match our records.**

The page works from its first paint. The server draws the form in the page's HTML, with its CSRF token, and the browser can fill it and submit it as a plain form post before the panel's JavaScript has loaded, or without it. That post goes to the same route: a success redirects to the intended page, and a failure comes back to the login page with its error and the login that was typed, never the password. Once the panel's script runs, it replaces the form with its own and keeps what the user typed and where the focus was.

**Log out** in the user menu posts to `{panel}/logout`, ends the session and returns to the login page. With second factors configured, correct credentials start a challenge instead of completing the login.

## Limit failed logins

Change the shared budget per address with `login_rate_limit`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::rate_limit::Limit;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).login_rate_limit(Limit::per_minute(10))
}
# fn main() {}
```

The default allows five failures a minute per IP address. A second, fixed budget allows five failures a minute for each pair of login and address. A refusal by a custom authentication check counts as a failure. A success clears the pair's failures, but not the address's.

Over either budget, the attempt is refused before the password is checked. The form keeps its input and shows the wait under the login field. Configure trusted proxies, so that `request.ip()` is the client's address rather than the proxy's, which would give every visitor one shared budget.

## Make every attempt take as long

The time a login takes can tell an attacker whether an account exists: an unknown login answers before any password is hashed. The panel holds the password step of every login attempt, and every request for a [reset link](password-reset.md), until its timebox has passed since the request started, whether it found an account, checked a password or failed. The timebox is 500 ms unless `timebox` sets it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::time::ToSpan;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).timebox(800.milliseconds())
}
# fn main() {}
```

Set it above the slowest attempt on your servers: one password check at the application's hashing cost, with the user's queries. An attempt that takes longer answers as soon as it is done and logs the warning `Panel request overran its timebox`, with the budget and the time it took, so raise the timebox when you see it. Nothing answers early: a success waits as a failure does. An attempt over a rate limit answers at once, since the limits count by address and login whether or not the account exists.

A timebox that isn't positive, or that counts months or years, whose length varies, fails the panel's build.

## Move the login page

`login_route_slug("sign-in")` serves the page at `{panel}/sign-in`. Each account page's slug is one path segment, distinct from the panel's resources, pages and clusters. A slash fails the boot:

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

`without_revealable_passwords()` hides the button that reveals a password on every built-in account form. A resource's password fields set their own.

## Share an application login

`without_login()` sends guests of protected pages to the application's `#[laravel::auth::page(login)]` handler. Redirect to the intended page after it authenticates them. The panel's own links to its login go to the panel's root, which sends guests on to that handler.

To keep the panel's handling of credentials while changing the fields or the checks, [customize the account forms](customize-auth-pages.md). [Password recovery](password-reset.md) and [verified addresses](email-verification.md) are separate flows that a panel turns on.

## Observe failures and success

`LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` describe the account's events, without passwords. Test a wrong password and a user whom the panel refuses with event and session assertions; [account tests](../testing/accounts.md) has the helpers.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Let users reset a password](password-reset.md)
- How-to: [Configure second factors](mfa.md)
- Reference: [Account events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
