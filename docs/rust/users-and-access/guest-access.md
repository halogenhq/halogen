---
title: "Open pages to guests"
description: Expose explicitly authorized resource lists and View pages to visitors without a session.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - resources/view-page
  - concepts/authorization
prerequisites:
  - concepts/authorization
---

Publish a read-only catalog through the resource's policies while keeping writes behind authentication. Start with [policy methods](policies.md) and a resource with a View infolist.

## Declare guest-readable policies

Enable `guest_access()` on the panel and accept `Option<&User>` in the intended read policies:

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

A method taking `&User` denies guests without running. A nullable method runs with `None`; decide explicitly which records and fields it allows. Resource query, search, filter and tab hooks follow the same rule. Scope active catalog items in the query as well as allowing the list.

## Keep public reads limited

Guests can open allowed lists and View pages. They receive no actions, selections, saved views, widgets or relationship-filter record choices. Other pages, including the dashboard, redirect to login. Store-backed resources require a user and show guests nothing.

A View page needs an infolist. Field and entry visibility abilities must also admit `None` where public data is intended. Inspect the serialized props: hiding a control visually doesn't protect a value sent to the browser.

## Keep tenant panels authenticated

Guests cannot identify membership. Combining guest access and tenants fails boot:

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Serve a public catalog in a separate non-tenant panel if that is the application's intended boundary. Do not choose a tenant on behalf of an unauthenticated visitor through a user policy.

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

Test the public resource as a guest, then test a protected resource's redirect. Verify out-of-scope records return `404`, denied fields are omitted, and writes still require authentication. A public list is a deliberate read surface, so keep its query and displayed values narrow.


## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- How-to: [Scope resource records](../resources/scoping.md)
- Testing: [Test authorization](../testing/authorization.md)
