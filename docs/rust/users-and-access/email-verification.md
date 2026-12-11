---
title: "Require verified email addresses"
description: Keep unverified users at an email prompt until the application verifies their address through a signed link.
type: how-to
related:
  - users-and-access/login
  - users-and-access/registration
  - users-and-access/email-change
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: emailVerification
---

Require proof of email ownership before opening protected panel pages. Configure [login](login.md), mail delivery and a user model that implements the verification contract.

## Enable the verified-address gate

Call `email_verification()` on the panel:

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

The user derives `MustVerifyEmail` and converts to a mail `Address`. The usual model shape is:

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

Keep the panel admission rule open to unverified team accounts. Admission runs before the verification gate; denying them there prevents them reaching its prompt.

## Register the application’s verification handler

The mailed `VerificationEmail` links to an application handler marked for this user type:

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

Register those application routes through the application's web routing in `src/app.rs`. These are application verification routes, separate from the panel's own stack. Every verifying user type needs its marked handler; the framework refuses boot when the required handler is absent.

## Handle the prompt and resend

Unverified panel visits go to `{panel}/verify-email`. Requests expecting JSON receive `403`. Verified users return to their intended page. **Resend verification email** permits two requests a minute per user and sends another verification message.

With registration, creating an account logs the user in and leads to the prompt. Opening it sends the first link. Profile updates that directly change an address should clear `email_verified_at`; the gate then requires verification again.

## Distinguish address replacement

This gate checks the stored address. [Email change verification](email-change.md) instead retains the original address until a replacement is verified and gives the original address a reversal link. Choose that workflow when losing the stored address would compromise account recovery.

Test an unverified direct request, a resend and the signed callback. Follow the intended redirect after verification and verify JSON callers receive a status rather than a prompt page.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Let users sign up](registration.md)
- Testing: [Test account flows](../testing/accounts.md)
