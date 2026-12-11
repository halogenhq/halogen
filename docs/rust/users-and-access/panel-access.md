---
title: "Decide who may use a panel"
description: Admit users through a policy ability and test that direct panel requests enforce the same rule.
type: how-to
related:
  - users-and-access/policies
  - concepts/authorization
  - deployment/doctor
  - panels/multiple-panels
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: canAccessPanel
---

Restrict the panel to the store team before granting access to individual resources. Configure the session guard's user model as described in [installation](../getting-started/installation.md).

## Declare the admission ability

A policy method takes the authenticated user without a record:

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

Register it as the required argument to `Panel::new`:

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

The panel checks this ability during password login and on protected authenticated requests. Missing accounts, wrong passwords and denied admission receive the same credential error at login. A signed-in user denied on a protected request receives `403`.

## Return a reason for denial

Use `Access` when a direct refusal needs a message:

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

Methods can return `bool`, `Access`, or a framework result of either, synchronously or asynchronously. Resource, field and action checks still run after panel admission; admission doesn't allow every operation.

## Keep development admission explicit

Use environment-aware rules when a local panel needs broader access:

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

`any_user` admits every authenticated account:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, any_user};

use crate::models::User;

pub fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
}
# fn main() {}
```

Outside local development, `halogen:doctor` flags this opt-out:

```text
The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`.
```

Choose an explicit application policy before deployment. The doctor cannot infer a role restriction from a callback that always returns true.

## Test direct requests

Test an admitted role against a real resource endpoint:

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

Also test a user outside the entry rule. Removing an item from navigation is insufficient: a request to its URL still needs the admission check. Keep unverified accounts admitted when email verification must lead them to its prompt; use the dedicated gate to restrict pages until verification.


## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Reference: [Policy methods](policies.md)
- Testing: [Test authorization](../testing/authorization.md)
