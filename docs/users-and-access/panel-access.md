---
title: Decide who may use a panel
description: Give a panel the policy method that decides which logged-in users may open it, and keep any_user out of production.
type: how-to
related:
  - users-and-access/policies
  - core-concepts/authorization
  - production/doctor
  - panels/multiple-panels
  - testing/authorization
prerequisites:
  - core-concepts/authorization
filament: canAccessPanel
---

Choose which of your application's users may open a panel, before any resource's policy is asked anything.

Before you start: read [Authorization](../core-concepts/authorization.md) for how the panel's rule and the resources' policies fit together.

## Write the access rule

`Panel::new` takes the rule as a policy method that reads the user and no record. Shop's panel is for its team, and a member of the team uses it once they have verified their email address:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::User;

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// The team, once they have verified their address.
    pub fn view_panel(user: &User) -> bool {
        user.email_verified_at.is_some()
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
# fn main() {}
```

The rule is a Laravel for Rust ability: it returns `bool` or `Access`, or a `laravel::Result` of either, and may be `async`. It runs:

- **at the login**, after the password passes. A user whom the rule refuses gets the same answer as a wrong password, "These credentials do not match our records.", so the login page never tells who has an account. The [social login](social-login.md) runs it after the provider, and a user who [signs up](registration.md) meets it at their first page.
- **on every request of a logged-in user**, once per request. A user whose access you withdraw is out at their next click, with a `403`, which dispatches [`AuthorizationDenied`](../reference/events.md).

Every page of the panel is behind it. Guests go to the login page, unless the panel opens some lists to them with [guest access](guest-access.md).

A rule that requires a verified address also blocks the panel’s verification prompt. If users verify from the panel, admit their role in this rule and use [`email_verification()`](auth-pages.md#verify-email-addresses) to restrict unverified accounts.

## Refuse with a reason

Return `Access` to say why: a logged-in user whom it refuses gets a `403` that carries the message.

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> Access {
        match user.email_verified_at {
            Some(_) => Access::allow(),
            None => Access::deny("Verify your email address to use the panel."),
        }
    }
}
# fn main() {}
```

The login still answers a refused user as it answers a wrong password: the message shows only to someone who is already in.

## Start from what the installer writes

`halogen:install` writes `src/policies/admin.rs` with a `view_panel` that admits users with a verified email address only while `APP_ENV` is `local` or `testing`:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(
            laravel::config().app.env,
            Environment::Local | Environment::Testing
        ) && user.email_verified_at.is_some()
    }
}
# fn main() {}
```

You can log in and run your tests at once, and a deployment stays closed until you write a rule of your own. A user model without `email_verified_at` gets the same rule without the address check.

## Let everyone in while you develop

`halogen::any_user` lets in every user who can log in:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, any_user};

use crate::models::User;

pub fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
}
# fn main() {}
```

It is for development alone. With [registration](registration.md) on, it admits anyone who signs up. [`halogen:doctor`](../production/doctor.md) reports it whenever `APP_ENV` is anything but `local` or `testing`:

```text
The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`.
```

## Give each panel its own rule

An application with [several panels](../panels/multiple-panels.md) gives each its own rule, since each has its own `Panel::new`. A user whom one panel refuses can still use another. In a panel with [tenants](../panels/tenancy.md), the membership of the tenant in the URL is checked after the rule, on every request under the tenant.

## Test the rule

Send a request to the panel as each kind of user. Shop lets its whole team in, so a member of the staff opens the orders:

```rust,no_run,test_harness {title="tests/access.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_whole_team_opens_the_panel(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_ok();
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

[Test authorization](../testing/authorization.md) covers refusals and the resources' policies.

## See also

- Reference: [Policy methods](policies.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Open pages to guests](guest-access.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
