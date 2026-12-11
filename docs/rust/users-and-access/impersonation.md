---
title: "Impersonate users"
description: Authorize staff support sessions, show the acting identity and restore the original user when impersonation ends.
type: how-to
related:
  - actions/built-in-actions
  - users-and-access/policies
  - resources/activity-log
  - testing/accounts
prerequisites:
  - resources/create-a-resource
filament: Impersonate plugin
---

Let an authorized support user inspect the panel through another user's access. Start with [panel admission](panel-access.md) and a resource over the panel's user model.

## Declare who can act and be a target

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use halogen::auth::HasImpersonation;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    laravel::Enum,
)]
pub enum Role {
    Admin,
    Staff,
}
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: Role,
}
impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

/// Admins see the panel as one of the staff sees it, and nobody acts as an admin.
impl HasImpersonation for User {
    fn can_impersonate(&self) -> bool {
        self.is_admin()
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}
# fn main() {}
```

`can_impersonate` defaults to false. `can_be_impersonated` defaults to the inverse, protecting users allowed to impersonate others. `find_for_impersonation` reloads either account by its authentication key.

## Enable the action and feature

Call `.impersonation()` on the panel, then add `ImpersonateAction` to the user resource:

```rust,standalone_crate {title="src/admin/resources/team.rs"}
# use app::*;
use halogen::action::{Actions, EditAction, ImpersonateAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::{Access, policy};

use crate::models::User;

/// The team's list, which only admins manage.
pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin manages the team."),
        }
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(user: &User, _member: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, member: &User) -> bool {
        user.is_admin() && user.id != member.id
    }
}

#[halogen::resource(
    model = User,
    policy = TeamPolicy,
    slug = "team",
    record_title_attribute = User::name
)]
impl TeamResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name)
                .description(User::email)
                .searchable(),
            TextColumn::new(User::role).badge(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<ImpersonateAction>()
    }
}
use halogen::Panel;
use halogen_react::React;

use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .impersonation()
        .resource::<TeamResource>()
}
# fn main() {}
```

Starting checks the actor, target rule and target panel admission. The start endpoint reloads the target through the user-model contract. An action without the panel feature fails boot:

```text
the `team` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

The signed starting link is short-lived. The guard switches to the target and retains the original user's key in the session. Nested impersonation and impersonating yourself are refused.

## Keep the acting session visible

Every page shows an impersonation banner with **Stop impersonating**. Requests use the target's policies and record scopes. Stopping reloads and restores the original user and clears the impersonation key.

The target's MFA challenge counts as passed because the actor passed their own. Password confirmation remains user-specific, so the actor's recent confirmation doesn't grant the target one. Logout ends the acting session rather than leaving an unseen privileged login.

Starting and stopping dispatch `ImpersonationStarted` and `ImpersonationStopped`. Audit the actor and target together when reviewing work done during these sessions.

## Test restoration and denied targets

```rust,no_run,test_harness {title="tests/impersonation.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::events::ImpersonationStopped;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_stops_acting_as_a_colleague(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let (olivia, sam) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&sam)
        .impersonated_by(&olivia)
        .await
        .assert_ok();

    app.delete("/admin/impersonation")
        .acting_as(&sam)
        .impersonated_by(&olivia)
        .await
        .assert_redirect_to("/admin")
        .assert_not_impersonating();
    assert_security_event::<ImpersonationStopped>(&events, |event| {
        event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
    });
    Ok(())
}
```

Assert that the target's restricted operations stay restricted, a denied target cannot be entered, and stopping restores the original identity. Use the real domain resource so the test covers the access users rely on.


## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- How-to: [Require identity confirmation](password-confirmation.md)
- Reference: [Security events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
