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

The page implements `Registration`, which lays out the form and creates the account:

```rust,standalone_crate {title="src/admin/pages/register.rs"}
# use app::*;
use halogen::auth::{NewAccount, Registration, RegistrationFields};
use halogen::form::Form;
use halogen::json::Value;
use laravel::http::Request;
use laravel::model::create;
use laravel::validation::InvalidInput;

use crate::models::{Role, User};

/// The address every member of the team has.
const TEAM_DOMAIN: &str = "@example.com";

/// The sign-up page, where a new colleague creates their account with their work address.
pub struct RegisterPage;

impl Registration for RegisterPage {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: RegistrationFields<()>) -> Form<()> {
        let RegistrationFields {
            name,
            login,
            password,
            password_confirmation,
        } = fields;
        form.components((
            name,
            // One address opens one account, whatever its case.
            login
                .dehydrate_state_with(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                })
                .unique_in(User::email),
            password,
            password_confirmation,
        ))
    }

    async fn register(
        account: NewAccount<()>,
        _request: &Request,
    ) -> laravel::Result<User> {
        if !account.login.ends_with(TEAM_DOMAIN) {
            return Err(InvalidInput::new()
                .with("email", "Sign up with your work address.")
                .into());
        }
        create!(User {
            name: &account.name,
            email: &account.login,
            password: account.password.as_str(),
            role: Role::Staff,
        })
        .await
    }
}
# fn main() {}
```

A guest's form has no table of its own, so `unique()` has nothing to check against, and the page refuses it. `unique_in(User::email)` names the column to check instead, as on a [schema page](../pages/schema-pages.md#choose-related-records-and-check-unique-values), and its error shows under the field with the others. `dehydrate_state_with` turns the address into the one the field validates and writes, so the check and the account see the same lower-case address.

`NewAccount` carries the validated name, the dehydrated login, the password and your extra `data`. The password has passed confirmation and the password rules. Keep a unique index on the column as well as the rule, so two requests at once can't claim one address. Return `InvalidInput` for a field error that only `register` can tell. A failed submission keeps every input but the passwords.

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

On **Create account**, the panel validates the fields together before it calls `register`. It logs the returned user in and dispatches `Registered`. Verification sends the user to its prompt; otherwise the panel's home follows. Creating an account grants no admission to the panel: that rule runs on the protected destination.

Registration permits two attempts a minute from one IP address and two for one login. Further attempts keep the form visible with a message that says how long to wait.

## Collect additional requirements

`RegistrationFields` supplies the name, login, password and confirmation. Use an `Input` data type for the application's own fields:

```rust,standalone_crate {title="src/admin/pages/register.rs"}
# use app::*;
use halogen::Input;
use halogen::auth::{NewAccount, Registration, RegistrationFields};
use halogen::form::{Checkbox, Form};
use laravel::http::Request;
use laravel::model::create;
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
            login
                .helper_text("Your work address, which receives the link to verify it.")
                .ends_with(["@example.com"])
                .unique_in(User::email),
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
        create!(User {
            name: &account.name,
            email: &account.login,
            password: account.password.as_str(),
            role: Role::Staff,
        })
        .await
    }
}
# fn main() {}
```

Read those values through `account.data`. The checkbox's `accepted()` rule and the login's `ends_with` validate with the other fields, so an empty or wrong submission names every field to fix at once. Keep the role in server code rather than taking a privileged role from a guest's input.

## Connect account and tenant flows

`registration_route_slug("join")` changes the path. The page links returning users to the panel's login. With `without_login()`, it links to the panel's root; add the sign-up link to your application's login yourself.

A sign-up creates no tenant membership. Users can wait for an invitation or reach a configured tenant registration page. Verify that the user owns the address before relying on it for recovery or emailed authentication codes.

## Test registration

Submit the guest form and assert both the redirect and the stored, unverified account:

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

Also assert the errors of an empty submission, a second sign-up with the same address in another case, and the panel's denial after the account is created. Use the mail and event fakes for the verification mail and `Registered`.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Require verified addresses](email-verification.md)
- How-to: [Validate input](../forms/validation.md#keep-a-value-unique)
- Testing: [Test account flows](../testing/accounts.md)
