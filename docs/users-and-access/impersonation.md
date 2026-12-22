---
title: Impersonation
description: Let admins work as a colleague, audit both identities and restore the original session from the panel banner.
type: how-to
related:
  - users-and-access
  - users-and-access/authorization
  - users-and-access/profile
  - test-and-deploy/test-actions
---

Let an admin open the panel as a staff member to reproduce what that colleague sees.

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/1]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/accounts.go#users-and-access/impersonation/1]{meta='title="models/accounts.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Actor | `can_impersonate` | `CanImpersonate` | Decides who may start a switch. |
| Target | `can_be_impersonated` | `CanBeImpersonated` | Defaults to protecting everyone who can impersonate. |
| Panel | `impersonation` | `Impersonation` | Enables switching and restoration. |
| Record action | `ImpersonateAction` | `accounts.NewImpersonateAction` | Starts a switch from the panel user's resource. |

## Enable the action and feature

:::rust
Implement `HasImpersonation` on the panel user. The actor check defaults to false. Implement `find_for_impersonation` to reload a user by authentication key.
:::

:::go
Implement `accounts.HasImpersonation` on the panel user. A missing `CanImpersonate` stops the panel at boot. Add `CanBeImpersonated` for a separate target rule.
:::

Add the record action to the team directory and enable impersonation on its panel.

::include[../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/2]{meta='title="src/admin/resources/team.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team.go#users-and-access/impersonation/2]{meta='title="admin/team.go"'}

The action returns a signed link valid for one minute, for the admin who requested it. Opening it reloads the target and checks the actor, target eligibility and [panel admission](index.md#panel-access). Users can't switch to themselves or start another switch while acting as someone else.

## Keep the acting session visible

A banner names the active user on every page. Requests use that user's policies and record scopes. The actor's second-factor check covers the colleague's challenge in this panel. [Password confirmation](profile.md#password-confirmation) remains specific to each user.

Choose **Stop impersonating** to reload the original account and return to the panel. Stop from the panel where the switch started. Logging out ends the session.

Every request checks the original account again. The session logs out once that account changes its password, loses panel access or may no longer impersonate.

## Record both identities

Listen for `ImpersonationStarted` and `ImpersonationStopped`. Record the original user and the target together. Neither switch emits the panel's `LoggedIn`.

:::rust
Laravel's guard emits `laravel::auth::events::LoggedIn` on each switch. A last-login listener can check the hidden context for `halogen::events::ACTOR` to skip these events.
:::

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/last-login]{meta='title="src/listeners/logins.rs"'}

:::go
Both switches also skip Laravel's `auth.LoggedIn`. Read `Actor` and `Impersonated` from the events in `accounts`.
:::

Check that stopping restores the original identity.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/impersonation.rs"'}

::include[../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="admin/team_test.go"'}
