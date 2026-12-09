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

Restrict a panel to the users your application admits, before its resource policies run.

Before you start: read [Authorization](../core-concepts/authorization.md) for the checks that protect a panel and its records.

## Write the access rule

Define a policy method that takes the panel user without a record. Shop admits both team roles:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::{Role, User};

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Staff)
    }
}
# fn main() {}
```

Pass the method to `Panel::new`:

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

The ability may be synchronous or asynchronous. It returns `bool`, `Access`, or a `laravel::Result` of either.

At password login, the panel checks admission after validating the password. Denial produces the same message as invalid credentials: "These credentials do not match our records." [Social login](social-login.md) checks admission after resolving the provider profile. [Registration](registration.md) creates and logs in the account; admission runs on its first protected page.

Protected requests check admission once per request. A refusal returns `403` and dispatches [`AuthorizationDenied`](../reference/events.md). Changing a user's role therefore affects their next request. Guest login, reset and registration pages remain accessible without admission. Other pages redirect guests to login unless [guest access](guest-access.md) permits the read.

Keep email verification out of the admission rule when users need the panel's verification prompt. Admit their role here and require a verified address with [`email_verification()`](auth-pages.md#verify-email-addresses).

## Refuse with a reason

Return `Access` when a logged-in user needs an explanation. This rule admits admins alone:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin may use this panel.")
        }
    }
}
# fn main() {}
```

The denial reason appears on a protected request. Password login keeps its uniform credential error.

## Replace the generated rule

`halogen:install` generates `src/policies/admin.rs` with this rule for a user model that has `email_verified_at`:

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

It admits verified users in `local` and `testing` environments. In other environments it denies everyone until you supply the application's rule. For a model without `email_verified_at`, the generated rule checks only the environment.

## Admit every user during development

Use `halogen::any_user` when every authenticated account should enter during development:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, any_user};

use crate::models::User;

pub fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
}
# fn main() {}
```

With registration enabled, this also admits anyone who signs up. Outside `local` and `testing`, [`halogen:doctor`](../production/doctor.md) reports:

```text
The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`.
```

## Give each panel its own rule

Each of [several panels](../panels/multiple-panels.md) has its own `Panel::new` and admission rule. Denial by one leaves the others' rules independent. In a panel with [tenants](../panels/tenancy.md), requests under a tenant check tenant membership after panel admission.

## Test admission

Request a protected resource as each role and as a guest. This test checks that Shop's staff can open orders and guests are sent to login:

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

[Test authorization](../testing/authorization.md) covers denied requests and resource policies.

## See also

- Reference: [Policy methods](policies.md)
- How-to: [Open pages to guests](guest-access.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
