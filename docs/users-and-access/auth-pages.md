---
title: Login, password reset and email verification
description: The panel's login page, its throttles and paths, and the password reset and email verification flows that one builder call each adds.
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

Let the team log in to the panel, reset a forgotten password from the login page, and verify their email address before they use the panel.

![The login page with a Forgot password? link under the password, and the page that asks for a reset link](/previews/users-and-access/auth-pages.png)

Before you start: the panel needs its [access rule](panel-access.md), and the user model the session guard logs in, as [Installation](../getting-started/installation.md) sets them up.

## Log in

Every panel has a login page at `{panel}/login`, `/admin/login` in Shop, with no code of yours. A guest who opens any page of the panel lands there, and returns to the page they asked for once they log in. A user who is logged in and opens the login page goes to the panel's home instead.

The form asks for the model's login field, the email address in Shop, the password, and **Remember me**, which keeps the user logged in after the browser closes:

- The focus starts in the email address. Both inputs carry the `autocomplete` tokens that password managers fill, `username` and `current-password`, and a button beside the password shows what was typed.
- The address is trimmed as any typed text is, so one pasted with a space at either end still logs its user in.
- The form works before the panel's script has loaded: the server draws it as a plain HTML form that posts to the same route, and the panel takes it over once its script runs, so a click or an Enter on a slow connection is never lost.
- A wrong password, an address that no account has, and a user whom the [access rule](panel-access.md) refuses all get the same error under the address, "These credentials do not match our records.", so the page never tells who has an account.

**Log out** in the user menu posts to `{panel}/logout`, which ends the session and returns to the login page.

## Limit failed logins

Every failed attempt counts against two limits, and a success counts against neither:

- one login, tried from one IP address, fails at most 5 times a minute;
- one IP address fails at most 5 times a minute, whatever logins it tries, so it can't spray one password across many accounts.

Past either limit, the panel checks no password, a right one included. The form keeps what the user typed, and the error under the address takes the focus and names the wait: "Too many attempts. Try again in 42 seconds." Set the address's limit with `login_rate_limit`:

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

Colleagues behind one office address share that limit, which is why it counts failures alone. Both limits read `request.ip()`: behind a load balancer, trust it with `middleware.trust_proxies([..])`, or every user shares its address. [Security](../production/security.md) covers proxies.

## Let users reset a forgotten password

`password_reset()` puts a **Forgot password?** link under the login form:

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

The link opens `{panel}/forgot-password`, where the user asks for a link by their email address:

- Every request gets the same answer, "If an account matches, we've emailed it a link to reset its password.", whether the address has an account, belongs to a user whom the access rule refuses, had a link within the last minute, or failed to queue. A failure to queue goes to your error reporting, never to the page.
- The email is Laravel for Rust's `ResetPasswordEmail`, sent through the queue, so a [queue worker](../production/workers.md) must run. Its link opens `{panel}/reset-password/{token}`.
- The link works once, for 60 minutes. An expired link shows **This link has expired** with a button that asks for a new one.
- Setting the password logs the user out of their other sessions and returns them to the login page.

Each of the two pages accepts 2 requests a minute from one IP address, and the page that sets the password also 2 for one login. Past that, it keeps its form and names the wait, as the login does.

The user model converts into a mail `Address`, which the reset needs, and the panel doesn't compile without it:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
# use laravel::auth::{Authenticatable, RememberToken};
# use laravel::hash::PasswordHash;
# use laravel::model::model;
# #[model]
# #[derive(Authenticatable)]
# pub struct User {
#     pub id: i64,
#     pub name: String,
#     pub email: String,
#     #[serde(skip)]
#     pub password: PasswordHash,
#     #[serde(skip)]
#     pub remember_token: Option<RememberToken>,
# }
use laravel::mail::Address;

/// Where password resets, verification links and email codes go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
# fn main() {}
```

## Verify email addresses

`email_verification()` keeps a user whose address isn't verified on `{panel}/verify-email` until they open the link mailed to them. The prompt offers **Resend verification email**, at most twice a minute, and a request that expects JSON gets a `403` instead. The user model derives `MustVerifyEmail`, which reads its `email` and `email_verified_at`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).password_reset().email_verification()
}
# fn main() {}
```

The link is Laravel for Rust's `VerificationEmail`, and it opens a page of your application, marked `#[laravel::auth::page(verify_email)]`, which every user type that derives `MustVerifyEmail` needs. Shop's page verifies the address and sends the user back to the panel page they asked for:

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

`src/app.rs` registers these routes with `routing.web(http::routes)`. Without the marked page, the application fails to boot with Laravel for Rust's message, which names the attribute to add. On the [profile](profile.md), a new address is verified the same way, or through [email change verification](email-change.md).

## Move the pages

Each account page has a path segment of its own, which you can change:

| Method | Page | Default |
|---|---|---|
| `login_route_slug` | The login | `login` |
| `request_password_reset_route_slug` | The page that asks for a reset link | `forgot-password` |
| `reset_password_route_slug` | The page that sets the password, at `{panel}/{slug}/{token}` | `reset-password` |
| `registration_route_slug` | The [sign-up](registration.md) | `register` |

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

A slug is one path segment of letters, digits, `-` and `_`. Any other fails the boot:

```text
the login page's slug `sign/in` isn't one path segment of letters, digits, `-` and `_`
```

So does a resource, page or cluster whose slug is one of these, or one of the panel's own paths, such as `logout`, `verify-email`, `confirm-password` or `multi-factor-authentication`, since the account pages' routes would hide it. [Boot checks and errors](../reference/boot-errors.md) lists them.

## Hide the reveal button

`without_revealable_passwords()` takes the button that shows a typed password off the panel's own password inputs: the login's, the sign-up's, the new password of a reset, the confirm page's and the profile's password change. In your own forms, a [`TextInput`](../forms/text-input.md#revealable) has the button only with `revealable()`.

## Use your application's login page

`without_login()` drops the panel's login page and sends guests to your application's own, the handler marked `#[laravel::auth::page(login)]`, which returns them to the page they asked for once they log in. The panel's own path then stands for its login: a link to it, such as the sign-up's, leads a guest there. To keep the panel's page and change what it shows instead, [write your own login page](custom-login.md).

## What each flow records

Each flow dispatches its security events: `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` at the login, `PasswordResetRequested` and `PasswordReset` for a reset. None carries a password. [Events](../reference/events.md) lists their fields, and the [activity log](../realtime-and-collaboration/activity-log.md) records them beside the writes.

## Troubleshooting

### The reset email never arrives

The email goes through the queue. Run a worker (`cargo run -- queue:work`), or set `QUEUE_CONNECTION=sync` while you develop. The page answers the same whether or not the email was queued, so look in your error reporting for a failure to queue.

### Every user is locked out at once behind a load balancer

The address limit counts by `request.ip()`, which is the load balancer's until the application trusts it. Name the proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`.

## See also

- How-to: [Write your own login page](custom-login.md)
- How-to: [Multi-factor authentication](mfa.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test account flows](../testing/accounts.md)
