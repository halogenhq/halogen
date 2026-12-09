---
title: Impersonate users
description: Let authorized users act as colleagues, with a visible banner, a stop action and security events.
type: how-to
related:
  - actions/built-in-actions
  - users-and-access/policies
  - realtime-and-collaboration/activity-log
  - testing/accounts
prerequisites:
  - resources/create-a-resource
filament: Impersonate plugin
---

Let authorized colleagues use the panel as another user to investigate their access and view of the application.

Before you start: create a resource whose model is the panel user, such as a team list.

## Define who may impersonate whom

Implement `HasImpersonation` on the user model. This implementation lets admins impersonate staff:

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

| Method | Default | Purpose |
|---|---|---|
| `can_impersonate()` | `false` | Allows the user to start impersonation |
| `can_be_impersonated()` | `!self.can_impersonate()` | Allows the user to be a target |
| `find_for_impersonation(id)` | Required | Retrieves the account when starting or stopping |

The default target rule protects anyone allowed to impersonate others. Override it if your application's target rule differs.

## Add the action to the team resource

Enable `Panel::impersonation()` and register `ImpersonateAction` on a user resource:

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

This resource edits existing team accounts and disables creation through its policy. The impersonation action appears in rows or on the View page when the acting user may impersonate, the target may be impersonated and the [panel access rule](panel-access.md) admits the target. It never appears on the acting user's own record. Its icon is `Icon::VenetianMask`.

A resource offering this action requires panel impersonation to pass boot checks:

```text
the `team` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

## Start and stop impersonation

Running the action opens a signed link valid for one minute. The handler repeats the eligibility and admission checks and refuses nested impersonation. Starts are limited to 6 a minute per acting user and per IP.

The guard logs in the target account and the session retains the original user's key. The target's second-factor challenge counts as passed because the impersonator has passed their own. The panel home opens with a banner identifying the account: "You're acting as Sam Rivera."

**Stop impersonating** sends `DELETE {panel}/impersonation`, restores the original account, clears impersonation state and returns home with "You're back in your own account." With [tenants](../panels/tenancy.md), starting and stopping lead to the default tenant home of the resulting account.

Every policy, query and action receives the impersonated user. Writes therefore use that user's permissions. A [password confirmation](password-confirmation.md) remains tied to its user and does not transfer from the impersonator.

## Trace the acting accounts

`ImpersonationStarted` logs at `warn`; `ImpersonationStopped` records restoration of the original account. Both name the impersonator as `actor` and the target as `impersonated`.

Writes during impersonation identify the logged-in target account. Use the start and stop events with the [activity log](../realtime-and-collaboration/activity-log.md) to relate those writes to the impersonator.

## Test restoration

Enable impersonation in the test panel. `impersonated_by` supplies a session acting as another user, and `AssertsImpersonation` checks its state:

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

To test the start action, `response.impersonation_url()` reads its signed redirect URL. After following it, `assert_impersonated_by(&admin)` checks the session.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- Reference: [Policy methods](policies.md)
- How-to: [Keep an activity log](../realtime-and-collaboration/activity-log.md)
- Testing: [Test account flows](../testing/accounts.md)
