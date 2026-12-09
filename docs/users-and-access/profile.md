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

Give every user of the panel a page where they look after their own account: their name and address, their password, their second factors and the AI clients they let in.

Before you start: the profile is a [schema page](../panels/schema-pages.md), so read how a schema page mounts and submits its form.

## Generate the profile

The generator writes the page in `src/admin/pages/profile.rs` and adds it to the panel:

```sh
cargo run -- make:halogen-page Profile --profile
```

Shop's profile edits the user's name and email address, and asks for the current password before the address changes:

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

`profile::<ProfilePage>()` registers it:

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

The page answers at its slug under the panel, `/admin/profile`, or under the current tenant in a panel with [tenants](../panels/tenancy.md), as `/admin/{tenant}/profile`. It leads the [user menu](../panels/user-menu.md) with its navigation label and icon, `Icon::CircleUser` unless the page sets another, and has no item in the sidebar. The panel checks it at boot as any page.

## What the form does

`mount` fills the form from the logged-in user, and `submit` writes it back, with that user as its first argument. To edit another user column, add it to `Profile`, the form and the update. For example, a store may keep a phone number or preferred language.

`TextInput::current_password` checks a filled password against the user's hash. Each check counts against the user's budget of 5 guesses a minute, which the password change below shares, so neither form can be used to guess the password.

A new address goes one of two ways:

- With [`email_change_verification()`](email-change.md), `request_email_change` mails the new address a link, and the address changes only once its owner opens it. Shop's profile works this way.
- To save without it, replace the call to `request_email_change` with an update of the address that clears `email_verified_at`, as the generator's page does. With [`email_verification()`](auth-pages.md#verify-email-addresses), the save sends the new address a link and leads the user to the prompt.

## Change the password

Below the profile's form, every profile has an **Update password** section that asks for the current password, the new one and its confirmation. It is a form of its own, so its errors and its reset leave the profile's fields alone, and it needs no code of yours.

The change goes to `PUT {panel}/password`. It checks the current password against the 5 guesses a minute it shares with `current_password`, the new one against the password rules, keeps the user logged in on this device and logs them out of their other sessions.

## Turn second factors on and off

When the panel has [multi-factor authentication](mfa.md), the profile shows a **Multi-factor authentication** section below the password, and the panel requires a profile at boot. It lists each provider the panel offers with its state:

- **Authenticator app**: set up by scanning a QR code and entering a code, then shown the recovery codes once; turned off, or the recovery codes replaced, with a current code or a recovery code.
- **Email code**: turned on with a code mailed to the user's address.
- **Passkey**: each passkey with its name, when it was added and when it was last used, and **Add a passkey**.

## Manage AI access

The profile is also where a user lets AI clients act for them. `AiAccess::new()` is a component that the profile's form places, and the generator includes it:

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

With a token store registered on the panel, it lists the user's personal access tokens, with their name, scopes, resources, when they were created and last used, and when they expire, and the clients connected through OAuth, each with **Revoke**. **New token** opens a modal:

- a name;
- the scopes as checkboxes, **Read** ticked and the others unticked, offering only the scopes that some resource the user reaches allows;
- the resources, all of them or a chosen set of those the user reaches;
- an expiry of 7, 30 or 90 days, at most `Mcp::max_token_lifetime(..)`, 90 days unless set. No token is made without one.

Creating a token asks for a recent [password confirmation](password-confirmation.md). The token then shows once, with a copy button and the panel's MCP address, and never again. An admin sees and revokes another user's tokens and clients from that user's View page, under the resource's `revoke_ai_access` [policy method](policies.md#ai-access). [Give AI clients access](../ai-and-apis/access.md) covers the tokens, the scopes and the clients.

## See also

- How-to: [Verify email changes](email-change.md)
- How-to: [Multi-factor authentication](mfa.md)
- How-to: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- How-to: [Give AI clients access](../ai-and-apis/access.md)
