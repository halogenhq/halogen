---
title: Login, password reset and email verification
description: Configure login, password reset and email verification, including their routes, throttles and user-model requirements.
type: how-to
related:
  - users-and-access/custom-login
  - users-and-access/profile
  - users-and-access/mfa
  - production/security
  - testing/accounts
prerequisites:
  - users-and-access/index
filament: login
---

Give panel users a login page, password reset links and an email verification prompt.

Before you start: configure [panel access](panel-access.md) and the session guard's user model as described in [Installation](../getting-started/installation.md).

## Log in

The panel provides `{panel}/login` by default: `/admin/login` in Shop. Guests visiting protected pages are sent there and return to their requested page after login. Authenticated users opening login go to the panel home.

The form asks for the model's login field, a password and **Remember me**. Shop's login field is email. It starts focused, trims surrounding whitespace, and uses `username` autocomplete; the password uses `current-password`. **Remember me** keeps the session after the browser closes. A reveal button lets the user check the password they typed.

The renderer draws the form after its script loads. Failed submissions return to the form with validation errors and retained input. A missing account, a wrong password and denied panel admission all produce "These credentials do not match our records." under the login field.

**Log out** in the user menu posts to `{panel}/logout`, ends the session and returns to login.

## Limit failed logins

Set `Panel::login_rate_limit` to control the failure limit shared by attempts from one IP address:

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

The default is 5 failures a minute per IP. A separate limit permits 5 failures a minute for one login from one IP and cannot be changed through this option. Failed credentials and refused custom authentication checks count toward both. Success clears the login-and-IP count and leaves the IP count intact.

Once either limit is reached, attempts are refused before the password is checked. The form stays on screen, focuses the login error and states the wait: "Too many attempts. Try again in 42 seconds."

Colleagues on one office network share the IP budget. The limits use `request.ip()`. Behind a load balancer, set `middleware.trust_proxies([..])` so they count client addresses; [Security](../production/security.md) covers proxy configuration.

## Let users reset a forgotten password

Enable `password_reset()` to add **Forgot password?** below login:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).password_reset()
}
# fn main() {}
```

The link opens `{panel}/forgot-password`. A submitted address receives the same response whether an account exists, panel admission is denied, a link was requested within the last minute, or the email could not be queued: "If an account matches, we've emailed it a link to reset its password." Queue failures go to error reporting.

Laravel for Rust queues `ResetPasswordEmail` with a link to `{panel}/reset-password/{token}`. The link lasts 60 minutes and works once. An invalid or expired link shows **This link has expired** and a button to request another. Resetting the password invalidates the user's other sessions and returns them to login.

Reset-link requests and password submissions each allow 2 requests a minute per IP. Password submissions also allow 2 a minute per login. Exceeding a limit leaves the form visible with the wait under the login field.

The user model must convert into a mail `Address`. This model also derives `MustVerifyEmail` for email verification:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use laravel::mail::Address;
use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}

/// Where password resets, verification links and email codes go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
# fn main() {}
```

## Verify email addresses

Enable `email_verification()` on a model deriving `MustVerifyEmail`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .password_reset()
        .email_verification()
}
# fn main() {}
```

Unverified users are held at `{panel}/verify-email`. **Resend verification email** allows 2 requests a minute per user. Protected requests expecting JSON receive `403` rather than a redirect to the prompt.

Laravel for Rust's `VerificationEmail` links to an application handler marked `#[laravel::auth::page(verify_email)]`. Every user type deriving `MustVerifyEmail` needs a marked handler. Shop verifies the address and returns to the intended panel page:

```rust,standalone_crate {title="src/http.rs"}
# use app::*;
use laravel::auth::EmailVerification;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", home);
    route
        .get("/verify-email/{id}/{hash}", verify)
        .middleware(Throttle::per_minute(6));
}

/// The shop's address leads to the panel.
pub async fn home() -> Redirect {
    Redirect::to("/admin")
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(home, ()))
}
# fn main() {}
```

Register these application routes with `routing.web(http::routes)` in `src/app.rs`. Without the marked handler, Laravel for Rust rejects application boot with a message naming the required attribute. Address edits on the [profile](profile.md) can use this verification gate or [email change verification](email-change.md).

## Move the pages

Configure account path segments on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .login_route_slug("sign-in")
        .password_reset()
        .request_password_reset_route_slug("lost-password")
}
# fn main() {}
```

| Method | Default segment | Page |
|---|---|---|
| `login_route_slug` | `login` | Login |
| `request_password_reset_route_slug` | `forgot-password` | Request a reset link |
| `reset_password_route_slug` | `reset-password` | Set a password; links append `/{token}` |
| `registration_route_slug` | `register` | [Sign up](registration.md) |

Slugs contain one segment of letters, digits, `-` and `_`. An invalid login slug fails the boot check:

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

Resources, pages and clusters cannot use account slugs or reserved panel paths such as `logout`, `verify-email`, `confirm-password` and `multi-factor-authentication`. [Boot checks and errors](../reference/boot-errors.md) lists route conflicts.

## Hide the reveal button

Call `without_revealable_passwords()` to hide reveal buttons on the panel's login, registration, reset, confirmation and profile password inputs. In resource forms, [`TextInput::revealable`](../forms/text-input.md#revealable) enables that button explicitly.

## Use your application's login page

Call `without_login()` to send guests to the application's `#[laravel::auth::page(login)]` handler. After authentication, redirect to the intended page. Panel links to login then point to the panel base path, which redirects guests to that handler.

To change the panel form itself, [write your own login page](custom-login.md).

## Observe account events

Login dispatches `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut`. Password reset dispatches `PasswordResetRequested` and `PasswordReset`. These events contain no passwords. [Events](../reference/events.md) lists their payloads; the [activity log](../realtime-and-collaboration/activity-log.md) records them alongside writes.

## Troubleshooting

### The reset email never arrives

Run a [queue worker](../production/workers.md) with `cargo run -- queue:work`, or use `QUEUE_CONNECTION=sync` during development. Check error reporting for queue failures: the page deliberately gives the same response when delivery cannot be queued.

### Every user is locked out at once behind a load balancer

Configure `middleware.trust_proxies([..])` in `src/app.rs`. Without trusted proxies, `request.ip()` identifies the load balancer and all clients share its failure budget.

## See also

- How-to: [Multi-factor authentication](mfa.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test account flows](../testing/accounts.md)
