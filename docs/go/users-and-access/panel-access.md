---
title: "Decide who may use a panel"
description: Admit users through an access ability and test that direct panel requests enforce the same rule.
type: how-to
related:
  - users-and-access/policies
  - concepts/authorization
  - concepts/request-lifecycle
  - panels/multiple-panels
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: canAccessPanel
---

Restrict the panel to the store's team before granting access to individual resources. The panel's user type is your application's user model, which implements Laravel for Go's `auth.Authenticatable`, as its session guard reads it.

## Declare the admission ability

An access ability is an `auth.Ability` of your user type with no record, written as Laravel for Go writes any [policy](https://laravel.com/go/docs/0.x/authorization#writing-policies): a function over the request's context and the signed-in user that returns `nil` to allow and a denial to refuse. Put the function that returns it in the `policies` package, in a file of its own:

::include[../../../go/examples/shop/docs/users-and-access/panel-access/policies/admin.go#users-and-access/panel-access/1]{meta='title="policies/admin.go"'}

Pass that function, `policies.ViewPanel` without a call, as the required second argument of `halogen.NewPanel`, after the panel's ID. The panel calls it on each check, as a resource's policy calls its abilities, and `NewPanel` infers the panel's user type from it:

::include[../../../go/examples/shop/docs/users-and-access/panel-access/admin/panel.go#users-and-access/panel-access/2]{meta='title="admin/panel.go"'}

List the panel in `laravel.Options.Packages`. The panel checks the ability during password login and on every protected request, once it has found a signed-in user. At login, a missing account, a wrong password and a refused admission receive the same credential error, so the login page tells no one which accounts exist: **These credentials do not match our records.** A signed-in user whom the ability refuses on a protected request receives `403`. A `nil` function fails the panel's boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has no access ability: pass NewPanel the ability that lets its users in
```

## Return a reason for denial

Return `auth.Deny` with a message when a refusal needs one:

::include[../../../go/examples/shop/docs/users-and-access/panel-access/reason/admin.go#users-and-access/panel-access/3]{meta='title="policies/admin.go"'}

`auth.Allow` turns a condition into `nil` or a denial with the default message, **This action is unauthorized.** `auth.DenyWithStatus` refuses with another status and `auth.DenyAsNotFound` with `404`. A signed-in user whom a protected request refuses reads the denial's own message, or for the default one the catalog's `errors.descriptions.forbidden`; at login, a refusal reads as the credential error. Each resource's policy still runs after panel admission; admission doesn't allow every operation.

## Keep development admission explicit

Read the environment in the ability when a local panel needs broader access. `config.From(ctx).App.Env` holds `APP_ENV`, and the tests always run in `config.Testing`:

::include[../../../go/examples/shop/docs/users-and-access/panel-access/development/admin.go#users-and-access/panel-access/4]{meta='title="policies/admin.go"'}

An ability that returns `nil` for every user admits every signed-in account. Choose an explicit rule before deployment, one that names the roles or the condition that a member of the team meets.

## Test direct requests

Test an admitted role against a real resource endpoint. Shop's tests start the application on its seed, and `ActingAs` sends a request as the seeded staff member:

::include[../../../go/examples/shop/docs/users-and-access/panel-access/tests/access_test.go#users-and-access/panel-access/7]{meta='title="tests/access_test.go"'}

Also test a user outside the entry rule, with `AssertForbidden`. Removing an item from navigation is insufficient: a request to its URL still needs the admission check.

## See also

- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [HTTP routes and endpoint behavior](../../shared/routes.md)
