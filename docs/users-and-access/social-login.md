---
title: Social login
description: Offer OAuth login buttons and link verified provider profiles to your application’s users.
type: how-to
related:
  - users-and-access/auth-pages
  - users-and-access/mfa
  - users-and-access/panel-access
  - testing/accounts
prerequisites:
  - users-and-access/auth-pages
filament: Social login plugin
---

Offer provider login buttons that authenticate existing users through OAuth.

Before you start: configure the provider applications using [Laravel for Rust's social login guide](https://laravel.com/rust/docs/0.x/social-login.md).

## Offer providers on the login page

Pass the offered providers to `Panel::social_login`:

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

`Provider::github()`, `Provider::google()` and `Provider::microsoft()` supply provider names and button labels. The login page shows **Continue with** buttons for providers whose client ID and secret are configured. Your user model implements `HasSocialLogin` to resolve each returned profile.

## Configure the callback

Set each provider application's callback to `{panel}/auth/{provider}/callback`, then configure its credentials and redirect URI:

```ini {title=".env"}
GITHUB_CLIENT_ID=Ov23li...
GITHUB_CLIENT_SECRET=4f1c...
GITHUB_REDIRECT_URI=/admin/auth/github/callback
```

A relative redirect URI uses the URL generator's origin: the request scheme and host during login, or `APP_URL` outside a request. Without `GITHUB_REDIRECT_URI`, the framework uses `/auth/github/callback`, outside the panel.

The button opens `{panel}/auth/{provider}/redirect`. Laravel for Rust redirects to the provider and checks OAuth state on the callback.

## Match a verified profile to an account

Implement `HasSocialLogin::find_for_social_login` to return an application user or `None` to refuse login. Shop matches the verified provider email to an existing team account:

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

This implementation creates no accounts. Use `verified_email()` for an email match: an unverified profile address is user-supplied and could name someone else's account.

## Store a link by provider account ID

For a persistent provider link, store `profile.provider` and `profile.id` together. Matching that pair survives a provider email change. [Preparing your users table](https://laravel.com/rust/docs/0.x/social-login.md#preparing-your-users-table) describes the columns and queries. Shop's implementation uses verified email and stores no such links.

## Handle admission and challenges

After the account match, the [panel access rule](panel-access.md) checks the user. An enabled [second factor](mfa.md) requires a challenge before login completes. Successful login dispatches `LoggedIn` and returns to the intended page.

Cancelling at the provider returns to panel login with "The login was cancelled." It neither counts as an account-match failure nor dispatches `LoginFailed`.

An unmatched profile or denied account returns with "No account matches this login." Each refusal dispatches `LoginFailed` and counts toward both the provider-account-and-IP limit of 5 failures a minute and the shared IP [login limit](auth-pages.md#limit-failed-logins). Exceeding either dispatches `Lockout` and displays "Too many attempts. Try again later."

## Customize buttons and provider scopes

Set `label`, `icon` and `scopes` on a provider:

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

Use `Provider::new` for a provider registered through `app.social().extend(..)`. [Adding providers](https://laravel.com/rust/docs/0.x/social-login.md#adding-providers) explains the framework integration.

The panel's boot checks require at least one provider, distinct provider names and an enabled panel login page:

```text
its social login has no providers: pass at least one, such as `Provider::github()`
its social login offers the provider `github` twice: list each provider once
it has a social login and no login page, where its buttons show: drop `without_login()`
```

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
