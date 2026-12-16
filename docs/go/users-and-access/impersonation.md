---
title: Impersonate users
description: Let an admin use a colleague's panel access, show whose account is active and restore the admin's session afterwards.
type: how-to
related:
  - users-and-access/panel-access
  - users-and-access/password-confirmation
  - reference/boot-actions
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: Impersonate plugin
---

Olivia can investigate why Sam can't open a page by using **Impersonate** in Shop's team directory. While she's acting as Sam, his [policies and record scopes](../concepts/authorization.md) determine what she can see and do.

## Declare who can act and be a target

Implement `accounts.HasImpersonation`, from Halogen's `halogenhq.dev/halogen/accounts`, on the panel's user model. Shop lets only admins start a session.

::include[../../../go/examples/shop/models/accounts.go#users-and-access/impersonation/1]{meta='title="models/accounts.go"'}

By default, anyone who can impersonate another user is protected from impersonation. To set a separate rule for targets, implement `CanBeImpersonated() bool` on the user. Halogen always refuses a switch to your own account or a second switch while acting as someone else. A panel with impersonation over a user type without `CanImpersonate` fails its boot:

```text
halogen: Impersonation needs a user implementing accounts.HasImpersonation
```

## Enable the action and feature

Call `Panel.Impersonation` and add `accounts.NewImpersonateAction[models.User]()` to the user resource. The example imports Halogen's `accounts` package beside Laravel for Go's authorization package, `auth`.

::include[../../../go/examples/shop/docs/users-and-access/impersonation/admin/team.go#users-and-access/impersonation/2]{meta='title="admin/team.go"'}

The action belongs on a resource whose model is the panel's user type. If the directory offers the action without enabling impersonation, the panel reports this boot error.

```text
halogen: the admin panel's team resource offers ImpersonateAction: enable Impersonation on the panel
```

Halogen checks the admin's right to switch, the target's eligibility and the target's [panel admission](panel-access.md). The action returns a signed link valid for one minute. On that visit, the panel reloads the target by authentication key and repeats the checks before switching accounts.

## Keep the acting session visible

A banner names the active user and offers **Stop impersonating**. Halogen saves the original user's key in the session and marks the colleague's multi-factor challenge as passed. A recent [password confirmation](password-confirmation.md) still belongs to the user who gave it.

Stopping reloads the original account, signs that user back in and removes the banner. Both switches clear Inertia history and return to the panel root. Logging out ends the session.

Record both `Actor` and `Impersonated` from `accounts.ImpersonationStarted` and `accounts.ImpersonationStopped` in your audit log. The actor is the original user in both events. Neither switch dispatches `halogen.LoggedIn` or Laravel for Go's `auth.LoggedIn`, since nobody logged in.

## Test restoration and denied targets

Sign in as Olivia and follow the action's signed location in the same browser. Sam can't open the directory. After Olivia stops, the directory must open under her name.

::include[../../../go/examples/shop/docs/users-and-access/impersonation/admin/team_test.go#users-and-access/impersonation/4]{meta='title="admin/team_test.go"'}

## See also

- Explanation: [Users and access](index.md)
- Reference: [Action and key-binding boot errors](../reference/boot-actions.md)
- Testing: [Test authorization](../testing/authorization.md)
- How-to: [Trace requests and audit security](../deployment/observability.md)
