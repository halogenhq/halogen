---
title: Open pages to guests
description: Let visitors who haven't logged in read the lists and View pages that policies taking Option<&User> allow them, while everything else stays for users.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - resources/view-page
  - core-concepts/authorization
prerequisites:
  - core-concepts/authorization
---

Let visitors read some of a panel's records without an account, such as the shop's catalog of active products, while the rest of the panel stays behind the login.

![The catalog list as a guest sees it: product names, categories and prices, with no actions, and a Log in link where the user menu sits](/previews/users-and-access/guest-access.png)

Before you start: read [Authorization](../core-concepts/authorization.md). A guest goes through the same policies as a user, with `None` in place of the user.

## Let guests in through the policy

`guest_access()` lets guests open the lists and View pages of the resources whose policies let a guest in. As in Laravel's policies, the type of the user argument decides:

- a policy method that takes `&User` denies a guest without running;
- a method that takes `Option<&User>` runs for a guest with `None`.

Shop's public catalog lists every active product to anyone, while only an admin changes it:

```rust,standalone_crate {title="src/admin/resources/catalog.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;
use laravel::db::Builder;

use crate::models::{Category, Product, ProductStatus, User};

/// What anyone may read of the catalog: the active products, logged in or not.
pub struct CatalogPolicy;

#[policy]
impl CatalogPolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
        true
    }

    pub fn view(_user: Option<&User>, product: &Product) -> bool {
        product.status == ProductStatus::Active
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _product: &Product) -> bool {
        user.is_admin()
    }
}

#[halogen::resource(
    model = Product,
    policy = CatalogPolicy,
    slug = "catalog",
    view = true,
    record_title_attribute = Product::name
)]
impl CatalogResource {
    /// Guests and the staff read the active products; admins see every product.
    fn query(query: Builder<Product>, user: Option<&User>) -> Builder<Product> {
        query.when(!user.is_some_and(User::is_admin), |query| {
            query.filter(Product::status.eq(ProductStatus::Active))
        })
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            TextEntry::relationship(Product::category, Category::name).label("Category"),
            TextEntry::new(Product::price).money("USD"),
            TextEntry::new(Product::description).html(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable().sortable(),
            TextColumn::relationship(Product::category, Category::name).label("Category"),
            TextColumn::new(Product::price).money("USD").sortable(),
        ))
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).guest_access()
}
# fn main() {}
```

A guest lists the records with a `view_any` that takes `Option<&User>`, and opens their View page with a `view` that takes one, on a resource with `view = true`. Every other resource of the panel, whose policy takes `&User`, stays closed to them.

## Scope what a guest reaches

The rule holds all the way down: each hook that reads records runs for a guest only when it takes `Option<&User>`.

- **Records.** A resource's `query`, and its `#[filter]`, `#[search]`, `#[tab]` and `#[ternary]` methods, run for a guest with `None` when they take `Option<&User>`. One that takes `&User` reaches no record for a guest, so a scope that needs a user never widens for one. A [record store](../resources/record-stores.md) reads for a user, so it shows a guest nothing.
- **What shows of them.** A column's `visible_when` and an entry's `visible_to` show to a guest only through a method that takes `Option<&User>`.
- **The list** is read-only: its rows offer no action and no selection, its header no action, and it has no saved views, no widgets, and no relationship filter, whose options would be records of another resource.
- **The View page** shows the resource's infolist as a guest may see it on the record, lazy sections included, with no action, relation manager, widget, activity or discussion. A resource without an infolist shows its form read-only, each field as a guest may see it.

## What a guest's panel looks like

- **The sidebar** lists the resources a guest may list, outside clusters, and the links whose `visible` takes `Option<&User>` and allows them. A link whose `url_using` builds its URL for a user doesn't show, nor do pages, clusters or a [navigation of each user](../panels/navigation.md), which needs a user.
- **Log in** sits where the user menu would, and leads to the login page. A guest has no bell, and their command palette lists pages and no records.

Every other page, the dashboard and the create and edit pages among them, sends a guest to the login page, as does a list or record that the policy refuses them, and returns them there once they log in. A request that expects JSON gets the refusal itself.

A logged-in user goes through the panel's [access rule](panel-access.md) and its gates as on any panel. The panel's `auth_middleware` runs for guests on the lists and View pages too.

## Limits

A panel with [tenants](../panels/tenancy.md) answers its pages under a tenant, which a guest doesn't belong to, so it can't open pages to guests. The boot fails with both:

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Guests read; they never write. For a public form, such as a contact form, use a page of your application.

## Test it

A request without `acting_as` is a guest's:

```rust,no_run,test_harness {title="tests/catalog.rs"}
use app::admin::resources::OrderResource;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_never_see_the_orders(app: Application) -> laravel::Result<()> {
    app.halogen().index::<OrderResource>().await.assert_redirect_to("/admin/login");
    Ok(())
}
```

`app.halogen().index::<CatalogResource>().await.assert_ok()` checks that a guest lists the catalog the same way.

## See also

- Reference: [Policy methods](policies.md#guests)
- How-to: [Scope the records a user sees](../resources/scoping.md)
- How-to: [Add a View page](../resources/view-page.md)
- Concept: [Authorization](../core-concepts/authorization.md)
