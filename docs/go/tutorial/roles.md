---
title: Decide who does what
description: Let staff look up products and categories while reserving catalog changes for admins.
type: tutorial
related:
  - users-and-access/panel-access
  - concepts/request-lifecycle
  - tutorial/tests
prerequisites:
  - tutorial/products
---

Sam needs prices and stock levels to pack orders. Olivia decides what the store sells. Keep both lists open to Sam and reserve the catalog forms for Olivia.

![Shop's product editor with price and stock fields an admin can change.](../../../art/product-light.webp)

## Before you start

Finish [Manage products and categories](products.md). Sign in as Sam and visit `/admin/products/create` while the team can still write. You'll repeat that request after changing the policies.

## Category writes require an admin

In `policies/policies.go`, replace the four category functions with these declarations. Keep `everyone` and `ViewPanel`. The shared `keepsCatalog` ability reads the user's role and supplies a reason for a refusal.

::include[../../../go/examples/shop/policies/policies.go#tutorial/roles/1]{meta='title="policies/policies.go"'}

The list still calls `ViewAnyCategories`. Creating a category, moving it to another parent and deleting it all require an admin.

## Product writes require an admin

Replace the four product functions in the same file. Reuse `keepsCatalog` so the two resources agree about who can make changes.

::include[../../../go/examples/shop/policies/policies.go#tutorial/roles/2]{meta='title="policies/policies.go"'}

The resources already refer to these functions. Check the declarations with `go test ./admin` and restart the application if it isn't watching your files.

## Staff can read the catalog but cannot change it

Sign in as Sam at `staff@example.com`. Search **Products** for `Aria` and open **Categories**. Both lists still work. Try the Create URL again. The server returns `403`. It also checks the category policy when someone submits a modal.

Sign out and sign in as Olivia at `admin@example.com`. Open the same URL and edit a category in its modal. The [request lifecycle](../concepts/request-lifecycle.md) explains when the panel checks each ability.

## The rule has a defined scope

[Panel access](../users-and-access/panel-access.md) still admits both roles. Only catalog writes use `keepsCatalog`. The team will be able to update a customer's phone number and ship an open order. The [shipping action](actions.md) checks the order's status separately.

## What you built

- One admin check shared by both catalog resources.
- List access for staff.
- A direct request that demonstrates the server's refusal.

## Next

[Manage customers](customers.md)
