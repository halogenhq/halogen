# Impersonation

Let an admin open the panel as a colleague, and return to their own account when they are done.

## Introduction

A colleague says that a button is missing. Instead of asking for a screenshot, an admin may open the panel as that colleague and look for themselves.

Impersonation is off by default. You turn it on using the panel's `impersonation` method:

```rs title="src/admin/mod.rs"
.impersonation()
.resource::<TeamResource>()
```

You also need to say who may do it, and to add a button to your list of users. The next two sections show how.

## Choosing who may impersonate

You decide this on your user model, by implementing `HasImpersonation`. In this example, only the admins may act as someone else:

```rs title="src/models/user.rs"
use halogen::accounts::HasImpersonation;

impl HasImpersonation for User {
    fn can_impersonate(&self) -> bool {
        self.role == Role::Admin
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}
```

Nobody may impersonate until you write `can_impersonate`. You also have to write `find_for_impersonation`, which loads a user by their ID.

### Protecting some users

By default, nobody may act as a user who may impersonate others. This means that an admin can't act as another admin.

You may choose the users yourself with a `can_be_impersonated` method. In this example, only the staff may be impersonated, whatever roles you add later:

```rs title="src/models/user.rs"
use halogen::accounts::HasImpersonation;

impl HasImpersonation for User {
    fn can_impersonate(&self) -> bool {
        self.role == Role::Admin
    }

    fn can_be_impersonated(&self) -> bool {
        self.role == Role::Staff
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}
```

Three rules always apply:

- The colleague must be allowed to [open the panel](index.md#panel-access).
- A user can't act as themselves.
- Nobody may start a second impersonation during the first.

## Adding the button

Add the `ImpersonateAction` to the resource of your panel's users, beside its other actions:

```rs title="src/admin/resources/team.rs" preview="A team list with a mask button in each row, which logs in as that member."
use halogen::action::{Actions, EditAction, ImpersonateAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::User;

/// Admins look after the team, whose members join and leave elsewhere.
pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(user: &User, _member: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(_user: &User, _member: &User) -> bool {
        false
    }
}

#[halogen::resource(
    model = User,
    policy = TeamPolicy,
    slug = "team",
    record_title_attribute = User::name
)]
impl halogen::ResourceHooks for TeamResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components([TextInput::new(User::name).required().max_length(255)])
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name).searchable(),
            TextColumn::new(User::email),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<ImpersonateAction>()
    }
}
```

The action only works on this resource, as it needs a user of the panel. The panel fails to boot if impersonation is off.

A click opens the panel as the colleague, through a signed link. The link works for one minute, and only for the admin who pressed the button. Halogen checks every rule again as it opens. Each admin may open six of these links per minute, and so may all the admins on one network together.

## Working as a colleague

While an admin acts as a colleague, a banner on every page says **Acting as Sam Rivera**. The panel shows what the colleague sees: their policies, their records and their menu.

The admin isn't asked for the colleague's [second factor](multi-factor-authentication.md) in the panel where they started. An action that [asks who the user is](profile.md) still asks for the colleague's second factor, or for their password if they have none, so the admin can't run it. The admin also can't see or log out the colleague's [devices](profile.md#devices), delete the colleague's account, [allow an app](../ai-and-api/oauth.md) or use the [assistant](../ai-and-api/index.md).

To go back, the admin presses **Return to your account** in the banner, which leads back to the panel where they started. Logging out instead ends the whole session.

Halogen also checks the admin's own account on every request. If their password changes, or they may no longer impersonate or open the panel where they started, the session ends. This also applies while they work in another panel.

## Keeping a record

Halogen dispatches an `ImpersonationStarted` event and an `ImpersonationStopped` event. Both hold the ID of the admin as `actor` and of the colleague as `impersonated`, and the [events page](../reference/events.md) lists their other fields.

The [activity log](../resources/activity-log.md) keeps who acted as whom. What the admin does as the colleague is in the log under both names, such as "Sam Rivera, by Minh Nguyen". In your own code, [the origin](../reference/events.md#reading-the-origin) of an event holds the admin's ID.

Neither switch counts as a login, so the panel's own `LoggedIn` event isn't dispatched.

Laravel's own `LoggedIn` event is dispatched on both switches. If you listen to it, for example to save when a user last logged in, skip the switches by looking for the `ACTOR` in the context:

```rs title="src/listeners/logins.rs"
use halogen::events::ACTOR;
use laravel::auth::events::LoggedIn;
use laravel::event::{Event, listener};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

/// Keeps when each user last logged in, which nobody who acts as them changes.
#[listener]
pub async fn keep_last_login(event: Event<LoggedIn<User>>) -> laravel::Result<()> {
    if laravel::context::get_hidden::<i64>(ACTOR).is_some() {
        return Ok(());
    }
    let key = format!("last-login:{}", event.user.id);
    laravel::cache::put(&key, Timestamp::now(), 365.days()).await
}
```

## Testing it

You may write a test that acts as a colleague, goes back, and checks that the events were dispatched:

```rs title="tests/impersonation.rs"
use app::models::User;
use halogen::action::ImpersonateAction;
use halogen::events::{ImpersonationStarted, ImpersonationStopped};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

fn with_team() -> Application {
    app::testing::create_with(panel())
}

#[laravel::test(app = with_team)]
async fn an_admin_returns_from_a_colleagues_account(
    app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let (olivia, sam) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );

    let run = app
        .halogen()
        .call_action::<TeamResource, ImpersonateAction>(sam.id, ())
        .acting_as(&olivia)
        .header("x-inertia", "true")
        .await;
    let started = app.get(run.impersonation_url()).acting_as(&olivia).await;
    started.assert_impersonated_by(&olivia);
    assert_security_event::<ImpersonationStarted>(&events, |event| {
        event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
    });

    app.delete("/admin/impersonation")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin")
        .assert_not_impersonating();
    assert_security_event::<ImpersonationStopped>(&events, |event| {
        event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
    });
    Ok(())
}
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Turn it on | `impersonation` | Let users of the panel act as others. |
| Who may | `can_impersonate` | Choose who may act as someone else. |
| As whom | `can_be_impersonated` | Choose the users they may act as. |
| Loading | `find_for_impersonation` | Load a user by their ID. |
| Button | `ImpersonateAction` | Start from the list of users. |
