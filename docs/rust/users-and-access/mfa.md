---
title: "Configure multi-factor authentication"
description: Offer authenticator codes, emailed codes and passkeys, with optional enrollment requirements for selected users.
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

Require a second factor after credentials for users who enrolled one, and require enrollment where the role needs it. Register a [profile](profile.md) first so users can manage their factors.

## Configure providers and required enrollment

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

`required_for` takes a policy ability; `required()` covers everyone. Without either, enrollment is optional. Shop offers factors without requiring enrollment. Boot rejects MFA without a profile and provider IDs that repeat.

## Add storage to the user model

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

| Provider | Derive | Stored values |
|---|---|---|
| Authenticator app | `HasAppAuthentication` | Encrypted secret and last accepted step |
| Recovery codes | `HasAppAuthenticationRecovery` | Encrypted code list |
| Email | `HasEmailAuthentication` | Enabled flag |
| Passkeys | `HasPasskeys` | JSON passkey list |

Keep secrets, recovery codes and passkeys out of serialization. Missing traits or incorrect field types fail compilation. Add the corresponding database columns:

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

## Complete challenges and enrollment

An enabled factor leads credentials to `{panel}/multi-factor-authentication/challenge`. Pending login lasts ten minutes. The shared provider budget permits five attempts per minute per user, counted before verification. A valid answer completes login; expired state, changed password or removal of all factors returns to login.

A user signed in elsewhere still passes the panel challenge. JSON requests needing it receive `403`. Required users without an enabled provider go to the setup page. Challenge, setup and logout stay reachable.

## Configure authenticator codes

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

App codes use six-digit SHA-1 TOTP with 30-second periods and adjacent-period tolerance. Accepted steps are stored conditionally to prevent replay across concurrent requests. Secrets use encrypted storage.

`recoverable()` supplies eight recovery codes by default; `recovery_code_count` changes the count. Each code works once. `without_recovery_code_regeneration()` removes replacement controls. `brand_name` overrides the authenticator issuer label. Display recovery codes once and ask users to retain them securely.

## Configure emailed codes

Email codes have six digits and expire after four minutes unless `code_expiry_minutes` overrides it. Cached hashes are bound to user, panel and browser session. Success spends the code. Requesting another replaces the earlier code and permits two sends a minute per user.

Delivery queues `EmailAuthenticationCode` to the model's mail address. A worker must run. An enabled factor still requires the user to control that address.

## Offer passkeys

Passkeys use WebAuthn through the user's authenticator. Enrollment, names and removal live on the profile. Use the same HTTPS origin or localhost for enrollment and authentication: the relying-party host and origin come from the URL generator.

Ceremony state lasts five minutes, belongs to the initiating browser and works once. Assertions must match the user's registered credentials. The default-enabled `passkeys` feature supplies this provider.

## Add a provider or reset factors

`provider` accepts a `MultiFactorAuthenticationProvider` with a distinct ID, label, enrollment lookup, input shape, user lookup, preparation, verification and disable methods. Scope prepared state using the challenge's user, panel and session. Supply your own enrollment controls.

An authorized recovery action can clear lost factors through their storage traits:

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

Authorize this helper before calling it. During impersonation the target's MFA is marked passed because the acting user already passed their own; recent password confirmation remains tied to its user.

## Test a challenge

Use mail fakes to retrieve codes and preserve pending-login cookies:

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

Also test required enrollment, incorrect and replayed answers, expiry and removed factors. Account tests provide helpers for completed challenges when the test concerns another operation.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Ask for the password again](password-confirmation.md)
- Reference: [Optional features](../reference/optional-features.md)
- Testing: [Test account flows](../testing/accounts.md)
