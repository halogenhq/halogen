---
title: Open pages to guests
description: Open resource lists and View pages to guests through policies that accept an optional user.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - resources/view-page
  - core-concepts/authorization
prerequisites:
  - core-concepts/authorization
---

Open selected resource lists and View pages to visitors without accounts, while keeping writes behind authentication.

Before you start: read [Authorization](../core-concepts/authorization.md). Guest-aware policies receive `None` instead of an authenticated user.

## Admit guests through resource policies

Enable `Panel::guest_access()` and define read policies taking `Option<&User>`. This example opens an active-product catalog to visitors and reserves writes for admins:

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

`view_any` permits the list; `view` permits individual records on a resource with `view = true`. A policy accepting `&User` refuses guests without running, so other resources remain protected unless their policies explicitly admit an optional user.

## Scope the records and values guests can read

A resource's `query`, `#[filter]`, `#[search]`, `#[tab]` and `#[ternary]` methods run with `None` when they accept `Option<&User>`. A method requiring `&User` yields no records for a guest. A [record store](../resources/record-stores.md) likewise exposes no records because it requires a user.

Use guest-aware abilities for a column's `visible_when` or an entry's `visible_for`. The same argument rule controls whether guests can see their values.

Guest lists omit row and header actions, selection, saved views, widgets and relationship filters. Guest View pages render only the permitted infolist, including lazy sections. They omit actions, relation managers, widgets, activity and discussions. An infolist is required: the page refuses the request rather than falling back to a form.

## Configure guest navigation

The sidebar lists resources guests may list, outside clusters. Navigation links appear only when their `visible` ability admits an optional user. Links using a user-dependent `url_with` are omitted, as are pages, clusters and [per-user navigation](../panels/navigation.md).

**Log in** replaces the user menu. Guests have no notification bell, and their command palette lists pages without record results.

Dashboard, Create, Edit and other protected routes redirect guests to login. A denied list or View page redirects a normal browser visit to panel login when that login is enabled, preserving the intended page. Missing records remain `404`. JSON requests receive the refusal directly.

After login, the [panel access rule](panel-access.md) and account gates apply. The panel's `auth_middleware` also runs on guest list and View requests.

## Keep guest reads separate from tenant pages

Guests have no tenant membership. A panel cannot combine guest access with [tenancy](../panels/tenancy.md); the boot check reports:

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Guest access permits reads alone. Put public write forms, such as a contact form, on application routes.

## Test guest requests

Omit `acting_as` to send a guest request. This test checks that Shop's orders remain protected:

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

For the catalog example, use `app.halogen().index::<CatalogResource>().await.assert_ok()` to check the permitted list.

## See also

- Reference: [Policy methods](policies.md#guests)
- How-to: [Scope the records a user sees](../resources/scoping.md)
- How-to: [Add a View page](../resources/view-page.md)
