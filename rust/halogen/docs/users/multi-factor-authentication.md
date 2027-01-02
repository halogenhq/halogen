# Multi-Factor Authentication

Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.

## Introduction

A password may leak. With multi-factor authentication (MFA or 2FA), logging in also takes something that only the user has, such as their phone.

You offer it by passing the factors to your panel's `multi_factor_authentication` method. In this example, the `app` method lets each user turn on an authenticator app:

```rs title="src/admin/mod.rs"
.profile::<ProfilePage>()
.multi_factor_authentication(
    MultiFactorAuthentication::new().app(AppAuthentication::new()),
)
```

Users turn a factor on from a section of their [profile](profile.md). A panel without a profile page can't offer one, so it fails to boot. It also does if two of your factors have the same ID.

You may choose between three built-in factors, and offer more than one:

- **Authenticator app**: a code from an app on the user's phone.
- **Email code**: a code that the panel mails when it asks for it.
- **Passkey**: a fingerprint, a face or a security key.

## Preparing the user model

Halogen saves each user's factors in columns of your users table. Add the columns in a migration, for the factors that you offer:

```rs title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"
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
```

Next, add the same columns to your user model:

```rs title="src/models/user.rs"
use halogen::accounts::{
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
```

Each factor has a trait to derive. An app needs `HasAppAuthentication`, and its recovery codes need `HasAppAuthenticationRecovery`. Email codes need `HasEmailAuthentication`, and passkeys need `HasPasskeys`.

The secret and the recovery codes are encrypted. Keep the `#[serde(skip)]` on these fields, so they never appear in a response.

## Logging in with a second factor

Once a user turns a factor on, their password alone doesn't log them in. The panel sends them to a page that asks for the second step. If they turned on several factors, they may switch between them there.

The user has ten minutes to answer, and five tries per minute across all their factors. If they are already logged in elsewhere in your application, the panel still asks for the second step.

:::note
The page is at `{panel}/multi-factor-authentication/challenge`. A JSON request gets a `403` until the user has answered.
:::

