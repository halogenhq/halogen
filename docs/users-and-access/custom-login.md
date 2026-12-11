---
title: Write your own login page
description: Customize authentication forms and validate extra input before the panel checks credentials or reset tokens.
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

Customize account forms and validate extra input before the panel checks credentials or reset tokens.

Before you start: read [Login, password reset and email verification](auth-pages.md) for the built-in flows and their limits.

## Lay out the login form

Implement `halogen::auth::Login` to build a login form. This page places a notice above the supplied fields:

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

Register the type with `Panel::login`:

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

The form starts with one column and accepts resource-form fields and [layout components](../forms/layout.md). The default `form` implementation displays the supplied fields without additional components. The panel handles credentials, admission and throttling.

## Place the panel's fields one by one

Destructure `LoginFields` to arrange `login`, `password` and `remember` separately. Each accepts its builder's field options:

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
        let LoginFields {
            login,
            password,
            remember,
        } = fields;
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

Keep the login and password fields: a form without them cannot authenticate. The panel checks the login value after field dehydration and uses it for the login throttle. A `dehydrate_state_using` that lowercases an address therefore also changes the value used for authentication.

## Check the request before the password

Override `authenticate` to reject requests after form validation and before credential checking. This example restricts login to the shop's network addresses:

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

An error refuses login and counts as a failed attempt. `InvalidInput` errors appear beside their fields. The password is unchecked at this point, so the hook cannot establish that the credentials are valid. Configure trusted proxies before relying on `request.ip()` behind a proxy; [Security](../production/security.md) covers this setup.

## Collect more than the panel's fields

Set `type Data` to `()` for no additional input, or to a struct deriving `halogen::Input`. The form validates its fields before passing that data to `authenticate`. This form requires an acknowledgement:

```rust,standalone_crate {title="src/admin/login.rs"}
# use app::*;
use halogen::Input;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Checkbox, Form};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Input, Serialize, Deserialize)]
pub struct TeamAccount {
    pub acknowledges_team_account: bool,
}

pub struct TeamLogin;

impl Login for TeamLogin {
    type User = User;
    type Data = TeamAccount;

    fn form(
        form: Form<TeamAccount>,
        fields: LoginFields<TeamAccount>,
    ) -> Form<TeamAccount> {
        form.components(fields).components((Checkbox::new(
            TeamAccount::acknowledges_team_account,
        )
        .label("I am using my own team account")
        .accepted(),))
    }
}
# fn main() {}
```

The acknowledgement does not replace the password or panel admission checks.

## Replace the password reset pages

Use `password_reset_pages::<Q, R>()` to provide both reset page types:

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
        let ResetPasswordFields {
            login,
            password,
            password_confirmation,
        } = fields;
        form.components((
            login,
            password.helper_text("Choose a strong password."),
            password_confirmation,
        ))
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .password_reset_pages::<ForgotPassword, NewPassword>()
}
# fn main() {}
```

`Q` implements `RequestPasswordReset`. Its `RequestPasswordResetFields` contains `login`; the panel looks up that field's dehydrated value. Requests accepted by its hook receive the same response regardless of whether an account matches.

`R` implements `ResetPassword`. Its `ResetPasswordFields` contains read-only `login`, `password` and `password_confirmation`. The login is taken unchanged from the reset link because the token belongs to that value.

Each trait has its own `Data`, `form` and `authenticate`. Submission validates the form and calls the hook before account lookup or token checking. Opening a reset link checks its token and panel admission to select the form or expired-link screen; that GET request does not call `ResetPassword::authenticate`.

`password_reset()` uses the panel's default implementations of these two traits.

## Use a login page outside the panel

For an application login shared by several panels, use `without_login()` and mark the application handler with `#[laravel::auth::page(login)]`. [Use your application's login page](auth-pages.md#use-your-applications-login-page) explains the redirect behavior.

## See also

- Reference: [`Callout`](../forms/content.md)
- Reference: [Security](../production/security.md)
- Testing: [Test account flows](../testing/accounts.md)
