---
title: Users and access
description: Choose who may enter a panel, which account tasks users can perform and how to separate stores.
type: explanation
related:
  - users-and-access/authorization
  - users-and-access/login
  - users-and-access/tenancy
  - test-and-deploy/test-actions
---

Shop lets staff and admins sign in to the same panel. Both can ship an order. Only admins can change the catalog.

Start with the user type that your application's session guard loads. Pass its admission rule to :rust[`Panel::new`]:go[`halogen.NewPanel`]. Add the account pages your team needs. This panel lets users recover a password and edit their profile.

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/admin/panel.go#users-and-access/index/1]{meta='title="admin/panel.go"'}

## Panel access

The panel checks admission at login and on protected requests, including requests from users who signed in elsewhere in the application. A refusal at login looks like incorrect credentials. A signed-in user normally receives a `403`.

Define the rule in your application's policies.

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-1]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/policies/admin.go#users-and-access/index/panel-access-1]{meta='title="policies/admin.go"'}

Register it on the panel.

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/admin/panel.go#users-and-access/index/panel-access-2]{meta='title="admin/panel.go"'}

To explain a refusal to a signed-in user, return :rust[`Access::deny`]:go[`auth.Deny`]. :go[Use `auth.DenyWithStatus` to choose a status or `auth.DenyAsNotFound` for a `404`.]

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-3]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/reason/admin.go#users-and-access/index/panel-access-3]{meta='title="policies/admin.go"'}

### Limit access during development

For a panel meant only for local development and tests, check the environment in the admission rule. This example also requires a verified email address.

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-4]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/development/admin.go#users-and-access/index/panel-access-4]{meta='title="policies/admin.go"'}

:::rust
`any_user` admits every signed-in user in every environment. `halogen:doctor` flags it outside development and testing.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-5]{meta='title="src/admin/mod.rs"'}

Check the rule by requesting the panel as a staff member.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/index.rs#users-and-access/index/panel-access-7]{meta='title="tests/access.rs"'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/tests/access_test.go#users-and-access/index/panel-access-7]{meta='title="tests/access_test.go"'}

## Permissions

Use [authorization](authorization.md) to narrow the orders each user can reach and to restrict fields, actions and guest access. Look up the [policy ability](policies.md) for each operation.

## Accounts

- [Login and account pages](login.md) covers sign-in limits, custom forms and the application's login.
- [Registration and password reset](registration.md) covers sign-up, email verification and recovery.
- [Profile](profile.md) covers address changes, password confirmation and account deletion.
- [Social login](social-login.md) connects a provider's identity to a panel user.
- [Multi-factor authentication](mfa.md) adds codes and passkeys.
- [Impersonation](impersonation.md) lets support staff see a colleague's panel.

## Tenancy

If the team works across stores, [set up tenancy](tenancy.md) to separate their records. Add [tenant pages, domains and billing](tenant-pages.md) to let users register a store, switch stores and manage a subscription.
