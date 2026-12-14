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

Use the session guard's [user model](../getting-started/installation.md) to decide who can open the panel. Shop admits both roles on its team. An admin-only panel can use a narrower rule.

## Declare the admission ability

Import `policy` from `laravel::auth` and mark the implementation of `AdminPolicy`. Its `view_panel(&User) -> bool` accepts `Role::Admin` and `Role::Staff`. It takes no record.

::include[../../../rust/examples/shop/docs/users-and-access/src/panel_access.rs#users-and-access/panel-access/1]{meta='title="src/policies/admin.rs"'}

Expose `AdminPolicy` through `crate::policies`. In `panel()`, pass the method to the panel constructor and select the renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/panel_access.rs#users-and-access/panel-access/2]{meta='title="src/admin/mod.rs"'}

The panel checks this ability during password login and on protected requests. At login, an unknown account, a wrong password and denied admission produce the same credential error. An authenticated user who fails admission on a direct request gets `403`.

## Return a reason for denial

For an admin-only panel, return `laravel::auth::Access`. The denial tells a signed-in staff member why the page won't open. The login form keeps its usual credential error.

::include[../../../rust/examples/shop/docs/users-and-access/src/panel_access.rs#users-and-access/panel-access/3]{meta='title="src/policies/admin.rs"'}

Policy methods can return `bool`, `Access` or a `laravel::Result` of either. They can be synchronous or async. Admission leaves resource, field and action checks in place.

## Keep development admission explicit

For a panel reserved for development, check `laravel::config().app.env`. This rule admits verified users in `Local` and `Testing` only. It denies everyone in other environments.

::include[../../../rust/examples/shop/docs/users-and-access/src/panel_access.rs#users-and-access/panel-access/4]{meta='title="src/policies/admin.rs"'}

To admit every signed-in account, pass `any_user::<User>` as the ability on your existing panel. Keep the renderer registration.

::include[../../../rust/examples/shop/docs/users-and-access/src/panel_access.rs#users-and-access/panel-access/5]{meta='title="src/admin/mod.rs"'}

This also admits anyone who can register. Outside local and testing environments, [`halogen:doctor`](../deployment/doctor.md) reports the explicit opt-out.

```text
The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`.
```

Choose an application policy before deployment. The doctor can't infer the intent of a callback that always returns true.

## Test direct requests

Test the team rule through Orders. The test creates a staff member with `User::factory().staff()`, requests the list as that user and repeats the request as a guest.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/panel_access.rs#users-and-access/panel-access/7]{meta='title="tests/access.rs"'}

Staff get the list. The guest goes to `/admin/login`. For the admin-only variant, also assert that a signed-in staff member receives `403`.

If unverified users should reach an [email prompt](email-verification.md), admit them first. The verification gate runs after admission.

## See also

- **Explanation** [Policies and record scopes](../concepts/authorization.md)
- **Reference** [Policy methods](policies.md)
- **Testing** [Test authorization](../testing/authorization.md)
