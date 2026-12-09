---
title: Multi-factor authentication
description: Offer authenticator codes, emailed codes and passkeys, and require a second factor for selected users.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/password-confirmation
  - forms/one-time-code-input
  - testing/accounts
  - reference/cargo-features
prerequisites:
  - users-and-access/auth-pages
filament: multiFactorAuthentication
---

Ask every user who turned a second factor on for a code or a passkey after their password, and make the admins turn one on.

Before you start: users turn their factors on from their [profile](profile.md), which the panel needs.

## Turn it on

`multi_factor_authentication` takes the providers the panel offers. Shop offers all three, and requires a second factor of its admins:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::auth::{
    AppAuthentication, EmailAuthentication, MultiFactorAuthentication,
    PasskeyAuthentication,
};
use laravel::auth::policy;

use crate::admin::pages::ProfilePage;
use crate::models::User;
use crate::policies::AdminPolicy;

pub struct SecurityPolicy;

#[policy]
impl SecurityPolicy {
    pub fn requires_multi_factor_authentication(user: &User) -> bool {
        user.is_admin()
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .profile::<ProfilePage>()
        .multi_factor_authentication(
            MultiFactorAuthentication::new()
                .app(AppAuthentication::new().recoverable())
                .email(EmailAuthentication::new())
                .passkeys(PasskeyAuthentication::new())
                .required_for(SecurityPolicy::requires_multi_factor_authentication),
        )
}
# fn main() {}
```

The panel fails to boot without a profile, where users turn their factors on and off. `required()` requires a second factor of everyone, and without either, each user decides.

## Give the user model its columns

Each provider uses columns on the user model. Derives implement the traits that read and write those columns. Missing traits or incorrectly typed columns fail compilation:

| Provider | Derive | Columns |
|---|---|---|
| `AppAuthentication` | `HasAppAuthentication` | `app_authentication_secret: Option<Encrypted<String>>`, `app_authentication_last_step: Option<i64>` |
| `.recoverable()` | `HasAppAuthenticationRecovery` | `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>` |
| `EmailAuthentication` | `HasEmailAuthentication` | `has_email_authentication: bool` |
| `PasskeyAuthentication` | `HasPasskeys` | `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>` |

The secrets, the recovery codes and the passkeys are `#[serde(skip)]`, so no page ever sends them. The app and passkey derives also read `email` to name the account. Shop’s user has these columns:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use halogen::auth::{
    HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication,
    HasPasskeys, Passkey,
};
use laravel::auth::{Authenticatable, RememberToken};
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::Role;

#[model]
#[derive(
    Authenticatable,
    laravel::auth::MustVerifyEmail,
    HasAppAuthentication,
    HasAppAuthenticationRecovery,
    HasEmailAuthentication,
    HasPasskeys,
)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub role: Role,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub app_authentication_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub app_authentication_last_step: Option<i64>,
    #[serde(skip)]
    pub app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
    #[default]
    pub has_email_authentication: bool,
    #[serde(skip)]
    pub passkeys: Option<Json<Vec<Passkey>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
# fn main() {}
```

And the migration that adds the columns:

```rust,standalone_crate {title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"}
# use app::*;
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("app_authentication_secret").nullable();
            table.big_integer("app_authentication_last_step").nullable();
            table.text("app_authentication_recovery_codes").nullable();
            table.boolean("has_email_authentication").default(false);
            table.json("passkeys").nullable();
        })
        .await
}
# fn main() {}
```

## Pass the challenge

A user with a factor on isn't logged in by their password. The login leads them to `{panel}/multi-factor-authentication/challenge`, which logs them in once a provider accepts their answer:

- The challenge lasts 10 minutes. It allows 5 attempts a minute per user, counted before each answer is checked, whatever the provider. Past that, it answers `429` with a toast.
- A code is typed in a [`OneTimeCodeInput`](../forms/one-time-code-input.md), one box per digit, which a pasted or autofilled code fills at once.
- A user with more than one factor on picks one under **Other ways to confirm**. One with recovery codes has **Use a recovery code**.
- A challenge that expired, or whose user changed their password or turned every factor off meanwhile, returns to the login page with "Your login has expired. Log in again."

Every logged-in route asks for the challenge too, of a session that logged in anywhere else in your application, such as through a login page of your own. [Social login](social-login.md) leads to the challenge as the password does. A request that expects JSON gets a `403` instead.

A user whom `required_for` covers and who has no factor on sees `{panel}/multi-factor-authentication/set-up` on every page until they turn one on there. The challenge, the set-up and the logout are exempt, so a user is never sent in a loop.

## Offer codes from an authenticator app

`AppAuthentication` gives codes that any authenticator app reads from a QR code: six digits, SHA-1, a new code every 30 seconds, accepted one period before or after the current time. A code passes once: the step that passed goes into the user's row through a conditional update, so the same code fails afterwards, on any server. The secret is encrypted with `APP_KEY`.

| Option | Does |
|---|---|
| `recoverable()` | Gives the user recovery codes as they set the app up, shown once. Each passes the challenge once in place of a code. Needs `HasAppAuthenticationRecovery`. |
| `recovery_code_count(n)` | Gives `n` recovery codes rather than 8. |
| `without_recovery_code_regeneration()` | Keeps users from replacing their recovery codes with new ones. |
| `brand_name(..)` | Names the account's issuer in the app, rather than the panel's brand. |

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::auth::AppAuthentication;

use crate::models::User;

pub fn app_codes() -> AppAuthentication<User> {
    AppAuthentication::new()
        .recoverable()
        .recovery_code_count(10)
        .brand_name("Shop admin")
}
# fn main() {}
```

