---
title: "Let users sign up"
description: Create staff accounts through a typed registration form, then apply verification and panel admission.
type: how-to
related:
  - users-and-access/login
  - users-and-access/panel-access
  - users-and-access/customize-auth-pages
  - tenancy/tenant-pages
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: registration
---

Let colleagues create accounts through a sign-up form linked from login. Choose a [panel entry rule](panel-access.md) appropriate for the accounts your registration handler creates.

## Generate the registration page

```sh
cargo run -- make:halogen-page Register --registration
```

The page implements `Registration` and owns account creation:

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

`NewAccount` carries validated name, dehydrated login, password and your extra `data`. The password has passed confirmation and password rules. The handler checks login uniqueness explicitly because a guest form has no resource table for `unique()`.

Keep a database unique index as well as the rule, so concurrent requests cannot claim the same address. Return `InvalidInput` for a field error. Failed submissions retain non-password input.

## Register the page and verification gate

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

The helper registers the page type with `registration::<P>()` and enables verification. The panel serves `{panel}/register` and adds **Sign up** to login. An admission rule must allow unverified accounts to reach the verification prompt.

On **Create account**, the panel validates fields together before calling `register`. It logs the returned user in and dispatches `Registered`. Verification sends the user to its prompt; otherwise the panel home follows. Account creation doesn't grant panel admission: that rule runs on the protected destination.

Registration permits two attempts per minute per IP and two per login. Excess attempts keep the form visible with a wait message.

## Collect additional requirements

`RegistrationFields` supplies name, login, password and confirmation. Use an `Input` data type for application fields:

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

Read those values through `account.data`. The checkbox's `accepted()` rule validates alongside the other fields. Keep role assignment in server code rather than taking a privileged role from guest input.

## Connect account and tenant flows

`registration_route_slug("join")` changes the path. The page links returning users to the panel login. With `without_login()`, it links to the panel root; add the sign-up link to your application login yourself.

A sign-up creates no tenant membership. Users can wait for an invitation or reach a configured tenant-registration page. Verify address ownership before relying on it for recovery or emailed authentication codes.

## Test registration

Submit the guest form and assert both the redirect and stored, unverified account:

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

Also assert all required-field errors from an empty submission, duplicate logins and panel denial after creation. Use mail and event fakes for verification and `Registered` assertions.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Require verified addresses](email-verification.md)
- Testing: [Test account flows](../testing/accounts.md)
