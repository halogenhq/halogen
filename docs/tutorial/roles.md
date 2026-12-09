---
title: Decide who does what
description: Restrict catalog writes to admins, then check the staff's visible controls and the server's authorization responses.
type: tutorial
related:
  - core-concepts/authorization
  - resources/authorization
  - users-and-access/policies
  - tutorial/relations
prerequisites:
  - tutorial/products
---

Reserve catalog changes for admins while staff continue to read products and categories. After applying the policies, check Sam's lists, direct page requests and a save made after a role changes.

## Before you start

Finish [Manage products](products.md), ending with products and categories that both team roles can manage.

## Category writes require an admin

In `src/models/category.rs`, keep the model and factory. Replace its policy with this declaration and add `keeps_catalog`. Change the auth import to `laravel::auth::{Access, policy}`:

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

Export `keeps_catalog` with the category's types from `src/models/mod.rs`. Run `cargo check`: the category policy allows reads for both roles and returns the denial reason for staff writes.

## Product writes use the same rule

Keep the product model, status enum and factory in `src/models/product.rs`. Replace its policy, update the auth import and import `keeps_catalog`:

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

Log in as `staff@example.com` with `password`. Open **Products** and **Categories**. Both lists retain search, sorting and filters, but show no create, edit or delete controls for Sam. Log in as Olivia to check that admins retain them. [Authorization](../core-concepts/authorization.md) describes the checks behind these controls.

## Direct page requests are refused

As Sam, enter the products create URL:

```text
/admin/products/create
```

The panel returns its Forbidden page with “You don't have permission to open this page.” Open `/admin/products/aria-wireless-headphones/edit` as well. The edit denial displays the policy's reason: “Only an admin changes the catalog.”

Shop's panel access rule from [Set up the shop](set-up.md) admits both roles; the resource policies restrict their operations after entry. [Policy methods](../users-and-access/policies.md) covers the available checks.

## An open form cannot bypass a changed role

Log in as Olivia and open a product's edit form. In a terminal, change her role in Shop's development database:

```shell
psql postgres://postgres@127.0.0.1/shop -c "UPDATE users SET role = 'staff' WHERE email = 'admin@example.com'"
```

Return to the form, change the stock and press **Save changes**. The server refuses the save and displays “Only an admin changes the catalog.” The edit page is also forbidden when the response returns to it.

Restore Olivia's role:

```shell
psql postgres://postgres@127.0.0.1/shop -c "UPDATE users SET role = 'admin' WHERE email = 'admin@example.com'"
```

For MySQL or SQLite, execute the same updates through that engine's client against Shop's database. Reload the edit page: Olivia can edit again, and the refused stock change was not saved.

## What you built

- A shared `keeps_catalog` rule with a readable denial reason.
- Product and category policies that reserve writes for admins.
- Staff lists with the allowed reading controls.
- Checks of direct requests and a save after a role change.

## Next

[Add categories, customers and orders](relations.md)