## Offer codes by email

`EmailAuthentication` mails a six-digit code when the challenge opens. It lasts 4 minutes unless `code_expiry_minutes(n)` sets another duration. The cache stores its hash for that browser's session, so another browser cannot use it.

**Send a new code** replaces the last code, at most twice a minute per user. A code passes once.

The email is `halogen::mail::EmailAuthenticationCode`, sent through the queue, so a [worker](../production/workers.md) must run, to the address the user model converts into.

## Offer passkeys

`PasskeyAuthentication` lets users confirm it's them with a fingerprint, their face, a PIN or a security key, on WebAuthn. Users add, name and remove passkeys on their profile, and the challenge offers **Use passkey**.

- Halogen derives the relying-party ID from the URL generator’s host and checks the ceremony against its origin. During a request, these come from the request’s scheme and host; outside one, they come from `APP_URL`. Use the same origin for registration and login, over HTTPS or on `localhost`. A passkey made on `staging.example.com` does not open `example.com`.
- An assertion must match one of the user's registered passkeys. WebAuthn checks its signature and counter. Authenticators that report zero counters are accepted; a counter is not proof that a passkey has never been copied.
- Each ceremony is kept for 5 minutes, for the browser that started it, and passes once.

Passkeys come with the `passkeys` [Cargo feature](../reference/cargo-features.md), on by default.

## Add a provider of your own

`provider(..)` adds a second factor of yours, such as codes by text message, which the challenge offers beside the built-in ones. It implements `MultiFactorAuthenticationProvider`:

| Method | Does |
|---|---|
| `id` | The provider's name among the panel's, as `sms` |
| `label` | What the choice between factors calls it |
| `is_enabled(user)` | Whether the user turned it on |
| `input` | `ChallengeInput::Code { length }` or `ChallengeInput::Passkey` |
| `find_user(id)` | The user, read again from the database |
| `prepare(challenge)` | Gets the challenge ready, such as sending a code, and returns `Prepared` |
| `verify(challenge, answer)` | Whether the answer passes, which spends it |
| `disable(user)` | Turns the factor off with everything it stored |

The `Challenge` it receives holds the user, the panel's path and the session's ID, so that what a provider keeps is scoped to one user in one browser. `halogen::auth::attempt_challenge` counts an attempt against the same 5 a minute. The user turns your provider on wherever you let them, such as a section of the profile.

## Reset a colleague's factors

A user who lost their phone and their recovery codes can't pass the challenge. The derives' methods turn each factor off, which an admin's action on a team resource can call:

```rust,standalone_crate {title="src/admin/actions/reset_second_factors.rs"}
# use app::*;
use halogen::auth::{
    HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication,
    HasPasskeys,
};

use crate::models::User;

pub async fn reset_second_factors(member: &mut User) -> laravel::Result<()> {
    member.save_app_authentication_secret(None).await?;
    member.save_app_authentication_recovery_codes(None).await?;
    member.save_email_authentication(false).await?;
    member
        .change_passkeys(|passkeys| {
            let had = !passkeys.is_empty();
            passkeys.clear();
            had
        })
        .await?;
    Ok(())
}
# fn main() {}
```

## Where else the second factor counts

- **Password confirmation:** a user with a factor on [confirms it's them](password-confirmation.md) with that factor rather than their password.
- **Impersonation:** an admin who [acts as another user](impersonation.md) passed their own challenge, so the panel counts the other user's as passed.

## Test it

The test kit computes a user's current app code from their secret, reads emailed codes from `mail::fake()`, and marks a session as past the challenge:

```rust,no_run,test_harness {title="tests/multi_factor_authentication.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::auth::HasEmailAuthentication;
use halogen::testing::prelude::*;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_emailed_code_logs_the_admin_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut olivia = User::factory().create().await?;
    olivia.save_email_authentication(true).await?;

    let login = app
        .post("/admin/login")
        .json(json!({ "email": olivia.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin/multi-factor-authentication/challenge");
    // The challenge mails the code as it opens.
    app.get("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .await
        .assert_ok();
    app.post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .json(json!({
            "provider": "email",
            "code": mail.email_authentication_code(&olivia),
        }))
        .await
        .assert_redirect_to("/admin");

    // Requests sent as a user skip the login, so they say the challenge passed.
    app.halogen()
        .index::<OrderResource>()
        .acting_as(&olivia)
        .with_multi_factor_challenge_passed(&olivia)
        .await
        .assert_ok();
    Ok(())
}
```

`app_authentication_code(&user)` returns the code the user's authenticator app shows at `laravel::now()`, which `app.travel(..)` moves. [Test account flows](../testing/accounts.md) covers the rest.

## See also

- How-to: [Profile and account page](profile.md)
- Reference: [`OneTimeCodeInput`](../forms/one-time-code-input.md)
- Reference: [Cargo features](../reference/cargo-features.md)
- Testing: [Test account flows](../testing/accounts.md)
