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

Let guests create their own accounts through a sign-up form that the panel's login page links to.

Before you start: choose the [panel access rule](panel-access.md) that applies to the accounts a sign-up creates.

## Generate the page

Generate a page that implements `halogen::auth::Registration`:

```sh
cargo run -- make:halogen-page Register --registration
```

The command writes `src/admin/pages/register.rs` and registers it on the panel. Your `register` method creates the account, because the application owns its user model. This one accepts work addresses alone and gives each new account `Role::Staff`:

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

`NewAccount` holds the validated `name`, the login field's dehydrated `login`, the password and your page's `data`. The password has passed its confirmation and the password rules, and text fields are trimmed by default.

Check uniqueness in `register` with an explicit database rule, since a registration form has no resource table for a field's `unique()`. Keep a unique index in the database too, so that two requests at once can't claim the same address. Return `InvalidInput` to attach an error to a field. A failed submit keeps what the guest typed, except the passwords.

## Turn it on with email verification

`registration::<P>()` serves the page at `{panel}/register` and adds **Sign up** under the login form. Pair it with `email_verification()` when the application needs proof that the guest owns the address:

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

Call `with_registration::<RegisterPage>()` with your page's type. The policy admits team members whose address isn't verified yet, and the verification gate keeps them off the panel's pages until they open their link. An admission rule that required `email_verified_at` would also shut them out of the verification prompt.

## What happens on Create account

When the guest presses **Create account**, the panel validates every field of the form, the password's confirmation and the password rules together. An empty or wrong submit marks each field to fix at once, so the guest never fixes one error only to meet the next. The checks in your `register` run once the form passes, so an address that's taken shows its error on that later submit.

Then `register` creates the user, whom the panel logs in, and the panel dispatches `Registered` with the user's key and the client's IP. With email verification, the guest lands on `{panel}/verify-email`, and opening that prompt sends the link. Without it, they land on the panel's home. The panel's admission rule runs on that first protected request, so creating an account doesn't by itself open the panel.

:::warning
Without email verification or a check of ownership in `register`, a guest can sign up with an address they don't control.
:::

Registration allows 2 attempts a minute for each IP and 2 for each login. Over either limit, the form stays on screen and the login field names the wait, as on the [login page](auth-pages.md#limit-failed-logins).

## Ask for more than the panel's fields

`RegistrationFields` gives the `name`, `login`, `password` and `password_confirmation` fields, in that order. Set `type Data` to an input struct for more fields, and read them from `account.data`. This page also asks the guest to accept the team's rules:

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

The panel's fields take their usual builder options, such as `helper_text` and `hint`. The checkbox's `accepted()` is validated with the other fields, so an unticked box shows its error beside the others.

## Link the login and the sign-up

The registration page links returning users to the panel's login. With [`without_login()`](auth-pages.md#use-your-applications-login-page), it links to the panel's base path, which sends guests on to your application's login; link that page to `{panel}/register` yourself.

`registration_route_slug("join")` serves the page at `{panel}/join` instead. In a panel with [tenants](../panels/tenancy.md), a sign-up creates no membership: the user waits until someone adds them to a tenant, or [registers one](../panels/tenant-pages.md).

## Test the sign-up

Set up registration and email verification on the test application's panel, then submit the form as a guest:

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

The test checks the redirect to the verification prompt and the stored address, which isn't verified yet. An empty JSON submit answers `422` with an error for each of `name`, `email` and `password`, which `assert_invalid(&["name", "email", "password"])` checks. [Test account flows](../testing/accounts.md) covers following verification links and asserting security events.

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- How-to: [Tenant switching, registration and profile](../panels/tenant-pages.md)
- Testing: [Test account flows](../testing/accounts.md)