Your application may have [Laravel's own two-factor authentication](https://laravel.com/rust/docs/0.x/two-factor-authentication) too. After a password, a social login or a registration, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Laravel's, the panel sends them to your application's challenge page.

A user who [logs in with a passkey](#sign-in-with-a-passkey) skips both. If the panel requires a factor, Laravel's doesn't count as one.

In the handler that checks the code, call `halogen::accounts::record_login(&session, &user)` after `two_factor.challenge(..)`. Then return `Redirect::intended(..)`, which leads back to the panel. A panel that [logs out idle users](login.md#idle-timeout) or [limits how long a login lasts](login.md#login-lifetime) refuses a login that isn't recorded.

## Requiring a second factor

By default, each user decides whether to turn a factor on. If everyone must have one, use the `required` method:

```rs title="src/admin/mod.rs"
use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};

use crate::models::User;

pub fn second_factors() -> MultiFactorAuthentication<User> {
    MultiFactorAuthentication::new()
        .app(AppAuthentication::new().recoverable())
        .required()
}
```

A user without a factor may log in, but only sees a page that asks them to set one up. The page is at `{panel}/multi-factor-authentication/set-up`. The rest of the panel opens as soon as they finish.

### Requiring it for some users

You may ask only some of your users, such as the admins, using the `required_for` method. It takes a function that receives the user:

```rs title="src/admin/mod.rs"
use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};
use laravel::auth::policy;

use crate::models::User;

pub struct SecurityPolicy;

#[policy]
impl SecurityPolicy {
    pub fn requires_second_factor(user: &User) -> bool {
        user.is_admin()
    }
}

pub fn second_factors() -> MultiFactorAuthentication<User> {
    MultiFactorAuthentication::new()
        .app(AppAuthentication::new().recoverable())
        .required_for(SecurityPolicy::requires_second_factor)
}
```

Everyone else may still turn a factor on themselves.

## Using an authenticator app

The app shows a six-digit code that changes every 30 seconds. To set it up, the user scans a QR code on their profile and types the first code. In case the phone's clock is a little off, Halogen also accepts the code just before and the one just after. A code works once, and using it ends the codes before it.

### Naming your panel in the app

The app lists your panel under its brand name. You may show another name using the `brand_name` method:

```rs title="src/admin/mod.rs"
use halogen::accounts::AppAuthentication;

use crate::models::User;

pub fn app_codes() -> AppAuthentication<User> {
    AppAuthentication::new().brand_name("Shop admin")
}
```

### Giving recovery codes

A user who loses their phone may still log in with another factor, or with a recovery code. You may give out these codes using the `recoverable` method. Each code works once:

```rs title="src/admin/mod.rs"
use halogen::accounts::AppAuthentication;

use crate::models::User;

pub fn app_codes() -> AppAuthentication<User> {
    AppAuthentication::new()
        .recoverable()
        .recovery_code_count(10)
}
```

The user gets eight codes, unless you set another number using `recovery_code_count`. The panel shows them once, as the app is set up, with buttons to copy and download them.

A user may ask for a fresh set on their profile, and the old codes then stop working. To remove that button, use the `without_recovery_code_regeneration` method:

```rs title="src/admin/mod.rs"
use halogen::accounts::AppAuthentication;

use crate::models::User;

pub fn app_codes() -> AppAuthentication<User> {
    AppAuthentication::new()
        .recoverable()
        .without_recovery_code_regeneration()
}
```

## Sending codes by email

To mail a six-digit code, pass an `EmailAuthentication` to the `email` method. A code lasts four minutes, and you may change that using `code_expiry`:

```rs title="src/admin/mod.rs"
use halogen::accounts::{EmailAuthentication, MultiFactorAuthentication};
use laravel::time::ToSpan;

use crate::models::User;

pub fn second_factors() -> MultiFactorAuthentication<User> {
    MultiFactorAuthentication::new()
        .email(EmailAuthentication::new().code_expiry(10.minutes()))
}
```

Halogen sends the code when the page that asks for it first opens. If the user has several factors, it waits until they choose this one. A reload doesn't send another.

Implement `From<&User> for Address` to choose where the code goes. The mail is queued, so make sure a [queue worker](../production/queues-and-files.md) is running.

A user may ask for another code. Halogen sends at most two per minute, counting the first one. Only the last code works, and only in the browser that asked for it.

## Offering passkeys

A passkey lets the user confirm with their fingerprint, their face or a security key. You may offer it using the `passkeys` method:

```rs title="src/admin/mod.rs"
use halogen::accounts::{MultiFactorAuthentication, PasskeyAuthentication};

use crate::models::User;

pub fn second_factors() -> MultiFactorAuthentication<User> {
    MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new())
}
```

Users may add several, such as one for their laptop and one for their phone, and give each a name. When the panel asks for a passkey, the user has five minutes and one try. After that, the page asks again.

Browsers only allow passkeys over HTTPS or on `localhost`. Set `APP_URL` to the address where your team opens the panel. Passkeys also need Halogen's `passkeys` feature, which is on by default.

:::warning
A passkey belongs to the host in `APP_URL`. If you move your panel to another host, the old passkeys stop working. The same happens if you rename the table of your users. Give your users another factor before you do either.
:::

### Logging in without a password

You may also let users log in with a passkey alone, using the panel's `passkey_login` method:

```rs title="src/admin/mod.rs"
.profile::<ProfilePage>()
.multi_factor_authentication(
    MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new()),
)
.passkey_login()
```

The login page then has a **Log in with a passkey** button. The device already checks who the user is, so the panel asks for no password and no second step. The panel's [limit on failed logins](login.md#limit-failed-logins) still applies to the network.

This method needs passkeys and the panel's own login page. Password managers may find where users manage their passkeys at `/.well-known/passkey-endpoints`.

## Changing a factor

Before a user turns a factor on or off, or replaces their recovery codes, the panel asks them to [confirm who they are](profile.md). A JSON request without a recent confirmation gets a `423`.

If the panel requires a factor, a user who logged in recently may set up their first one without confirming. Recently means within the panel's [confirmation time](profile.md). If your application has its own login page, call `halogen::accounts::record_login(&session, &user)` after you log the user in, so that this login counts too.

## Writing your own factor

If your team uses another device or service, you may write a provider for it. In this example, some of the team carry a key fob that shows a code, and a service checks it. The shop saves the fob's number on the user, in a `key_fob_serial` column:

```rs title="src/admin/key_fobs.rs"
use halogen::accounts::{
    Challenge, ChallengeInput, MultiFactorAuthenticationProvider,
    MultiFactorAuthenticationProviderActions, Prepared,
};
use halogen::custom::BoxFuture;
use halogen::i18n::Label;
use laravel::http::client;

use super::report_lost_fob::ReportLostFob;
use crate::models::User;

pub struct KeyFobs;

impl MultiFactorAuthenticationProvider<User> for KeyFobs {
    fn id(&self) -> &'static str {
        "key-fob"
    }

    fn label(&self) -> Option<Label> {
        Some("Key fob".into())
    }

    fn is_enabled(&self, user: &User) -> bool {
        user.key_fob_serial.is_some()
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code { length: 6 }
    }

    fn find_user<'a>(&'a self, id: i64) -> BoxFuture<'a, Option<User>> {
        Box::pin(async move { User::find(id).await })
    }

    fn prepare<'a>(
        &'a self,
        _challenge: Challenge<'a, User>,
    ) -> BoxFuture<'a, Prepared> {
        Box::pin(async { Ok(Prepared::Ready) })
    }

    fn verify<'a>(
        &'a self,
        challenge: Challenge<'a, User>,
        answer: &'a str,
    ) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let response = client::post("https://fobs.example.com/verify")
                .form([("user", challenge.user.email.as_str()), ("code", answer)])
                .await?;
            Ok(response.successful())
        })
    }

    fn disable<'a>(&'a self, user: &'a mut User) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            client::post("https://fobs.example.com/revoke")
                .form([("user", user.email.as_str())])
                .ensure_successful()
                .await?;
            user.update().key_fob_serial(None::<String>).await
        })
    }

    fn actions(
        &self,
        actions: MultiFactorAuthenticationProviderActions<User>,
    ) -> MultiFactorAuthenticationProviderActions<User> {
        actions.add::<ReportLostFob>()
    }
}
```

When a user logs in, Halogen asks each provider whether they turned it on. If they turned on several, they only need to pass one. Every try counts toward the five per minute.

Here is what each method does:

| Method | Does |
|---|---|
| `id` | Names the provider in URLs. Use a name in kebab case that no other factor has. |
| `label` | Gives the name that the user reads. |
| `is_enabled` | Says whether the user has turned this factor on. |
| `input` | Asks for a code of some length, or for a passkey. |
| `find_user` | Loads the user again while they aren't logged in yet. |
| `prepare` | Gets ready to ask, for example by sending a code. |
| `verify` | Checks the answer. |
| `disable` | Turns the factor off and removes what it saved. |
| `actions` | Adds buttons to the user's profile. |

If your provider sends a code, return `Prepared::CodeSent` from `prepare`. The page then offers to send another. To make the user wait, return `Prepared::Throttled` with the seconds left.

:::warning
Accept each code only once. If you save a code yourself, save it under the user, the panel and the session of the `Challenge`.
:::

### Managing the factor on the profile

Your provider may add buttons to the profile, such as one to set the factor up. Add them in its `actions` method. Each is a [panel action](../actions/index.md), and Halogen asks the user to confirm who they are before it runs:

```rs title="src/admin/report_lost_fob.rs"
use halogen::action::PanelAction;
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::http::client;

use crate::models::User;

#[derive(Action)]
pub struct ReportLostFob;

impl PanelAction<User> for ReportLostFob {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(user.key_fob_serial.is_some().into())
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        client::post("https://fobs.example.com/replace")
            .form([("user", user.email.as_str())])
            .ensure_successful()
            .await?;
        Ok(ActionResult::success("A new fob is on its way."))
    }
}
```

A user only sees the actions that `authorize` allows. This means you may show **Set up** while the factor is off, and **Turn off** while it is on. For the code itself, use a [one-time code input](../forms/text-input.md), and check it before you save.

### Adding the factor to your panel

To offer your factor with the built-in ones, use the `provider` method:

```rs title="src/admin/mod.rs"
use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};

use crate::models::User;

pub fn second_factors() -> MultiFactorAuthentication<User> {
    MultiFactorAuthentication::new()
        .app(AppAuthentication::new().recoverable())
        .provider(KeyFobs)
}
```

You may also add it to the panel itself, using `multi_factor_authentication_provider`. This is what a [plugin](../plugins/build-a-plugin.md) does, as it doesn't know which factors the panel offers:

```rs title="src/admin/mod.rs"
.profile::<ProfilePage>()
.multi_factor_authentication_provider(KeyFobs)
```

## Asking for a code in your own pages

For an action of the panel, call `requires_password_confirmation` on it, as the [profile page](profile.md#password-confirmation) shows. Before the action runs, a dialog asks for the user's factor, or for their password if they have none. The user may choose another of their factors in the dialog, or use a recovery code.

A page outside the panel may use the same factors. Tell the factor who is asked, on which page and in which session, using a `Challenge`. Here, the shop mails a code before it shows its bank details:

```rs title="src/bank_details.rs"
use halogen::accounts::{
    Challenge, EmailAuthentication, Prepared, attempt_challenge,
};

use crate::models::User;

const PAGE: &str = "/bank-details";

pub async fn mail_code(user: &User, session: &str) -> laravel::Result<Prepared> {
    let challenge = Challenge::new(user, PAGE, session);
    EmailAuthentication::new().send_code(challenge).await
}

pub async fn passes(user: &User, session: &str, code: &str) -> laravel::Result<bool> {
    attempt_challenge("/admin", &user.id.to_string()).await??;
    let challenge = Challenge::new(user, PAGE, session);
    EmailAuthentication::new()
        .verify_code(challenge, code)
        .await
}
```

The `attempt_challenge` function counts the try toward the panel's five per minute. Call it before you check the code.

The other factors have methods for this too:

| Factor | Method | Does |
|---|---|---|
| App | `generate_secret`, `url` | Make a secret, and the address behind its QR code. |
| App | `matching_step` | Check the first code, before you save the secret. |
| App | `verify_code`, `code_at` | Check a code, or make one in a test. |
| Recovery codes | `generate_recovery_codes`, `save_recovery_codes` | Make codes and save them. |
| Recovery codes | `verify_recovery_code`, `remaining_recovery_codes` | Use a code, or count what is left. |
| Passkey | `start_registration`, `finish_registration`, `remove` | Add a passkey, or remove one. |
| Passkey | `start_authentication`, `finish_authentication` | Ask a known user for a passkey. |
| Passkey | `start_login`, `finish_login` | Find the user by their passkey. |

## Helping a user who lost their device

If a user has no phone and no recovery codes left, an admin has to clear their factors. You may do so with a function like this one:

```rs title="src/admin/actions/reset_second_factors.rs"
use halogen::accounts::{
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
```

Call it from a [record action](../actions/index.md) that only admins may run. If you wrote a provider, call its `disable` method too. The user then logs in with their password alone. If the panel requires a factor, they have to set one up again before they see anything else.

## Testing the login

In a test, you may go through the whole login by reading the code from the mail. If the login isn't what you test, you may say that the user already passed it:

```rs title="tests/multi_factor_authentication.rs"
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::accounts::HasEmailAuthentication;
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
        .acting_as_past_challenge(&olivia)
        .await
        .assert_ok();
    Ok(())
}
```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Factors | `multi_factor_authentication` | Choose the factors to offer. |
| Passkey login | `passkey_login` | Let users log in without a password. |
| One factor | `multi_factor_authentication_provider` | Add a factor beside the others. |

These belong to the factors that you pass:

| Option | Method | Does |
|---|---|---|
| Authenticator app | `app` | Offer codes from an app. |
| Email | `email` | Offer codes by email. |
| Passkeys | `passkeys` | Offer passkeys. |
| Your own | `provider` | Offer a factor that you wrote. |
| Required | `required`, `required_for` | Ask everyone, or some users, to have one. |
| App's name | `brand_name` | Name your panel in the app. |
| Recovery codes | `recoverable`, `recovery_code_count` | Give codes for a lost phone. |
| Fresh codes | `without_recovery_code_regeneration` | Remove the button that replaces them. |
| Code's life | `code_expiry` | Choose how long an emailed code lasts. |
