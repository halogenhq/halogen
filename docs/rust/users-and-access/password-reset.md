---
title: "Let users reset a password"
description: Send queued recovery links with one answer and one timing for every request, single-use tokens, expiry and the end of other sessions.
type: how-to
related:
  - users-and-access/login
  - users-and-access/customize-auth-pages
  - deployment/workers
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: passwordReset
---

Let staff recover their password through a link sent by email. Configure the [login](login.md), a queue worker and mail delivery before you turn recovery on.

## Enable the recovery pages

`password_reset()` adds **Forgot password?** to the login page:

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

The user model converts `&User` into a mail `Address`:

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

The framework queues `ResetPasswordEmail` to that address. Keep the account's login field the same throughout: the reset token belongs to its value.

## Follow the reset flow

The request form opens at `{panel}/forgot-password`. It gives the same answer for an unknown user, a user whom the panel refuses, a second request soon after the first and a queue failure: **If an account matches, we've emailed it a link to reset its password.** A queue failure is reported to the application's error reporting, without telling the browser whether the account exists.

The answer takes as long, too. Each request waits until the panel's timebox has passed since it started, 500 ms unless [`timebox`](login.md#make-every-attempt-take-as-long) sets it, so that looking up a known account and queueing its email takes no longer, seen from the browser, than finding none. A request that takes longer than the timebox answers when it is done and logs a warning.

The link opens `{panel}/reset-password/{token}`. It lasts 60 minutes and works once. A token that is invalid or expired shows **This link has expired**, with a way to request another. A successful reset changes the password, ends the user's other sessions and returns the user to the login page.

The request form and the reset form each allow two requests a minute per IP address, and the reset form also two per login. A request over a limit answers at once, keeps the form's input and shows the wait.

## Change the paths or forms

`request_password_reset_route_slug` changes the request form's segment. `reset_password_route_slug` changes the reset form's segment, in the links that the emails carry as well. Keep both distinct from the resources' and pages' slugs.

`password_reset_pages::<Q, R>()` supplies your own `RequestPasswordReset` and `ResetPassword` implementations. Their forms and checks keep the panel's handling of tokens, limits and the timebox. [Customize account forms](customize-auth-pages.md#replace-the-password-reset-pages) describes their typed fields.

## Diagnose delivery failures

Run `cargo run -- queue:work`, or use a synchronous queue in local development. Look for queue errors in the application's error reporting: the browser's answer is the same whether or not the email went out. Check the application's public URL, so that the links reach the panel's host.

Assert `PasswordResetRequested` and `PasswordReset` with event fakes, and follow the emailed link with the account test helpers. Test invalid and used tokens as well as a successful recovery.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Configure login](login.md)
- How-to: [Verify replacement email addresses](email-change.md)
- Testing: [Test account flows](../testing/accounts.md)
