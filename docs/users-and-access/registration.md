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

Let guests create their own account at `{panel}/register`, from a **Sign up** link under the login form.

Before you start: the panel's [access rule](panel-access.md) still decides who may open the panel, so decide who a new account lets in before you open the page.

## Generate the page

The page is a type of yours that implements `halogen::auth::Registration`, since only your application knows how to create a user. The generator writes one in `src/admin/pages/register.rs` and adds it to the panel:

```sh
cargo run -- make:halogen-page Register --registration
```

Shop's team signs up with the shop's own address, as staff. `register` creates the user from the validated account:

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

`NewAccount` holds what the guest typed, validated: their `name`, their `login` as its field writes it, trimmed, their `password`, which the form checked against its confirmation and the password rules, and the page's own `data`.

The registration form has no user model for a database rule, so `register` checks that the login is free. Keep a unique database index on the email column to reject concurrent registrations of the same address. An `InvalidInput` on a field shows beside that field, and the form keeps what the guest typed but the passwords.

## Turn it on with email verification

`registration::<P>()` adds the page and its link. With `email_verification()`, the sign-up sends the new address a link and holds the user on the prompt until they open it:

Set the panel's access rule to admit unverified team members, then let `email_verification()`
restrict their pages. A rule that requires `email_verified_at` also blocks the verification prompt.
In the panel module, add this rule and builder:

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

Call `with_registration::<RegisterPage>()` with the page type you defined.

What happens on **Create account**:

1. The form validates the page's fields, the password against its confirmation and the password rules.
2. `register` creates the user, who is logged in at once, and the panel dispatches `Registered` with the new user's key and the client's address.
3. With `email_verification()`, the user lands on `{panel}/verify-email`, which has sent the link as it opened. Without it, they land on the panel's home.
4. The panel's access rule runs on their first page as on any other, so an account it refuses is logged in and still kept out.

A sign-up page without email verification lets anyone who knows an address sign up as its owner. Pair the two unless `register` checks ownership another way.

Two sign-ups a minute from one IP address, and two for one login, are allowed. Past that, the form keeps what the guest typed and the login field names the wait, as the [login](auth-pages.md#limit-failed-logins) does.

## Ask for more than the panel's fields

The form starts from `RegistrationFields`: `name`, `login`, `password` and `password_confirmation`, in that order. `type Data` is what the page's own fields collect, `()` or a struct that derives `halogen::Input`, and `register` receives it as `account.data`. Shop asks a new colleague to accept the team's rules:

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

Each field of the panel's is a field builder, so `helper_text`, `hint` and any other option apply to it.

## Link the login and the sign-up

The sign-up page links to the panel's login for users who already have an account. With [`without_login()`](auth-pages.md#use-your-applications-login-page), that link opens the panel's base path, which redirects guests to your application's login.

On your application's login page, add a link to `{panel}/register`. `registration_route_slug("join")` moves the sign-up page to `{panel}/join`.

In a panel with [tenants](../panels/tenancy.md), a new user belongs to no tenant until one adds them, or until they [register one](../panels/tenant-pages.md).

## Test the sign-up

Register the page and enable email verification in the test application’s panel first. Post the form as a guest and check the account and redirect:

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

[Test account flows](../testing/accounts.md) covers the verification link and the events.

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- How-to: [Decide who may use a panel](panel-access.md)
- How-to: [Tenant switching, registration and profile](../panels/tenant-pages.md)
- Testing: [Test account flows](../testing/accounts.md)
