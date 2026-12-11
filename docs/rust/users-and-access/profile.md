---
title: "Provide a profile and account page"
description: Provide a typed profile form with password updates, second-factor management and optional client-access controls.
type: how-to
related:
  - users-and-access/email-change
  - users-and-access/mfa
  - pages/schema-pages
  - integrations/access
  - panels/user-menu
prerequisites:
  - pages/schema-pages
filament: profile
---

Give each user one account page for details, password changes and enrolled factors. Read [schema pages](../pages/schema-pages.md) before implementing its mount and submit handlers.

## Generate the account page

```sh
cargo run -- make:halogen-page Profile --profile
```

Shop's profile collects account details and requests verification when the email changes:

```rust,standalone_crate {title="src/admin/pages/profile.rs"}
# use app::*;
use halogen::form::{AiAccess, Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile edits of the logged-in member of the team.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
}

#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
impl ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email)
                .email()
                .required()
                .max_length(255),
            TextInput::new(Profile::current_password)
                .label("Current password")
                .password()
                .current_password()
                .hint("Needed to change your email address."),
            AiAccess::new(),
        ))
    }

    fn mount(user: &User) -> laravel::Result<Profile> {
        Ok(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
        })
    }

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        if profile.email != user.email {
            let input = Map::from_iter([
                (
                    "current_password".to_owned(),
                    Value::from(profile.current_password),
                ),
                ("email".to_owned(), Value::from(profile.email.as_str())),
            ]);
            Rules::new()
                .field("current_password", [Rule::required()])
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
            halogen::auth::request_email_change(user, &profile.email).await?;
        }

        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::success("Profile saved."))
    }
}
# fn main() {}
```

Register the profile and email-change flow:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::admin::pages::ProfilePage;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .email_change_verification()
        .profile::<ProfilePage>()
}
# fn main() {}
```

`profile::<ProfilePage>()` places the page in the user menu rather than the sidebar. Its URL is `/admin/profile`, or under the selected tenant. The default menu icon is `CircleUser`; the page's label and icon may override it.

## Save details through typed input

`mount` reads the authenticated user; `submit` receives that user and validated input. Add any extra attribute to the data type, form, mount and update together.

`current_password()` validates a supplied password with the shared five-checks-per-minute user budget. Require a value explicitly when the email changes. `request_email_change` leaves the original address stored until verification completes.

A directly saved replacement address must clear verification. With the verified-address gate enabled, the panel sends the user back to its prompt. Choose [verified email changes](email-change.md) when the original address needs a way to reverse the change.

## Update the password

The profile includes a separate **Update password** section. It posts to `PUT {panel}/password`, checks the current password and validates the replacement and confirmation. A successful change invalidates other sessions while keeping the active device logged in. This section's state and errors are separate from the profile form.

## Manage second factors

The MFA section lists configured providers and enrollment state. Authenticator setup requires a confirming code and displays recovery codes once. Email setup requires a mailed code. Passkey controls add, name and remove registered authenticators.

A panel offering MFA requires a profile at boot. [Configure multi-factor authentication](mfa.md) covers storage, enrollment requirements and challenge limits.

## Manage AI access

Place `AiAccess` among profile components:

```rust,standalone_crate {title="src/admin/pages/profile.rs"}
# use app::*;
# use app::admin::pages::Profile;
use halogen::form::AiAccess;
use halogen::form::{Form, TextInput};

fn components(form: Form<Profile>) -> Form<Profile> {
    form.components((
        TextInput::new(Profile::name).required().max_length(255),
        TextInput::new(Profile::email)
            .email()
            .required()
            .max_length(255),
        AiAccess::new(),
    ))
}
# fn main() {}
```

A registered token store supplies personal tokens; the OAuth store supplies connected clients. Tokens show creation, last-use and expiry information and a revocation control. Creation requires recent identity confirmation and displays the token once.

The dialog restricts grants to resources and scopes the user may access. Expiry is required, with 7, 30 or 90 day choices bounded by `Mcp::max_token_lifetime`; the default maximum is 90 days. A grant narrows user access and cannot expand it.

On another user's record, `revoke_ai_access` controls viewing and revocation. Keep storage secrets out of serialized profile values.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Give clients access](../integrations/access.md)
- Testing: [Test account flows](../testing/accounts.md)
