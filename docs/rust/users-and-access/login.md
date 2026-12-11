---
title: "Configure login"
description: Configure the panel login page, intended redirects, remember-me behavior and failure limits.
type: how-to
related:
  - users-and-access/customize-auth-pages
  - users-and-access/profile
  - users-and-access/mfa
  - concepts/security
  - testing/accounts
prerequisites:
  - users-and-access
filament: login
---

Give staff a password login that returns them to the page they requested. First configure [panel admission](panel-access.md) and the application's session guard.

## Use the built-in login

The panel serves `/admin/login` by default. Protected guest visits redirect there; successful login returns to the intended destination. An authenticated user opening login goes to the panel home.

The form requests the user model's login column, password and **Remember me**. Shop uses email. Text is trimmed; autocomplete identifies the login and current password. Remember-me keeps the login beyond closing the browser. A missing account, incorrect password or denied panel rule shows **These credentials do not match our records.**

The user menu's **Log out** posts to `{panel}/logout`, ends the session and returns to login. With second factors configured, correct credentials begin a challenge rather than completing login.

## Limit failed logins

Override the shared IP budget with `login_rate_limit`:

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

The default permits five failures a minute per IP. A separate, fixed bucket permits five failures a minute for a login-and-IP pair. Refused custom authentication checks count too. Success clears the pair's failures but doesn't clear the shared address budget.

Over either budget, the request is refused before checking the password. The form retains input and reports the wait at the login field. Configure trusted proxies so `request.ip()` identifies the client rather than assigning every visitor the proxy's budget.

## Move the login page

`login_route_slug("sign-in")` serves `{panel}/sign-in`. Account route slugs must be single segments and must not collide with resource, page or cluster destinations. A slash fails boot:

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

`without_revealable_passwords()` hides password reveal controls across the built-in account forms. Resource password fields configure their own reveal behavior.

## Share an application login

`without_login()` redirects protected guests to your application's `#[laravel::auth::page(login)]` handler. Redirect to the intended page after authentication. Panel login links target the panel root, which forwards guests to that handler.

To keep the panel's credential handling while changing fields or request checks, [customize account forms](customize-auth-pages.md). [Password recovery](password-reset.md) and [verified addresses](email-verification.md) are separate opt-in flows.

## Observe failures and success

`LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` describe account events without passwords. Test both credential failure and policy denial with event and session assertions; [account tests](../testing/accounts.md) supplies the helpers.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Configure second factors](mfa.md)
- Reference: [Account events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
