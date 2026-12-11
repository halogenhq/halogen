---
title: "Configure multi-factor authentication"
description: Offer authenticator codes, emailed codes, passkeys or a factor of your own, with optional enrollment requirements for selected users.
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

Ask a user who enrolled a second factor for it after their password, and require enrollment where their role needs it. Register a [profile](profile.md) first: users set up and remove their factors there.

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

`required_for` takes a policy ability; `required()` covers everyone. Without either, enrollment is optional, as it is in Shop. Boot rejects multi-factor authentication without a profile, and two providers with one ID.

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

Keep secrets, recovery codes and passkeys out of serialization with `#[serde(skip)]`. A missing derive or a field of the wrong type fails compilation. Add the matching database columns:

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

A user with an enabled factor goes from the login form to `{panel}/multi-factor-authentication/challenge`. The pending login lasts ten minutes. All providers share one budget of five attempts a minute per user, counted before the answer is checked. A valid answer completes the login; an expired challenge, a changed password or the removal of every factor sends the user back to the login form.

A user signed in elsewhere still passes the panel's challenge, and a JSON request that needs it gets `403`. A required user without an enabled provider goes to the set-up page. The challenge, the set-up page and logout stay reachable.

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

App codes are six-digit SHA-1 TOTP codes with 30-second periods and one period of tolerance either side. The accepted step is stored conditionally, so a code can't pass twice, even in concurrent requests. Secrets use encrypted storage.

`recoverable()` hands out eight recovery codes by default; `recovery_code_count` changes the count. Each code works once. `without_recovery_code_regeneration()` removes the control that replaces them. `brand_name` overrides the issuer the authenticator app shows. The profile shows recovery codes once, so ask users to store them somewhere safe.

## Configure emailed codes

Email codes have six digits and expire after four minutes unless `code_expiry_minutes` sets another time. Their cached hashes are bound to the user, the panel and the browser session, and a code that passes is spent. Asking for another code replaces the earlier one, at most twice a minute per user.

Delivery queues `EmailAuthenticationCode` to the model's mail address, so a queue worker must run. An enabled factor still requires the user to control that address.

## Offer passkeys

Passkeys use WebAuthn through the user's authenticator. Users register, name and remove them on the profile. Enrollment and sign-in need the same HTTPS origin, or localhost: the relying party's host and origin come from the URL generator.

A ceremony lasts five minutes, belongs to the browser that started it and works once. An assertion must match one of the user's registered credentials. The default-enabled `passkeys` feature supplies this provider.

## Add a provider of your own

`MultiFactorAuthentication::provider` offers a factor that Halogen doesn't ship, such as codes by text message, from your application or a plugin crate. It takes a [`MultiFactorAuthenticationProvider`](https://docs.rs/halogen/latest/halogen/auth/trait.MultiFactorAuthenticationProvider.html), and the challenge asks for it as it asks for the built-in providers:

| Method | Does |
|---|---|
| `id` | Names the provider among the panel's, as `sms`; the challenge's request and the actions' URLs use it. |
| `label` | Names it in the choice between providers and on the profile. |
| `is_enabled` | Says whether the user turned it on, from the user model. |
| `input` | Asks for a code of a given length, or a passkey assertion. |
| `find_user` | Reads the user again while the challenge runs, as no one is logged in yet. |
| `prepare` | Gets the challenge ready as it opens or as the user asks for another code, such as sending the text message. |
| `verify` | Checks the answer and spends it. |
| `disable` | Turns the factor off and deletes what it stored. |
| `actions` | Adds the actions that set the factor up and turn it off. |

Scope anything `prepare` keeps to the `Challenge`'s user, panel and session, so a code sent to one browser never passes another's challenge.

### Setting it up from the profile

The profile's section and the set-up page list your provider under its label, with whether the user turned it on. Its `actions` adds the controls that manage it, each a [user menu action](../panels/user-menu.md#add-links-and-actions), to the `ProviderActions` it receives, as `actions.add::<SetUpTextMessages>().add::<TurnOffTextMessages>()`. The buttons show in that order.

Each action runs for the logged-in user on no record. Its `authorize` decides whether the user sees it, so the set-up shows while the factor is off and turning it off shows while it is on. A set-up's modal asks for the code your provider sent, as a `OneTimeCodeInput`, and its `handle` saves the factor once the code is right, or returns the field's error. The buttons post to `{panel}/multi-factor-authentication/{provider}/actions/{action}`: an unknown provider or action answers `404`, a denied one `403` and invalid input `422`. After a run, the action's toast shows and the page reads the provider's state again.

An action that takes a built-in action's name, or whose modal can't be submitted, panics at boot.

## Reset a user's factors

An authorized recovery action can clear the factors of a user who lost their device, through the storage traits:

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

Authorize the caller before running it; a provider of your own resets through its `disable`. During impersonation the target's challenge counts as passed, because the acting user already passed their own; a recent password confirmation stays tied to its user.

## Test a challenge

Use the mail fake to read the code, and carry the pending login's cookies:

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

Also test required enrollment, wrong and replayed answers, expiry and removed factors. A test of a provider of your own posts its actions like any user menu action, and a plugin's tests can stand in for a provider with `FakeMultiFactorAuthenticationProvider`, which accepts one fixed code for the users it's enabled for and records each challenge it prepared and each answer that passed. [Account tests](../testing/accounts.md) cover the helpers for a passed challenge when the test concerns another operation.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Ask for the password again](password-confirmation.md)
- Reference: [Optional features](../reference/optional-features.md)
- Testing: [Test account flows](../testing/accounts.md)
