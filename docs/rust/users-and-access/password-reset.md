---
title: "Let users reset a password"
description: Provide queued recovery links with uniform responses, single-use tokens, expiration and session invalidation.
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

Let staff recover their password through an emailed link. Configure [login](login.md), a queue worker and mail delivery before enabling recovery.

## Enable the recovery pages

`password_reset()` adds **Forgot password?** to login:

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

The user model must convert `&User` into a mail `Address`:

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

The address is where the framework queues `ResetPasswordEmail`. Use the account's login field consistently; the reset token belongs to that value.

## Follow the reset flow

The request form opens at `{panel}/forgot-password`. Its response is the same for unknown users, panel-denied users, a recent duplicate request and a queue failure: **If an account matches, we've emailed it a link to reset its password.** Queue failures are reported without exposing whether the account exists.

The link opens `{panel}/reset-password/{token}`. It lasts 60 minutes and works once. An invalid or expired token shows **This link has expired** with a route to request another. A successful reset changes the password, invalidates other sessions and returns the user to login.

Reset requests and password submissions each allow two requests a minute per IP. Submissions also allow two per login. Excess requests retain the form and identify the wait.

## Change the paths or forms

`request_password_reset_route_slug` changes the request segment. `reset_password_route_slug` changes the reset segment, including the path generated in mailed links. Keep them distinct from resource and page slugs.

Use `password_reset_pages::<Q, R>()` to supply `RequestPasswordReset` and `ResetPassword` implementations. Their forms and pre-check hooks retain the panel's token and throttle handling. [Customize account forms](customize-auth-pages.md#replace-the-password-reset-pages) describes the typed fields.

## Diagnose delivery failures

Run `cargo run -- queue:work` or use a synchronous queue during local development. Check reporting for queue errors; the uniform browser response doesn't indicate successful delivery. Verify the application's public URL so links reach the intended panel host.

Assert `PasswordResetRequested` and `PasswordReset` through event fakes and follow the mailed link through the account test helpers. Test invalid and reused tokens as well as successful recovery.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Verify replacement email addresses](email-change.md)
- Testing: [Test account flows](../testing/accounts.md)
