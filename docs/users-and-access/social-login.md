---
title: Social login
description: Let users log in to the panel with GitHub, Google, Microsoft or another OAuth provider, linked to their account by code of yours.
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

Put a **Continue with GitHub** button, or one per provider you offer, on the panel's login page.

![The login page with Continue with GitHub and Continue with Google above the email address](/previews/users-and-access/social-login.png)

Before you start: social login runs on Laravel for Rust's `laravel::auth::social`, whose [social login guide](https://laravel.com/rust/docs/0.x/social-login.md) covers creating each provider's OAuth application.

## Offer the providers

`social_login` takes the providers whose buttons the login page shows. The user model implements `HasSocialLogin`, which you'll write next:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::auth::social::Provider;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).social_login([Provider::github(), Provider::google()])
}
# fn main() {}
```

`Provider::github()`, `Provider::google()` and `Provider::microsoft()` name the providers that Laravel for Rust knows, with their names on the buttons. A button shows once its provider's client ID and secret are set, so a deployment without an OAuth application shows none.

## Configure each provider

Create an OAuth application in each provider's console, and give it the panel's callback, `{panel}/auth/{provider}/callback`. Set its keys in `.env`, with the redirect URI that names the panel's callback:

```ini {title=".env"}
GITHUB_CLIENT_ID=Ov23li...
GITHUB_CLIENT_SECRET=4f1c...
GITHUB_REDIRECT_URI=/admin/auth/github/callback
```

A path alone is relative to `APP_URL`. Without the `*_REDIRECT_URI`, the provider would send the user to `/auth/github/callback`, which isn't the panel's.

The button leads to `{panel}/auth/{provider}/redirect`, which sends the user to the provider with the state that Laravel for Rust checks on their return.

## Link the profile to a user

`HasSocialLogin::find_for_social_login` receives the profile the provider sent back and returns the user it logs in, or `None` to refuse. Shop never creates an account from a provider: it logs in the member of the team whose address the provider verified.

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
# use laravel::auth::{Authenticatable, RememberToken};
# use laravel::hash::PasswordHash;
# use laravel::model::model;
# #[model]
# #[derive(Authenticatable)]
# pub struct User {
#     pub id: i64,
#     pub email: String,
#     #[serde(skip)]
#     pub password: PasswordHash,
#     #[serde(skip)]
#     pub remember_token: Option<RememberToken>,
# }
use halogen::auth::HasSocialLogin;
use laravel::auth::social;

/// A provider logs in the member of the team whose address it verified, and never creates an account.
impl HasSocialLogin for User {
    async fn find_for_social_login(profile: &social::User) -> laravel::Result<Option<Self>> {
        match profile.verified_email() {
            Some(email) => User::query().filter(User::email.eq(email)).first().await,
            None => Ok(None),
        }
    }
}
# fn main() {}
```

Match by address only through `verified_email()`, which is `None` when the provider hasn't verified it. An unverified address in a provider's profile is whatever its owner typed, and matching it would hand them the account that has it.

## Remember the provider's account

A user whose address at the provider differs from the one in your application logs in once you store the provider's ID for them. Add nullable `provider` and `provider_id` columns, as [Laravel for Rust's guide](https://laravel.com/rust/docs/0.x/social-login.md#preparing-your-users-table) prepares them, with the provider as a `social::Provider` in the model, and look them up first:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
# use laravel::auth::{Authenticatable, RememberToken};
# use laravel::hash::PasswordHash;
# use laravel::model::model;
# #[model]
# #[derive(Authenticatable)]
# pub struct User {
#     pub id: i64,
#     pub email: String,
#     #[serde(skip)]
#     pub password: PasswordHash,
#     #[serde(skip)]
#     pub remember_token: Option<RememberToken>,
#     pub provider: Option<laravel::auth::social::Provider>,
#     pub provider_id: Option<String>,
# }
use halogen::auth::HasSocialLogin;
use laravel::auth::social;

impl HasSocialLogin for User {
    async fn find_for_social_login(profile: &social::User) -> laravel::Result<Option<Self>> {
        let linked = User::query()
            .filter(User::provider.eq(&profile.provider))
            .filter(User::provider_id.eq(&profile.id))
            .first()
            .await?;
        if linked.is_some() {
            return Ok(linked);
        }
        let Some(email) = profile.verified_email() else {
            return Ok(None);
        };
        let Some(mut user) = User::query().filter(User::email.eq(email)).first().await? else {
            return Ok(None);
        };
        user.update()
            .provider(Some(profile.provider.clone()))
            .provider_id(Some(profile.id.clone()))
            .await?;
        Ok(Some(user))
    }
}
# fn main() {}
```

A method that creates the user instead, for a panel open to anyone with an account at the provider, works the same way: `create!` the user and return it.

## What happens after the provider

Once `find_for_social_login` returns a user, the panel treats them as after a password:

- the [access rule](panel-access.md) checks them;
- a user with a [second factor](mfa.md) on meets the challenge before they're in;
- the panel dispatches `LoggedIn`, and the user lands on the page they asked for.

A cancelled login, a profile that links to no user, and a user whom the access rule refuses go back to the login page with a toast: "The login was cancelled." for the first, "No account matches this login." for the others. Each refusal counts against the provider's account from that IP address, 5 a minute, and against the address's own [login limit](auth-pages.md#limit-failed-logins), as a failed password does, and dispatches `LoginFailed`. Past either limit, the toast reads "Too many attempts. Try again later."

## Word the buttons and add providers

Each button reads **Continue with** and the provider's label. `label` and `icon` change them, and `scopes` asks the provider for more than the profile and the email address:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::auth::social::Provider;
use halogen::{Icon, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).social_login([
        Provider::microsoft().label("Shop account").icon(Icon::KeyRound),
        Provider::new("gitlab").label("GitLab").scopes(["read_user"]),
    ])
}
# fn main() {}
```

`Provider::new` names any provider that your application adds to `laravel::auth::social` with `app.social().extend(..)`, as [Laravel for Rust's guide](https://laravel.com/rust/docs/0.x/social-login.md#adding-providers) shows.

The panel fails to boot without providers, with one provider listed twice, and without its own login page, where the buttons show:

```text
its social login has no providers: pass at least one, such as `Provider::github()`
its social login offers the provider `github` twice: list each provider once
it has a social login and no login page, where its buttons show: drop `without_login()`
```

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- How-to: [Multi-factor authentication](mfa.md)
- Reference: [Events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
