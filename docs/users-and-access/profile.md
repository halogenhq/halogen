---
title: Profile and account page
description: Give users a profile to edit account details, change passwords and manage second factors and AI access.
type: how-to
related:
  - users-and-access/email-change
  - users-and-access/mfa
  - panels/schema-pages
  - ai-and-apis/access
  - panels/user-menu
prerequisites:
  - panels/schema-pages
filament: profile
---

Give panel users an account page for their details, password, second factors and AI access.

Before you start: read [Build a page from fields, tables and widgets](../panels/schema-pages.md) for mounting and submitting a schema page's form.

## Generate the profile

Generate a profile page and its panel registration:

```sh
cargo run -- make:halogen-page Profile --profile
```

The command writes `src/admin/pages/profile.rs`. Shop's profile edits name and email and requires the current password to request an email change:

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

Register the page with `profile::<ProfilePage>()`. This form uses email change verification, so enable that too:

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

The profile is `/admin/profile`, or `/admin/{tenant}/profile` with [tenants](../panels/tenancy.md). Its item leads the [user menu](../panels/user-menu.md), using the page's navigation label and `Icon::CircleUser` unless overridden. It has no sidebar item and undergoes the same boot checks as other schema pages.

## Save account details

`mount` initializes the form from the authenticated user. `submit` receives that user and the validated input. To edit another account column, add it to the input, form, mount result and update.

`TextInput::current_password` checks a supplied password against the user's stored hash. Each check uses the same budget as the built-in password update, with 5 checks a minute per user. The submit method separately requires a value when the address changes.

With [email change verification](email-change.md), `request_email_change` leaves the stored address intact until the replacement is verified. To save the address directly instead, update it and clear `email_verified_at`, as the generated profile does. If [`email_verification()`](auth-pages.md#verify-email-addresses) is enabled, that save directs the user to the verification prompt and sends a link.

## Change the password

Every profile includes an **Update password** section below its form. It asks for the current password, a replacement and confirmation. Its state and errors are separate from the profile form.

The section submits to `PUT {panel}/password`. It checks the current password against the shared budget, validates the replacement against password rules, and invalidates other sessions while keeping this device logged in.

## Manage second factors

A panel offering [multi-factor authentication](mfa.md) must have a profile. Below the password section, **Multi-factor authentication** shows each configured provider and whether it is enabled:

- **Authenticator app** guides the user through scanning a QR code and confirming a code. Recovery codes appear once. Disabling the factor or replacing recovery codes requires an authenticator or recovery code.
- **Email code** requires a mailed code to enable the factor.
- **Passkey** lists names, creation dates and last-use dates, with **Add a passkey** and removal controls.

## Manage AI access

Place `AiAccess::new()` in the profile's components to show personal tokens and connected AI clients. The profile generator includes it:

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

A token store registered on the panel supplies the personal token list. An OAuth server supplies connected clients. Each item shows its grant and a **Revoke** control; token items also show creation, last-use and expiry dates.

The token creation dialog collects a name, scopes and resources. **Read** is selected initially. The choices are limited to scopes and resources the user can access. Expiry choices are 7, 30 or 90 days, bounded by `Mcp::max_token_lifetime(..)`, whose default is 90 days. An expiry is required.

Creation requires a recent [password confirmation](password-confirmation.md). The token is shown once with a copy button and the panel's MCP address. On another user's View page, the resource's `revoke_ai_access` [policy method](policies.md#ai-access) controls viewing and revocation. [Give AI clients access](../ai-and-apis/access.md) covers grants and stores.

## See also

- How-to: [Verify email changes](email-change.md)
- How-to: [Multi-factor authentication](mfa.md)
- How-to: [Give AI clients access](../ai-and-apis/access.md)
