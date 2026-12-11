---
title: Decide who does what
description: Reserve catalog writes for admins while staff retain read access, and inspect the denied cases in the browser.
type: tutorial
related:
  - concepts/authorization
  - resources/authorization
  - testing/authorization
  - tutorial/customers
prerequisites:
  - tutorial/products
---

Restrict catalog maintenance to admins. Sam can still browse products and categories, while Olivia can create, change and delete them.

![Shop's product form, which the catalog policy reserves for admins.](../../../art/product-light.webp)

## Before you start

Finish [Manage products and categories](products.md) and keep both seeded accounts. This chapter changes policy implementations, not the resource's column declarations.

## Category writes require an admin

Replace `CategoryPolicy` with this complete policy implementation in `src/models/category.rs`, retaining the model and factory:

```rust,standalone_crate {title="src/models/category.rs"}
# use app::*;
use laravel::auth::{Access, policy};

# use crate::models::Category;
use crate::models::User;

/// The catalog is the admins'; the rest of the team reads it.
pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
pub fn keeps_catalog(user: &User) -> Access {
    match user.is_admin() {
        true => Access::allow(),
        false => Access::deny("Only an admin changes the catalog."),
    }
}
# fn main() {}
```


The policy keeps the category list readable. Writes use the team's role instead of relying on which controls the browser shows. [Policies and record scopes](../concepts/authorization.md) explains that server boundary.

## Product writes require an admin

Replace `ProductPolicy` in the product model file:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};

# use crate::models::Product;
use crate::models::{User, keeps_catalog};

/// The catalog is the admins'; the rest of the team reads it.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}
# fn main() {}
```


Export `keeps_catalog` from `src/models/mod.rs` with `pub use category::keeps_catalog;`, alongside the existing model exports. Keep the enum, model and factory in the product file. Run `cargo check` to catch missing policy methods before revisiting the panel. Both resource declarations continue naming their existing policy types.

## Staff can read the catalog but cannot change it

Sign in as Sam at `staff@example.com`. Open **Products** and **Categories**. Search, sort and inspect the listed values; create and edit operations are unavailable under the policy answers.

Request `/admin/products/create` directly. The denied create returns `403` even when its URL is entered by hand. For category modals, a direct write is refused by the same policy even if a stale browser still offers the earlier control.

Sign in as Olivia and repeat the tasks. The admin can create and edit catalog records. These observations check the presentation; the [testing chapter](tests.md) checks requests and role denials.

## The rule has a defined scope

These policies govern catalog resources. They don't prevent staff from working with customers and orders, which receive their own policies. Panel entry remains open to both team roles.

Keep business operations such as shipping in a named policy ability rather than assuming `update` means every action is allowed. The [shipping chapter](actions.md) uses the order's current status to decide whether it can ship.

## What you built

- Admin-only category maintenance.
- Admin-only product maintenance.
- Staff read access and direct-request denial checks.
- Separate panel-entry and resource-operation rules.

## Next

[Manage customers](customers.md)
