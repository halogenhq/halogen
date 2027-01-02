# Registration

Let colleagues create their own account, choose who may, and ask them to verify their email address.

## Introduction

By default, you create the accounts of your team yourself, or [invite each colleague](inviting-colleagues.md). To let colleagues sign up on their own, add a registration page to the panel. Create one with this command:

```shell
cargo run -- make:halogen-page Register --registration
```

The page has two parts: a form, and a function that creates the user. This one accepts anyone with a work address and gives them the staff role:

```rs title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, Password and Confirm password fields."
use halogen::accounts::{NewAccount, Registration, RegistrationFields};
use halogen::form::Form;
use halogen::json::Value;
use laravel::http::Request;
use laravel::model::create;
use laravel::validation::InvalidInput;

use crate::models::{Role, User};

/// The address every member of the team has.
const TEAM_DOMAIN: &str = "@example.com";

/// The sign-up page, where a new colleague creates their account with their work
/// address.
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
            ..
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
```

Pass it to the panel's `registration` method:

```rs title="src/admin/mod.rs"
.registration::<pages::RegisterPage>()
.email_verification()
```

The page is at `/admin/register`, and a "Sign up" link on the login page leads there. Once the account exists, the user is logged in. In this example they then have to [verify their email address](#email-verification) before the panel opens.

If your panel uses your application's own login page, add the link there yourself.

## Building the form

Implement the `Registration` trait. Its `form` method receives the panel's fields as `RegistrationFields`: `name`, `login`, `password` and `password_confirmation`. You may arrange them and add your own rules. You may leave out the name. If another one is missing, your application doesn't start and tells you which.

Two accounts must not share an address. The form doesn't know your table, so tell it where to look using `unique_in`. Keep a unique index on the column too, in case two people sign up at the same moment.

The sample also turns the email address into lowercase before it checks and saves it, using `dehydrate_state_with`. That way, `Ana@Example.com` and `ana@example.com` are one account. [Ignore capitals on the login page](login.md#lowercase-login) as well, so that a user can type either one.

### Asking for something else

You may add fields that aren't part of the account. Declare them in a struct that derives `Input`, and name it as the page's `Data`. If you ask for nothing else, write `type Data = ()`, as the first sample does.

Here colleagues must also accept the rules of the team, using `accepted`. The form itself refuses an address from outside, using `ends_with`:

```rs title="src/admin/pages/register.rs" preview="A sign-up form with Name, Email address, a checkbox to accept the rules of the team, Password and Confirm password."
use halogen::Input;
use halogen::accounts::{NewAccount, Registration, RegistrationFields};
use halogen::form::{Checkbox, Form};
use halogen::json::Value;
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
            ..
        } = fields;
        form.components((
            name,
            login
                .helper_text(
                    "Your work address, which receives the link to verify it.",
                )
                .dehydrate_state_with(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                })
                .ends_with(["@example.com"])
                .unique_in(User::email),
            Checkbox::new(TeamRules::accepts_rules)
                .label("I've read the team's rules for handling customers' data")
                .accepted(),
            password,
            password_confirmation,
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
```

Your own values are in `account.data`. A form with mistakes shows all of them at once, also those of the password.

## Creating the user

The `register` method receives a `NewAccount` with the `name`, `login`, `password` and `data` of the form. Return the user you created. Laravel hashes the password when it saves the model.

Set the user's role here and not in the form, so that nobody can choose their own. If you can't accept someone, return `InvalidInput` with a message for a field, as the first sample does.

Your [access rule](index.md#panel-access) must let the user in. Don't ask for a verified address there, or a colleague who signs up can't reach the page that verifies it.

Each panel takes two attempts a minute from one network, and two for one login. A form with mistakes counts as an attempt too.

## Inviting someone

The registration page is open to anyone who finds its address, and your code decides who gets an account. It has no invitation links. To let in one particular person, [invite them](inviting-colleagues.md) instead: an admin creates the account, and the colleague gets an email and chooses a password.

You may use both in one panel. Colleagues with a work address sign up on their own, and an admin invites a freelancer who has another address.

An invited colleague has an account already, so the registration page refuses their address as taken. They choose their password through "Forgot password?" on the login page.

## Email verification

Anyone can type an address that isn't theirs. Use `email_verification` to keep a user out of the panel until they open a link sent to them:

```rs title="src/admin/mod.rs"
.password_reset()
.email_verification()
```

This works without a registration page too. A user you created yourself then has to verify their address after their first login.

Until then, every page of the panel leads to `/admin/verify-email`. There they may ask for another link, twice a minute. A JSON request gets a `403`.

Halogen sends the link from the queue, so [run a worker](../production/queues-and-files.md) and set up the mail of your application.

### Preparing the user

The panel needs to know who has verified their address. Derive `MustVerifyEmail` on your user model, which reads its `email_verified_at` field:

```rs title="src/models/user.rs"
use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}
```

The user also needs a [mail address](password-reset.md#telling-halogen-where-to-send-the-link), which the link goes to.

### Opening the link

The link opens a page of the panel, `/admin/verify-email/verify`. It saves the time in `email_verified_at` and brings the user back to the page they first asked for. If they aren't logged in, they log in first.

The link works for 60 minutes. It only works in this panel, for the user it was sent to, while they still have that address. Any other link leads back to `/admin/verify-email`, with a message that it doesn't work. A user may open six links a minute.

Laravel needs one page in your application to save the time. Halogen has one, so add it to your application with `auth.discover`:

```rs title="src/app.rs"
.with_auth(|auth, _| {
    auth.session::<model::Users<User>>();
    auth.discover("halogen");
})
```

If your application has a page of its own, marked with `#[laravel::auth::page(verify_email)]`, keep it and leave out `auth.discover`. The panel sends the user through your page.

To verify an address that a user changes later, see [email changes](profile.md#email-change).

## Testing registration

Send the form as a colleague would, then look at the user. This test checks that the account exists and that its address isn't verified yet:

```rs title="tests/registration.rs"
use app::models::User;
use laravel::testing::prelude::*;

fn with_sign_up() -> Application {
    app::testing::create_with(admin::panel())
}

#[laravel::test(app = with_sign_up)]
async fn a_colleague_signs_up_with_an_unverified_address(
    app: Application,
) -> laravel::Result<()> {
    app.post("/admin/register")
        .json(json!({
            "name": "Ana Lima",
            "email": "ana@example.com",
            "password": "correct horse battery staple",
            "password_confirmation": "correct horse battery staple",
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

Halogen dispatches `halogen::events::Registered` after a sign-up, beside Laravel's own `Registered` event. Listen for one of them to welcome a colleague or tell an admin.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Registration page | `registration` | Let people create an account. |
| Email verification | `email_verification` | Ask for a verified email address. |

The page uses these:

| Option | Method | Does |
|---|---|---|
| Page | `Registration` | Declare the page. |
| Extra fields | `Data` | Name the type that holds your fields. |
| Form | `form` | Arrange the fields. |
| Account | `register` | Create the user. |
| Way back | `Redirect::intended` | Return to the panel from a verification page of your own. |
