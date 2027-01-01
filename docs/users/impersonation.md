---
title: Impersonation
description: Let an admin open the panel as a colleague, and return to their own account when they are done.
---

## Introduction

A colleague says that a button is missing. Instead of asking for a screenshot, an admin may open the panel as that colleague and look for themselves.

Impersonation is off by default. You turn it on using the panel's :rust[`impersonation`]:go[`Impersonation`]:php[`impersonation`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/panel.go#users-and-access/impersonation/panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/impersonation/panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

You also need to say who may do it, and to add a button to your list of users. The next two sections show how.

## Choosing who may impersonate

You decide this on your user model, by implementing :rust[`HasImpersonation`]:go[`accounts.HasImpersonation`]:php[`Halogen\Accounts\HasImpersonation`]. In this example, only the admins may act as someone else:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/1]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/impersonation/1]{meta='title="models/accounts.go"'}

::include[../../php/examples/shop/app/Models/User.php#users-and-access/impersonation/1]{meta='title="app/Models/User.php"'}

:::rust
Nobody may impersonate until you write `can_impersonate`. You also have to write `find_for_impersonation`, which loads a user by their ID.
:::

:::go
If impersonation is on and your user has no `CanImpersonate` method, the panel fails to boot.
:::

:::php
The interface has a second method, `canBeImpersonated`, which the next section shows. If impersonation is on and your user doesn't implement the interface, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.
:::

### Protecting some users

:::rust
By default, nobody may act as a user who may impersonate others. This means that an admin can't act as another admin.
:::

:::go
By default, nobody may act as a user who may impersonate others. This means that an admin can't act as another admin.
:::

:::php
The `canBeImpersonated` method says whether others may act as this user. Return `false` for everyone who may impersonate, so that an admin can't act as another admin.
:::

:rust[You may choose the users yourself with a `can_be_impersonated` method. ]:go[You may choose the users yourself with a `CanBeImpersonated` method. ]In this example, only the staff may be impersonated, whatever roles you add later:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/can-be-impersonated]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/impersonation/can-be-impersonated]{meta='title="models/accounts.go"'}

::include[../../php/examples/shop/app/Models/User.php#users-and-access/impersonation/can-be-impersonated]{meta='title="app/Models/User.php"'}

Three rules always apply:

- The colleague must be allowed to [open the panel](index.md#panel-access).
- A user can't act as themselves.
- Nobody may start a second impersonation during the first.

## Adding the button

Add the :rust[`ImpersonateAction`]:go[action from `accounts.NewImpersonateAction`]:php[`ImpersonateAction`] to the resource of your panel's users, beside its other actions:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/2]{meta='title="src/admin/resources/team.rs" preview="A team list with a mask button in each row, which logs in as that member."'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team.go#users-and-access/impersonation/2]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/app/Users/Impersonation/TeamResource.php#users-and-access/impersonation/2]{meta='title="app/Admin/TeamResource.php"'}

::include[../../php/examples/shop/docs/app/Users/Impersonation/UserPolicy.php#users-and-access/impersonation/2]{meta='title="app/Policies/UserPolicy.php"'}

The action only works on this resource, as it needs a user of the panel. :rust[The panel fails to boot if impersonation is off.]:go[The panel fails to boot if you add it to another resource, or if impersonation is off.]:php[If you add it to another resource, or if impersonation is off, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.]

A click opens the panel as the colleague, through a signed link. The link works for one minute, and only for the admin who pressed the button. Halogen checks every rule again as it opens. Each admin may open six of these links per minute, and so may all the admins on one network together.

## Working as a colleague

While an admin acts as a colleague, a banner on every page says **Acting as Sam Rivera**. The panel shows what the colleague sees: their policies, their records and their menu.

The admin isn't asked for the colleague's [second factor](multi-factor-authentication.md) in the panel where they started. An action that [asks who the user is](profile.md) still asks for the colleague's second factor, or for their password if they have none, so the admin can't run it. The admin also can't see or log out the colleague's [devices](profile.md#devices), delete the colleague's account, [allow an app](../ai-and-api/oauth.md) or use the [assistant](../ai-and-api/index.md).

To go back, the admin presses **Return to your account** in the banner, which leads back to the panel where they started. Logging out instead ends the whole session.

Halogen also checks the admin's own account on every request. If their password changes, or they may no longer impersonate or open the panel where they started, the session ends. This also applies while they work in another panel.

## Keeping a record

Halogen dispatches an `ImpersonationStarted` event and an `ImpersonationStopped` event. Both hold the ID of the admin as :rust[`actor`]:go[`Actor`]:php[`actor`] and of the colleague as :rust[`impersonated`]:go[`Impersonated`]:php[`impersonated`], and the [events page](../reference/events.md) lists their other fields.

The [activity log](../resources/activity-log.md) keeps who acted as whom. What the admin does as the colleague is in the log under both names, such as "Sam Rivera, by Minh Nguyen". In your own code, [the origin](../reference/events.md#reading-the-origin) of an event holds the admin's ID.

Neither switch counts as a login, so :rust[the panel's own `LoggedIn` event]:go[neither the panel's own `LoggedIn` event nor Laravel's `auth.LoggedIn`]:php[Laravel's `Login` event] :rust[isn't]:go[is]:php[isn't] dispatched.

:::rust
Laravel's own `LoggedIn` event is dispatched on both switches. If you listen to it, for example to save when a user last logged in, skip the switches by looking for the `ACTOR` in the context:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/last-login]{meta='title="src/listeners/logins.rs"'}
:::

## Testing it

You may write a test that acts as a colleague, goes back, and checks that the events were dispatched:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/impersonation.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="admin/team_test.go"'}

::include[../../php/examples/shop/tests/Samples/ImpersonationTest.php#users-and-access/impersonation/4]{meta='title="tests/Feature/ImpersonationTest.php"'}

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Turn it on | `impersonation` | `Impersonation` | `impersonation` | Let users of the panel act as others. |
| Who may | `can_impersonate` | `CanImpersonate` | `canImpersonate` | Choose who may act as someone else. |
| As whom | `can_be_impersonated` | `CanBeImpersonated` | `canBeImpersonated` | Choose the users they may act as. |
| Loading | `find_for_impersonation` | | | Load a user by their ID. |
| Button | `ImpersonateAction` | `accounts.NewImpersonateAction` | `ImpersonateAction` | Start from the list of users. |
