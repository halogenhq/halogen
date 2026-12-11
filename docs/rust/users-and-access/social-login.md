---
title: "Connect social login"
description: Offer configured OAuth providers and resolve their verified profiles to application accounts under panel admission.
type: how-to
related:
  - users-and-access/login
  - users-and-access/mfa
  - users-and-access/panel-access
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: Social login plugin
---

Let staff sign in through a configured provider while retaining panel admission and second-factor requirements. Configure provider credentials in the application before offering its button.

## Offer providers

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::auth::social::Provider;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .social_login([Provider::github(), Provider::google()])
}
# fn main() {}
```

GitHub, Google and Microsoft constructors supply provider names and translated labels. Buttons appear only when their client ID and secret are configured. `Provider::new` names another provider registered through the application's social driver.

## Configure the callback

```ini {title=".env"}
GITHUB_CLIENT_ID=Ov23li...
GITHUB_CLIENT_SECRET=4f1c...
GITHUB_REDIRECT_URI=/admin/auth/github/callback
```

Set the provider application's callback to `{panel}/auth/{provider}/callback`. The button starts at `{panel}/auth/{provider}/redirect`; the framework checks OAuth state on return. A relative redirect URI uses the request origin, or `APP_URL` outside a request. The framework's default callback without a panel-specific setting is outside the panel.

## Match the returned profile

Implement the user contract to return an account or refuse it:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use halogen::auth::HasSocialLogin;
use laravel::auth::social;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}

impl HasSocialLogin for User {
    async fn find_for_social_login(
        profile: &social::User,
    ) -> laravel::Result<Option<Self>> {
        match profile.verified_email() {
            Some(email) => User::query().filter(User::email.eq(email)).first().await,
            None => Ok(None),
        }
    }
}
# fn main() {}
```

This example matches a verified email to an existing account and creates none. Use `verified_email()` when matching by address. An unverified provider address isn't proof of ownership.

A persistent account link stores provider name and provider account ID together; that pair survives email changes. If you permit account creation from a provider profile, enforce your sign-up requirements before returning the created user. Panel admission alone isn't an invitation rule.

## Apply admission and challenges

A matched user still passes the panel access rule. Enabled second factors then require a challenge. Successful login dispatches `LoggedIn` and follows the intended destination.

Cancellation returns to login with cancellation feedback without counting as an account-match failure. An unmatched profile or denied account dispatches `LoginFailed` and counts toward the provider-account/IP and shared IP budgets. Lockout refuses later attempts until the window permits one.

## Customize the offered button

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::auth::social::Provider;
use halogen::{Icon, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).social_login([
        Provider::microsoft()
            .label("Shop account")
            .icon(Icon::KeyRound),
        Provider::new("gitlab")
            .label("GitLab")
            .scopes(["read_user"]),
    ])
}
# fn main() {}
```

`label`, `icon` and `scopes` configure presentation and requested scopes. Ask only for scopes required to resolve the account. Boot rejects an empty provider list, duplicate provider names and social login without the panel login page:

```text
its social login has no providers: pass at least one, such as `Provider::github()`
its social login offers the provider `github` twice: list each provider once
it has a social login and no login page, where its buttons show: drop `without_login()`
```


## See also

- Explanation: [Users and access](index.md)
- How-to: [Configure second factors](mfa.md)
- Reference: [Security events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
