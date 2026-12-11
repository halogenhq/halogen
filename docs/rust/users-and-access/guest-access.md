---
title: "Open pages to guests"
description: Show the lists and View pages that a resource's policies allow to visitors who haven't logged in.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - resources/view-page
  - concepts/authorization
prerequisites:
  - concepts/authorization
---

Publish a read-only catalog through a resource's policies, and keep every write behind a login. A guest opens the lists and View pages that the policies allow them, and finds a **Log in** link where the user menu sits. Start from the resource's [policy methods](policies.md).

## Declare guest-readable policies

Add `guest_access()` to the panel, and take `Option<&User>` in the policy methods that a guest may pass:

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

    pub fn view(user: Option<&User>, product: &Product) -> bool {
        user.is_some_and(User::is_admin) || product.status == ProductStatus::Active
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
use halogen::Panel;
use halogen_react::React;

use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .guest_access()
        .resource::<CatalogResource>()
}
# fn main() {}
```

A method that takes `&User` denies a guest without running. A method that takes `Option<&User>` runs with `None`, so decide there which records and fields a guest reads. The resource's query, search, filter and tab hooks follow the same rule: scope the catalog to its active products in the query as well as allowing the list.

## Keep public reads limited

A guest opens the lists and View pages that the policies allow, with no action, selection, saved view, widget or relationship filter, whose choices would be records. Any other page, the dashboard included, sends them to log in, and a request that asks for JSON is refused instead. A resource backed by a store reads for a user only, so it shows a guest nothing.

The View page shows a guest the resource's infolist, or else its form, read-only. Each field and entry shows when its `visible_for` admits `None`. A relationship select shows the labels of the records that the related resource's policy lets a guest list, and no label from a resource that a guest may not list. Read the page's props as a guest: a value that the browser receives is public, whatever the page draws.

## A way in for guests

Where the user menu sits for a user, a guest finds a **Log in** link to the panel's login page: at the end of the bar above the page, or at the sidebar's foot in a panel without that bar. The link goes to the panel's own login page, or, for a panel without one, to the panel's path, from which your application's login page, marked `#[laravel::auth::page(login)]`, takes the guest and returns them once they log in.

## Keep tenant panels authenticated

A guest belongs to no tenant, so a panel with tenants and guest access fails the boot:

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Serve a public catalog from a panel of its own without tenants when that's the boundary your application wants. Never choose a tenant for a visitor who hasn't logged in.

## Test public and protected endpoints

```rust,no_run,test_harness {title="tests/catalog.rs"}
use app::admin::resources::OrderResource;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_never_see_the_orders(app: Application) -> laravel::Result<()> {
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

Test the public resource as a guest, then a protected resource's redirect to the login page. Check that a record outside the query's scope is a `404`, that a field a guest may not see is missing from the props, and that every write still needs a login. A public list is a read surface you chose, so keep its query and the values it shows narrow.

## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- How-to: [Scope resource records](../resources/scoping.md)
- Reference: [View page](../resources/view-page.md)
- Testing: [Test authorization](../testing/authorization.md)
