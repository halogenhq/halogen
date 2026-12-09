---
title: Write your own login page
description: Replace the panel's login and password reset pages with types of your own that lay out the form and check the request before the password.
type: how-to
related:
  - users-and-access/auth-pages
  - forms/layout
  - forms/content
  - production/security
  - testing/accounts
prerequisites:
  - users-and-access/auth-pages
filament: login
---

Put words above the login form, arrange its fields another way, or refuse a request before its password is checked, while the panel keeps its throttles and its answers.

![Shop's login page with a notice for the team above the email address and the password](/previews/users-and-access/custom-login.png)

Before you start: read [Login, password reset and email verification](auth-pages.md) for what the panel's own pages do.

## Lay out the login form

A login page is a type that implements `halogen::auth::Login`, and `Panel::login` makes it the panel's. Its `form` lays out a Halogen form from the panel's own fields. Shop's tells whoever arrives that the panel is for the team:

```rust,standalone_crate {title="src/admin/login.rs"}
# use app::*;
use halogen::Status;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Callout, Form};

use crate::models::User;

/// The panel's login page: the login form under a notice that the panel is for the team.
pub struct TeamLogin;

impl Login for TeamLogin {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
        form.components((Callout::new("For the shop's team")
            .description("Ask an admin for an account.")
            .status(Status::Info),))
            .components(fields)
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod login {
#     use halogen::auth::Login;
#     pub struct TeamLogin;
#     impl Login for TeamLogin {
#         type User = crate::models::User;
#         type Data = ();
#     }
# }
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).login::<login::TeamLogin>()
}
# fn main() {}
```

The form is a form of one column, with every field and [layout component](../forms/layout.md) a resource's form has. Without a `form`, the page shows the panel's fields alone.

## Place the panel's fields one by one

`LoginFields` holds the panel's three fields: `login`, `password` and `remember`. Each is a field builder that takes further options, so the page can place them apart and dress them:

```rust,standalone_crate {title="src/admin/login.rs"}
# use app::*;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Form, Section};

use crate::models::User;

pub struct TeamLogin;

impl Login for TeamLogin {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
        let LoginFields { login, password, remember } = fields;
        form.components((
            Section::new("Your account").schema((
                login.helper_text("The address your invitation went to."),
                password,
            )),
            remember,
        ))
    }
}
# fn main() {}
```

A form without the login and the password logs nobody in. The login the form validates is the one checked against the password and counted by the throttle, so an option that changes what the field writes, such as a `dehydrate_state` that lowercases the address, changes which login logs in.

## Check the request before the password

`authenticate` runs after the form validates and before the password is checked. An error refuses the login and counts as a failed attempt. An `InvalidInput` on a field shows beside that field. Since the password is still unchecked, the refusal tells nothing about the account. Shop's panel takes logins from the shop's own network alone:

```rust,standalone_crate {title="src/admin/login.rs"}
# use app::*;
use std::net::IpAddr;

use halogen::auth::Login;
use laravel::http::Request;
use laravel::validation::InvalidInput;

use crate::models::User;

/// The office's and the warehouse's addresses.
const SHOP_NETWORK: [IpAddr; 2] = [
    IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 10)),
    IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 20)),
];

pub struct TeamLogin;

impl Login for TeamLogin {
    type User = User;
    type Data = ();

    async fn authenticate(_data: (), request: &Request) -> laravel::Result<()> {
        if SHOP_NETWORK.contains(&request.ip()) {
            return Ok(());
        }
        Err(InvalidInput::new()
            .with("email", "Log in from the office or the warehouse.")
            .into())
    }
}
# fn main() {}
```

`request.ip()` is the client's address only once the application trusts its proxies, as [Security](../production/security.md) explains.

## Collect more than the panel's fields

`type Data` is what the form collects beyond the login, the password and **Remember me**: `()`, or a struct that derives `halogen::Input`, whose keys the page's own fields write, such as a captcha's token. The form validates them by their fields' rules, and `authenticate` receives them:

```rust,standalone_crate {title="src/admin/login.rs"}
# use app::*;
use halogen::Input;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Form, Hidden};
use laravel::http::Request;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// The token that the captcha's widget writes once the visitor passes it.
#[derive(Input, Serialize, Deserialize)]
pub struct Captcha {
    pub captcha_token: String,
}

pub struct TeamLogin;

impl Login for TeamLogin {
    type User = User;
    type Data = Captcha;

    fn form(form: Form<Captcha>, fields: LoginFields<Captcha>) -> Form<Captcha> {
        form.components(fields)
            .components((Hidden::new(Captcha::captcha_token).required(),))
    }

    async fn authenticate(captcha: Captcha, _request: &Request) -> laravel::Result<()> {
        verify_captcha(&captcha.captcha_token).await
    }
}

/// Asks the captcha's service whether the token passed.
async fn verify_captcha(_token: &str) -> laravel::Result<()> {
    Ok(())
}
# fn main() {}
```

The widget that writes the token is a [custom field](../extending/custom-components.md) of yours.

## Replace the password reset pages

`password_reset_pages::<Q, R>()` makes both password reset pages your own, as `login` does for the login. `password_reset()` is this call with the panel's own pages.

- `Q` implements `RequestPasswordReset`, whose `form` lays out `RequestPasswordResetFields`: the `login`. The page looks the login up as its field writes it, and answers every request that its `authenticate` lets through in the same words.
- `R` implements `ResetPassword`, whose `form` lays out `ResetPasswordFields`: the link's `login`, read-only, then `password` and `password_confirmation`. The page takes the login exactly as the link carries it, since the token was issued for that login.

Each has its own `Data` and `authenticate`, which run before any account is looked up and before the token is checked:

```rust,standalone_crate {title="src/admin/password_reset.rs"}
# use app::*;
use halogen::Panel;
use halogen::Status;
use halogen::auth::{
    RequestPasswordReset, RequestPasswordResetFields, ResetPassword, ResetPasswordFields,
};
use halogen::form::{Callout, Form};

use crate::models::User;
use crate::policies::AdminPolicy;

pub struct ForgotPassword;

impl RequestPasswordReset for ForgotPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: RequestPasswordResetFields<()>) -> Form<()> {
        form.components((Callout::new("Use your work address")
            .description("The link goes to the address you log in with.")
            .status(Status::Info),))
            .components(fields)
    }
}

pub struct NewPassword;

impl ResetPassword for NewPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
        let ResetPasswordFields { login, password, password_confirmation } = fields;
        form.components((
            login,
            password.helper_text("At least 12 characters."),
            password_confirmation,
        ))
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).password_reset_pages::<ForgotPassword, NewPassword>()
}
# fn main() {}
```

## Use a login page outside the panel

When the login belongs to your application, such as a single login page for several panels and your own pages, `without_login()` drops the panel's and sends guests to the handler marked `#[laravel::auth::page(login)]`. [Use your application's login page](auth-pages.md#use-your-applications-login-page) covers it.

## See also

- How-to: [Login, password reset and email verification](auth-pages.md)
- Reference: [`Callout`](../forms/content.md)
- Reference: [Security](../production/security.md)
- Testing: [Test account flows](../testing/accounts.md)
