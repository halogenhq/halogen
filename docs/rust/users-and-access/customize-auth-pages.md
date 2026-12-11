---
title: "Customize account forms"
description: Arrange the supplied account fields and validate extra typed input before credential or reset-token checks.
type: how-to
related:
  - users-and-access/login
  - layouts/compose
  - layouts/content
  - concepts/security
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: login
---

Customize account forms while retaining the panel's credential checks and throttling. Read [login](login.md) and [password recovery](password-reset.md) before replacing their form types.

## Lay out the login form

Implement `Login` to place a notice above the supplied fields:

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

Register it on the panel:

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

The default form has one column and accepts ordinary form layouts. Supplying a form doesn't replace credential handling, panel admission or the failure budgets.

## Arrange the supplied fields

Destructure `LoginFields` to place login, password and remember-me separately:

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

Keep the login and password fields in the form. The login's dehydrated value is used for both authentication and its throttle key, so normalization also affects account lookup.

## Check the request before credentials

`authenticate` runs after field validation and before checking the password:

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

Return `InvalidInput` to attach a refusal to a field. A refused hook counts as a failed login. The hook hasn't verified credentials; don't use it to perform work requiring an authenticated identity. Trusted proxy configuration is required before relying on the client IP.

## Collect extra input

Set `Data` to a struct deriving `Input` rather than `()`:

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

Its fields validate with the supplied account fields. The acknowledgement in this example adds a requirement; password and admission checks still apply afterward.

## Replace the password reset pages

Register both page types together:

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

`RequestPasswordResetFields` supplies `login`. `ResetPasswordFields` supplies the unchanged login from the link, password and confirmation. Each page declares `Data`, `form` and an optional `authenticate` hook.

Submission calls the hook after form validation and before token checking. Opening a reset link checks token validity and admission to select the form or expired-link page; that GET doesn't call the submit hook. The request-link response remains uniform for accepted requests regardless of account lookup.

## Delegate login to the application

Use `without_login()` for a shared application login marked `#[laravel::auth::page(login)]`. Keep intended redirects so the authenticated user returns to the selected panel. A panel's social-provider buttons require its own login page.


## See also

- Explanation: [Users and access](index.md)
- Reference: [Content components](../layouts/content.md)
- Testing: [Test account flows](../testing/accounts.md)
