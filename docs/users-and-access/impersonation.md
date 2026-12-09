---
title: Impersonate users
description: Let admins see the panel exactly as another user sees it, with a banner to stop, under rules on the user model and events that name both users.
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

Let an admin act as one of the staff, to see the order list or the button that a colleague can't find, until they stop.

![The orders list as Sam Rivera sees it, under a banner: You're acting as Sam Rivera, with Stop impersonating](/previews/users-and-access/impersonation.png)

Before you start: impersonation runs from a resource whose model is the panel's user, such as a team list.

## Say who may act as whom

The user model implements `HasImpersonation`. In Shop, admins act as anyone who isn't an admin:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
# use laravel::auth::{Authenticatable, RememberToken};
# use laravel::hash::PasswordHash;
# use laravel::model::model;
# #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, laravel::Enum)]
# pub enum Role { Admin, Staff }
# #[model]
# #[derive(Authenticatable)]
# pub struct User {
#     pub id: i64,
#     pub email: String,
#     #[serde(skip)]
#     pub password: PasswordHash,
#     #[serde(skip)]
#     pub remember_token: Option<RememberToken>,
#     pub role: Role,
# }
# impl User {
#     pub fn is_admin(&self) -> bool {
#         self.role == Role::Admin
#     }
# }
use halogen::auth::HasImpersonation;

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

| Method | Default | Says |
|---|---|---|
| `can_impersonate()` | `false` | Whether the user may act as others |
| `can_be_impersonated()` | `!self.can_impersonate()` | Whether others may act as the user, so an admin is never impersonated unless you say so |
| `find_for_impersonation(id)` | required | The user read again from the database, as the impersonation starts and as it stops |

## Add the action to the team's list

`impersonation()` turns it on, and `ImpersonateAction` starts it from the rows or the View page of a resource whose model is the panel's user:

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

    pub fn create(user: &User) -> bool {
        user.is_admin()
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
            TextColumn::new(User::name).description(User::email).searchable(),
            TextColumn::new(User::role).badge(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<ImpersonateAction>()
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).impersonation()
}
# fn main() {}
```

The action shows to a user whom `can_impersonate` allows, on a record that `can_be_impersonated` allows and that the panel's [access rule](panel-access.md) lets in, and never on the user's own record. Its icon is `Icon::VenetianMask`.

A resource that lists `ImpersonateAction` in a panel without `impersonation()` fails the boot, naming the resource:

```text
the `team` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

## What happens when an admin impersonates

1. The run leads the browser to a signed link of the panel, which works for a minute, for the admin who ran it. It checks the action's rules again, and that the admin isn't impersonating already. An admin starts at most 6 impersonations a minute.
2. The session keeps the admin's key alone, and the guard logs the other user in. Their second factor counts as passed, since the admin passed their own to get there.
3. The panel's home opens as the other user sees it, and every page shows a banner: "You're acting as Sam Rivera." with **Stop impersonating**.
4. **Stop impersonating** sends `DELETE {panel}/impersonation`, which logs the admin back in, forgets the key, and leads home with "You're back in your own account."

In a panel with [tenants](../panels/tenancy.md), both lead to the home of the default tenant of the user who is then logged in.

While impersonating, the admin is the other user to every policy, query and action: they see what that user sees and can do what that user can do, and nothing more. A [password confirmation](password-confirmation.md) belongs to its user, so the admin brings none along.

## Record who acted as whom

Starting dispatches `ImpersonationStarted`, logged at `warn`, and stopping dispatches `ImpersonationStopped`. Both carry the admin's key as `actor` and the other user's as `impersonated`, so the [activity log](../realtime-and-collaboration/activity-log.md) and your listeners can tell an admin's work as Sam from Sam's own.

The writes made while impersonating record the logged-in user, the impersonated one. Pair them with the two events to trace them back to the admin.

## Test it

`impersonated_by` sends a request whose session acts as another user, and `AssertsImpersonation` reads the response:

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
    let (olivia, sam) = (User::factory().create().await?, User::factory().staff().create().await?);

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

`response.impersonation_url()` reads the signed link a run of `ImpersonateAction` leads to, and `assert_impersonated_by(&admin)` checks the session after it.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- Reference: [Policy methods](policies.md)
- How-to: [Keep an activity log](../realtime-and-collaboration/activity-log.md)
- Testing: [Test account flows](../testing/accounts.md)
