---
title: Impersonation
description: Let an admin open the panel as a colleague, and return to their own account when they are done.
type: how-to
related:
  - users/authorization
  - users/profile
  - reference/events
  - testing/actions-and-accounts
---

## Introduction

A colleague says that a button is missing. Instead of asking for a screenshot, an admin may open the panel as that colleague and look for themselves.

Impersonation is off by default. You turn it on using the panel's :rust[`impersonation`]:go[`Impersonation`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/panel.go#users-and-access/impersonation/panel]{meta='title="admin/panel.go"'}

You also need to say who may do it, and to add a button to your list of users. The next two sections show how.

## Choosing who may impersonate

You decide this on your user model, by implementing :rust[`HasImpersonation`]:go[`accounts.HasImpersonation`]. In this example, only the admins may act as someone else:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/1]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/impersonation/1]{meta='title="models/accounts.go"'}

:::rust
Nobody may impersonate until you write `can_impersonate`. The `find_for_impersonation` method loads a user by their ID, and you always have to write it.
:::

:::go
The panel fails to boot if impersonation is on and your user has no `CanImpersonate` method.
:::

### Protecting some users

By default, nobody may act as a user who may impersonate others. This means that an admin can't act as another admin.

You may choose the users yourself with a :rust[`can_be_impersonated`]:go[`CanBeImpersonated`] method. In this example, only the staff may be impersonated, whatever roles you add later:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/can-be-impersonated]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/impersonation/can-be-impersonated]{meta='title="models/accounts.go"'}

Three rules always apply. The colleague must be allowed to [open the panel](index.md), a user can't act as themselves, and nobody may start a second impersonation during the first.

## Adding the button

Add the :rust[`ImpersonateAction`]:go[action from `accounts.NewImpersonateAction`] to the resource of your panel's users, beside its other actions:

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/2]{meta='title="src/admin/resources/team.rs" preview="A team list with a mask button in each row, which logs in as that member."'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team.go#users-and-access/impersonation/2]{meta='title="admin/team.go"'}

The action only works on this resource, as it needs a user of the panel. :rust[The panel fails to boot if impersonation is off.]:go[The panel fails to boot if you add it to another resource, or if impersonation is off.]

A click opens the panel as the colleague. It does so through a signed link that works for one minute, only for the admin who pressed the button. Halogen checks every rule again as the link opens. An admin may open six of these links per minute, and so may everyone together on one network.

## Working as a colleague

While an admin acts as a colleague, a banner on every page says **You're acting as Sam Rivera**. The panel shows what the colleague sees: their policies, their records and their menu.

The admin isn't asked for the colleague's [second factor](multi-factor-authentication.md) in this panel. Actions that [ask who the user is](profile.md) still ask for the colleague's second factor, or their password if they have none, so the admin can't run them. They also can't delete the colleague's account, [allow an app](../ai-and-api/oauth.md) or use the [assistant](../ai-and-api/index.md).

To go back, the admin presses **Stop impersonating** in the banner, in the panel where they started. Logging out instead ends the whole session.

Halogen also checks the admin's own account on every request. If their password changes, or they may no longer open the panel or impersonate, the session ends.

## Keeping a record

Halogen fires an `ImpersonationStarted` event and an `ImpersonationStopped` event. Both hold the ID of the admin as :rust[`actor`]:go[`Actor`] and of the colleague as :rust[`impersonated`]:go[`Impersonated`]. You may listen to them and save who acted as whom. The [events page](../reference/events.md) lists their fields.

Neither switch counts as a login, so the panel's own `LoggedIn` event isn't fired.

:::rust
Laravel's own `LoggedIn` event is fired on both switches. If you listen to it, for example to save when a user last logged in, skip the switches by looking for the `ACTOR` in the context:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/last-login]{meta='title="src/listeners/logins.rs"'}
:::

:::go
Laravel's own `auth.LoggedIn` event isn't fired either.
:::

## Testing it

You may write a test that acts as a colleague, goes back, and checks that the events were fired:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/impersonation.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="admin/team_test.go"'}

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Turn it on | `impersonation` | `Impersonation` | Let users of the panel act as others. |
| Who may | `can_impersonate` | `CanImpersonate` | Choose who may act as someone else. |
| As whom | `can_be_impersonated` | `CanBeImpersonated` | Choose the users they may act as. |
| Loading | `find_for_impersonation` | | Load a user by their ID. |
| Button | `ImpersonateAction` | `accounts.NewImpersonateAction` | Start from the list of users. |
