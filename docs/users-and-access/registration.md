---
title: Let users sign up
description: Let guests create accounts through your registration page, with validation, email verification and panel access checks.
type: how-to
related:
  - users-and-access/auth-pages
  - users-and-access/panel-access
  - users-and-access/custom-login
  - panels/tenant-pages
  - testing/accounts
prerequisites:
  - users-and-access/auth-pages
filament: registration
---

Let guests create accounts through a sign-up form linked from the panel's login page.

Before you start: choose the [panel access rule](panel-access.md) that will apply to accounts created through registration.

## Generate the page

Generate a page implementing `halogen::auth::Registration`:

```sh
cargo run -- make:halogen-page Register --registration
```

The command writes `src/admin/pages/register.rs` and registers it on the panel. Your `register` method creates the account because the application owns its user model. This example accepts work addresses and assigns `Role::Staff`:

```rust,standalone_crate {title="src/admin/pages/register.rs"}
# use app::*;
use halogen::auth::{NewAccount, Registration};
use halogen::json::{Map, Value};
use laravel::http::Request;
use laravel::model::create;
use laravel::validation::{DatabaseRules, InvalidInput, Rule, Rules};

use crate::models::{Role, User};

/// The address every member of the team has.
const TEAM_DOMAIN: &str = "@example.com";

/// The sign-up page, where a new colleague creates their account with their work address.
pub struct RegisterPage;

impl Registration for RegisterPage {
    type User = User;
    type Data = ();

    async fn register(
        account: NewAccount<()>,
        _request: &Request,
    ) -> laravel::Result<User> {
        let email = account.login.to_lowercase();
        if !email.ends_with(TEAM_DOMAIN) {
            return Err(InvalidInput::new()
                .with("email", "Sign up with your work address.")
                .into());
        }
        let input = Map::from_iter([("email".to_owned(), Value::from(email.as_str()))]);
        Rules::new()
            .field("email", [Rule::unique(User::email)])
            .validate(&input)
            .await?;
        create!(User {
            name: &account.name,
            email: &email,
            password: account.password.as_str(),
            role: Role::Staff,
        })
        .await
    }
}
# fn main() {}
```

`NewAccount` contains the validated `name`, the login field's dehydrated `login`, the password and your page's `data`. The password has passed confirmation and password rules. Text fields are trimmed by default.

Check uniqueness in `register` with an explicit database rule. Registration forms have no resource table for field-level `unique()`. Keep a unique database index too, so concurrent requests cannot claim the same address. Return `InvalidInput` to attach errors to fields; failed submissions retain input except passwords.

## Turn it on with email verification

Use `registration::<P>()` to expose `{panel}/register` and **Sign up** beneath login. Pair it with `email_verification()` when the application needs proof of address ownership:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::auth::policy;

use crate::models::{Role, User};

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Staff)
    }
}

pub fn with_registration<P: halogen::auth::Registration<User = User>>() -> Panel<User> {
    Panel::new(TeamPolicy::view_panel)
        .registration::<P>()
        .email_verification()
}
# fn main() {}
```

Call `with_registration::<RegisterPage>()` with your page type. The example admits unverified team members through panel admission, then uses the verification gate to restrict their pages. Requiring `email_verified_at` in admission would also block the verification prompt.

On **Create account**, the panel validates the form, calls `register`, logs the returned user in and dispatches `Registered` with the user key and client IP. With email verification enabled, it redirects to `{panel}/verify-email`; opening the prompt sends the verification link. Otherwise it redirects home. Admission runs on the resulting protected request, so creating an account does not guarantee access.

:::warning
Without email verification or an ownership check in `register`, a guest can register an address they do not control.
:::

Registration allows 2 attempts a minute per IP and 2 per login. Over either limit, the form remains visible and the login field states the wait, as on [login](auth-pages.md#limit-failed-logins).

## Ask for more than the panel's fields

`RegistrationFields` supplies `name`, `login`, `password` and `password_confirmation` in that order. Set `type Data` to an input struct for additional fields and read them from `account.data`. This variation requires acceptance of the team's rules:

```rust,standalone_crate {title="src/admin/pages/register.rs"}
# use app::*;
use halogen::Input;
use halogen::auth::{NewAccount, Registration, RegistrationFields};
use halogen::form::{Checkbox, Form};
use laravel::http::Request;
use laravel::model::create;
use laravel::validation::DatabaseRules;
use serde::{Deserialize, Serialize};

use crate::models::{Role, User};

/// What the sign-up asks for beyond the account.
#[derive(Input, Serialize, Deserialize)]
pub struct TeamRules {
    pub accepts_rules: bool,
}

pub struct RegisterPage;

impl Registration for RegisterPage {
    type User = User;
    type Data = TeamRules;

    fn form(
        form: Form<TeamRules>,
        fields: RegistrationFields<TeamRules>,
    ) -> Form<TeamRules> {
        let RegistrationFields {
            name,
            login,
            password,
            password_confirmation,
        } = fields;
        form.components((
            name,
            login.helper_text("Your work address, which receives the link to verify it."),
            password,
            password_confirmation,
            Checkbox::new(TeamRules::accepts_rules)
                .label("I've read the team's rules for handling customers' data")
                .accepted(),
        ))
    }

    async fn register(
        account: NewAccount<TeamRules>,
        _request: &Request,
    ) -> laravel::Result<User> {
        let email = account.login.to_lowercase();
        if !email.ends_with("@example.com") {
            return Err(laravel::validation::InvalidInput::new()
                .with("email", "Sign up with your work address.")
                .into());
        }
        let input = halogen::json::Map::from_iter([(
            "email".to_owned(),
            halogen::json::Value::from(email.as_str()),
        )]);
        laravel::validation::Rules::new()
            .field("email", [laravel::validation::Rule::unique(User::email)])
            .validate(&input)
            .await?;
        create!(User {
            name: &account.name,
            email: &email,
            password: account.password.as_str(),
            role: Role::Staff,
        })
        .await
    }
}
# fn main() {}
```

The supplied fields accept their normal builder options, including `helper_text` and `hint`.

## Link the login and the sign-up

The registration page links returning users to panel login. With [`without_login()`](auth-pages.md#use-your-applications-login-page), it links to the panel base path, which sends guests to application login. Add a link to `{panel}/register` from that application page.

Use `registration_route_slug("join")` to serve registration at `{panel}/join`. In a panel with [tenants](../panels/tenancy.md), registration creates no membership. The user must be added to a tenant or [register one](../panels/tenant-pages.md).

## Test the sign-up

Configure registration and email verification on the test application's panel, then submit as a guest:

```rust,no_run,test_harness {title="tests/registration.rs"}
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_colleague_signs_up_with_an_unverified_address(
    app: Application,
) -> laravel::Result<()> {
    app.post("/admin/register")
        .json(json!({
            "name": "Ana Lima",
            "email": "ana@example.com",
            "password": "correct horse battery staple",
            "password_confirmation": "correct horse battery staple",
            "accepts_rules": true,
        }))
        .await
        .assert_redirect_to("/admin/verify-email");

    let ana = User::query()
        .filter(User::email.eq("ana@example.com"))
        .first()
        .await?;
    assert!(ana.is_some_and(|ana| ana.email_verified_at.is_none()));
    Ok(())
}
```

The test checks the verification redirect and the unverified stored address. [Test account flows](../testing/accounts.md) covers following verification links and asserting security events.

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- How-to: [Tenant switching, registration and profile](../panels/tenant-pages.md)
- Testing: [Test account flows](../testing/accounts.md)
