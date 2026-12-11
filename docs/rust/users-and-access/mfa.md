---
title: Multi-factor authentication
description: Offer authenticator codes, emailed codes and passkeys, and require a second factor for selected users.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/password-confirmation
  - forms/one-time-code-input
  - testing/accounts
  - reference/optional-features
prerequisites:
  - users-and-access/login
filament: multiFactorAuthentication
---

Require an enabled second factor after login credentials, and choose which users must enroll one.

Before you start: register a [profile](profile.md) where users can manage their factors.

## Enable providers and enrollment rules

Pass a `MultiFactorAuthentication` configuration to the panel. This example offers the same three providers as Shop and adds mandatory enrollment for admins:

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

Shop itself leaves enrollment optional. Use `required_for(ability)` for selected users or `required()` for everyone. Without either, users choose whether to enroll. The panel fails its boot check if MFA is configured without a profile.

## Add the user-model storage

Derive each provider's storage trait on the user model:

| Provider | Derive | Required columns |
|---|---|---|
| `AppAuthentication` | `HasAppAuthentication` | `app_authentication_secret: Option<Encrypted<String>>`, `app_authentication_last_step: Option<i64>` |
| App recovery codes | `HasAppAuthenticationRecovery` | `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>` |
| `EmailAuthentication` | `HasEmailAuthentication` | `has_email_authentication: bool` |
| `PasskeyAuthentication` | `HasPasskeys` | `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>` |

Mark secrets, recovery codes and passkeys `#[serde(skip)]` to exclude them from serialized records. App and passkey derives also use `email` as the account name. Missing traits and incorrectly typed columns fail compilation. This model has the required fields:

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

Add their database columns in a migration:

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

## Complete a challenge

A user with an enabled factor reaches `{panel}/multi-factor-authentication/challenge` after credentials pass. The panel completes login when one of their providers accepts the answer.

The pending login lasts 10 minutes. Each user has 5 attempts a minute across providers, counted before verification; excess attempts receive `429` with a toast. Codes use [`OneTimeCodeInput`](../forms/one-time-code-input.md), which supports pasting and autofill. Users with multiple factors can choose **Other ways to confirm**; unused recovery codes add **Use a recovery code**.

An expired challenge, changed password or removal of all enabled factors during a pending login returns to login with "Your login has expired. Log in again."

Protected panel requests also require a challenge when the user logged in elsewhere in the application. [Social login](social-login.md) follows the same challenge flow. Requests expecting JSON receive `403` when a challenge is required.

Users covered by the enrollment rule who have no enabled factor are directed to `{panel}/multi-factor-authentication/set-up`. The challenge, setup and logout routes remain reachable so they can enroll or leave.

## Offer authenticator app codes

`AppAuthentication` uses six-digit SHA-1 TOTP codes with 30-second periods. It accepts the adjacent periods to tolerate clock drift. A conditional database update records the accepted step, preventing reuse across concurrent requests or servers. Secrets are encrypted with `APP_KEY`.

Enable recovery codes and customize the issuer:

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

| Option | Effect |
|---|---|
| `recoverable()` | Shows recovery codes once during setup; each can replace an app code once. Requires `HasAppAuthenticationRecovery`. |
| `recovery_code_count(n)` | Changes the default count of 8 codes |
| `without_recovery_code_regeneration()` | Removes the option to replace recovery codes |
| `brand_name(..)` | Overrides the panel brand as the authenticator issuer |

## Offer emailed codes

`EmailAuthentication` sends a six-digit code when its challenge opens. Codes last 4 minutes by default; set `code_expiry_minutes(n)` to change the duration. The cache stores a hash scoped to the user, panel and browser session. A successful code is spent.

Requesting another code replaces the prior code, with at most 2 sends a minute per user. Delivery queues `halogen::mail::EmailAuthenticationCode` to the address the user model converts into, so run a [queue worker](../deployment/workers.md).

## Offer passkeys

`PasskeyAuthentication` uses WebAuthn to confirm identity through the user's authenticator, such as a fingerprint, PIN or security key. Users add, name and remove passkeys on their profile and select **Use passkey** on a challenge.

The relying-party ID comes from the URL generator's host, and ceremonies are checked against its origin. During requests this is the request's scheme and host; outside requests it is `APP_URL`. Register and authenticate on the same origin, using HTTPS or `localhost`. A passkey registered for `staging.example.com` does not authenticate on `example.com`.

Assertions must match the user's registered passkeys. WebAuthn checks signatures and counters, including authenticators that report zero counters. Counters do not prove that a passkey has never been copied. Ceremony state lasts 5 minutes, is bound to the initiating browser, and is consumed once.

Passkeys require the default-enabled `passkeys` [Cargo feature](../reference/optional-features.md).

## Implement another provider

Add a `MultiFactorAuthenticationProvider` through `provider(..)`:

| Method | Responsibility |
|---|---|
| `id` | Distinct provider identifier, such as `sms` |
| `label` | Text shown in the factor picker |
| `is_enabled(user)` | Whether the user has enrolled |
| `input` | `ChallengeInput::Code { length }` or `ChallengeInput::Passkey` |
| `find_user(id)` | Retrieve the account for a pending login |
| `prepare(challenge)` | Prepare the answer, such as sending a code, and return `Prepared` |
| `verify(challenge, answer)` | Verify and spend the answer |
| `disable(user)` | Remove the factor and its stored state |

`Challenge` carries the user, panel path and session ID for scoping provider state. `halogen::auth::attempt_challenge` applies the shared attempt limit. Provide your own enrollment interface, for example in a profile section.

## Reset lost factors

An authorized admin action can use the storage traits to clear a colleague's factors when they lose access to their device and recovery codes:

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

Protect the action with your policy. Password confirmation uses an enabled factor instead of the password, as described in [Ask for the password again](password-confirmation.md). During [impersonation](impersonation.md), the target's challenge counts as passed because the acting admin has passed their own.

## Test a challenge

Use the test kit to read codes and mark completed challenges:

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

`app_authentication_code(&user)` computes the current authenticator code using `laravel::now()`; `app.travel(..)` changes that time. [Test account flows](../testing/accounts.md) covers the other providers and failure cases.

## See also

- Reference: [`OneTimeCodeInput`](../forms/one-time-code-input.md)
- Reference: [Cargo features](../reference/optional-features.md)
- Testing: [Test account flows](../testing/accounts.md)
