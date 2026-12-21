---
title: Decide who does what
description: Reserve catalog writes for admins while staff retain read access, and inspect the denied cases in the browser.
type: tutorial
related:
  - users-and-access/authorization
  - test-and-deploy/test-resources
  - tutorial/customers
prerequisites:
  - tutorial/products
---

Keep the catalog readable for Sam while reserving changes for Olivia. Both team members can search the same list. Only an admin can open the product editor.

![The product editor available to Olivia.](../../../art/product-light.webp)

## Before you start

Finish [Manage products and categories](products.md). Keep the two team logins and the existing resource declarations. You'll change the [policies](../../users-and-access/authorization.md#policies-and-scopes) those resources name.

## Category writes require an admin

In `src/models/category.rs`, keep the model and factory. Replace the policy and add `keeps_catalog`. Merge the imports with yours and omit the import of `Category` when it's defined in the same module.

::include[../../../rust/examples/shop/docs/tutorial/src/roles.rs#tutorial/roles/1]{meta='title="src/models/category.rs"'}

`view_any` lets either role browse. The three write methods return `Access` so staff get a reason for the denial. Re-export the shared function with `pub use category::keeps_catalog;` in `src/models/mod.rs`.

## Product writes require an admin

Apply the same rule to `ProductPolicy`. Keep the product enum, model and factory. Import `Access` and `keeps_catalog` alongside your existing imports. The local model already supplies `Product`.

::include[../../../rust/examples/shop/docs/tutorial/src/roles.rs#tutorial/roles/2]{meta='title="src/models/product.rs"'}

Run `cargo check`. Both policies use `User::is_admin` through the same function, so a staff write gets the same message in either resource.

## Staff can read the catalog but cannot change it

Sign in as Sam with `staff@example.com`. Open **Categories** and **Products**. Search and sort each list, then check that you can't create or edit records.

Visit `/admin/products/create` directly. The server returns `403`. It also checks category writes when the modal submits, even if the user opened it while they had access.

Sign in as Olivia with `admin@example.com`. Open a product for editing and try the category modal. Both operations are available. The [testing chapter](tests.md) checks access through requests.

## The rule has a defined scope

`AdminPolicy::view_panel` still admits the whole team. The catalog rule applies only where a policy calls it. You'll give staff separate rights to manage customers and orders.

An order can also have rules that depend on its status. The [shipping action](actions.md) calls a dedicated ability to check that the order can still ship.

## What you built

- One admin check shared by both catalog policies.
- Read access for staff and a reason for refused writes.
- A browser check that covers direct navigation as well as list controls.

## Next

[Manage customers](customers.md)
