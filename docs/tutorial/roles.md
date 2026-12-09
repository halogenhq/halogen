---
title: Decide who does what
description: Keep Shop's catalog the admins' with policies that return a reason, and see what the panel shows and refuses to a member of the staff.
type: tutorial
related:
  - core-concepts/authorization
  - resources/authorization
  - users-and-access/policies
  - tutorial/relations
prerequisites:
  - tutorial/products
---

This chapter gives the catalog its rules: an admin changes products and categories, and the staff read them. The rules live in the two models' policies, which the panel asks before every page and every write. At the end you log in as Sam Rivera, Shop's member of staff, and watch the panel leave out what the rules refuse and turn away a request that asks for it anyway.

## Before you start

You finished [Manage products](products.md): the Catalog group lists products and categories, and anyone on the team can change them.

## Only an admin changes the catalog

Both policies apply one rule, so write it once, as a function that returns an `Access`. An `Access` allows, or denies with a reason that the panel shows the user. Replace the policy in the category model's file and add the rule under it:

```rust,standalone_crate {title="src/models/category.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Category, User};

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

Export the rule beside the model, so the product's policy can use it: `pub use category::{Category, CategoryFactory, CategoryPolicy, keeps_catalog};` in `src/models/mod.rs`. Then replace the product's policy:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Product, User, keeps_catalog};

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

`view_any` still returns `true`, so the whole team keeps the Catalog group in the sidebar and reads its lists. The other three methods decide the writes.

A resource calls its policy's methods by name, so a policy that lacks one doesn't compile, and the error lists the four methods a resource's policy needs: there's no way to forget a rule and leave the door open. Why the panel asks the policy on every read and every write, and what it asks when, is in [Authorization](../core-concepts/authorization.md).

## The staff read the catalog

Log out, and log in as `staff@example.com` with the password `password`. Open **Products**:

- The header has no **New product** button, since `create` refuses Sam.
- The rows offer no Edit and no Delete, since `update` and `delete` refuse Sam on every product.
- The columns, the search, the sort and the filters work as they do for an admin.

**Categories** reads the same way. The panel learns what to leave out from the server: the list carries, for each row, the abilities that the policy grants the user, so the browser never guesses them.

Log out and in again as `admin@example.com`, and Olivia gets every button back.

## The server refuses what the page leaves out

A missing button is only what the page shows. The server asks the policy again on each request, whatever sends it. Logged in as Sam, type a create page's address into the browser:

```text
/admin/products/create
```

The panel answers with its Forbidden page, "You don't have permission to open this page.", and so does a product's edit page, such as `/admin/products/aria-wireless-headphones/edit`.

A write that reaches the server from a page opened before the rules changed is refused the same way, with the policy's reason. To see it, log in as Olivia and open a product's edit page. Then, in a terminal, make Olivia one of the staff:

```shell
psql postgres://postgres@127.0.0.1/shop -c "UPDATE users SET role = 'staff' WHERE email = 'admin@example.com'"
```

Back in the browser, change the product's stock and press **Save changes**. The form stays as it was, and a toast says "Only an admin changes the catalog." Nothing is written. Make Olivia an admin again:

```shell
psql postgres://postgres@127.0.0.1/shop -c "UPDATE users SET role = 'admin' WHERE email = 'admin@example.com'"
```

On MySQL or SQLite, run the same `UPDATE` through `mysql` or `sqlite3`, against the database that `DATABASE_URL` names.

## Who enters, and what they do there

Shop now has rules at two levels:

- `AdminPolicy::view_panel`, from [Set up the shop](set-up.md), decides who enters the panel at all. It lets in the whole team.
- Each resource's policy decides what a user who entered may do with that resource's records. `ProductPolicy` and `CategoryPolicy` keep the catalog's writes to admins.

A role that changes what a user may read, rather than write, works the same way: a `view_any` that returns `false` for a role takes the resource out of that role's sidebar and answers its list with `403`. Shop's staff read everything, so none of its policies does that. [Policy methods](../users-and-access/policies.md) covers the other questions a policy answers, such as who may view a single record or export a list.

## What you built

- A rule, `keeps_catalog`, that allows admins and denies the staff with a reason.
- Category and product policies that apply it to every write.
- A panel that leaves out the buttons a member of the staff may not use, and refuses the pages and writes that ask for them anyway, with the policy's reason.

## Next

[Add categories, customers and orders](relations.md) nests the categories in a tree and brings in the customers and their orders.
