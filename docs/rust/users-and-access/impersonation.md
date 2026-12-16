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

Let admins investigate what staff can see by opening the panel as a colleague. Start with [panel admission](panel-access.md) and a resource over the same user model.

## Declare who can act and be a target

Implement `HasImpersonation` on `User`. This model defines Admin and Staff roles. Its `is_admin` helper supplies the actor rule, and `find_for_impersonation` reloads an account by its `i64` key.

::include[../../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/1]{meta='title="src/models/user.rs"'}

By default, `can_impersonate` returns false and `can_be_impersonated` returns its inverse. Overriding the first method here lets admins act as staff and protects admins from impersonation.

## Enable the action and feature

Use Shop's full `User` model, including its `name` field, for the team list. `TeamPolicy` limits management to admins, disables creation and prevents self-deletion. `TeamResource` puts `ImpersonateAction` beside `EditAction`. The final `panel()` enables the feature and registers the resource.

::include[../../../rust/examples/shop/docs/users-and-access/src/impersonation.rs#users-and-access/impersonation/2]{meta='title="src/admin/resources/team.rs"'}

The start endpoint reloads the target and checks the actor, target eligibility and target admission. Registering the action without enabling the feature fails boot.

```text
the `team` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel
```

The starting link carries a short-lived signature. The guard signs in the target and stores the original user's key in the session. You can't impersonate yourself or start another impersonation while acting as a colleague.

## Keep the acting session visible

A banner identifies the active account on every page. Requests use that account's policies and record scopes. **Stop impersonating** reloads the original user, restores their identity and clears the session key. Logging out ends the session.

The actor's second-factor check covers the target's challenge. Password confirmation stays specific to each user.

Track both identities through `ImpersonationStarted` and `ImpersonationStopped`. The panel dispatches no `LoggedIn` of its own for either switch. Laravel's guard does, since it signs the other user in each time. A listener on `laravel::auth::events::LoggedIn` tells them apart by `halogen::events::ACTOR` in the hidden context, which a login to the panel never holds. This one keeps each user's last login.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/last-login]{meta='title="src/listeners/logins.rs"'}

## Test restoration and denied targets

On a panel with Orders and impersonation enabled, fake events and create an admin and a staff member. Use `acting_as(&sam)` with `impersonated_by(&olivia)` to start the test inside the acting session.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/impersonation.rs#users-and-access/impersonation/4]{meta='title="tests/impersonation.rs"'}

The test opens Orders and sends `DELETE /admin/impersonation`. It checks the home redirect, cleared impersonation state and both IDs on `ImpersonationStopped`.

Also check the restored identity directly. Exercise the start action against a protected target and try an operation that staff can't perform during impersonation.

## See also

- **Explanation** [Policies and record scopes](../concepts/authorization.md)
- **How-to** [Require identity confirmation](password-confirmation.md)
- **Reference** [Security events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
