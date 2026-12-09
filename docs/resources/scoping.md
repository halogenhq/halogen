---
title: Scope the records a user sees
description: Restrict resource reads and writes with a query scope, and reuse its tenant and trash boundaries in custom queries.
type: how-to
related:
  - resources/authorization
  - panels/tenancy
  - tables/query-filter
  - testing/authorization
prerequisites:
  - core-concepts/authorization
filament: getEloquentQuery
---

Limit every resource operation to the records the user is allowed to reach.

Before you start: [Authorize a resource](authorization.md) covers operation-level checks. A scope determines which records are available for those checks.

## Narrow the resource's query

Return a narrowed builder from `query`. Shop's staff can work with active and draft products while archived products remain accessible to admins:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    /// Archived products are the admins' to see: to the staff they don't exist.
    pub fn query(query: Builder<Product>, user: &User) -> Builder<Product> {
        query.when(!user.is_admin(), |query| {
            query.filter(Product::status.ne(ProductStatus::Archived))
        })
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The hook constructs a query without executing it, so it is synchronous. An archived product disappears from the staff list and answers `404` at its record URLs.

## Know where the scope holds

Resource reads share this boundary: lists, searches, filters, tabs, groups, counts, matching selections, record pages and [nested parents](nested-resources.md). Writes find their records inside it too, including actions, bulk actions, [editable cells](../tables/editable-cells.md), import updates and exports. [Global search](global-search.md) searches the same records.

Relationships use the related model's resource scope. It limits select and filter options, manager rows and attach pickers, relationship entries, and import lookups. A submitted relationship value outside that scope fails validation. Widgets apply the boundary through `Context::scope`.

## Scope by tenant first

A panel with [tenants](../panels/tenancy.md) supplies a query already restricted to the request's tenant. Your hook adds conditions inside that boundary.

## Reuse the scope in your own code

Model queries don't inherit a resource's scope. `Product::find` and `Product::query()` can reach rows outside it. Use `ProductResource::scoped_query(&user)?` for a query that includes tenant ownership, the resource's hook and exclusion of trashed records:

```rust,standalone_crate {title="src/admin/stock.rs"}
# use app::*;
use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

/// The products the user sees that are running out.
pub async fn running_out(user: &User) -> laravel::Result<u64> {
    ProductResource::scoped_query(user)?
        .filter(Product::stock.lt(10))
        .count()
        .await
}
# fn main() {}
```

Calling a public `ProductResource::query(Product::query(), &user)` applies only that hook. It doesn't add tenant ownership or trash handling. In a tenant panel, `scoped_query` fails when no tenant has been identified, such as in a console command without tenant context.

## Offer a narrower view as a filter

Use a [`QueryFilter`](../tables/query-filter.md), tab or saved view for a condition the user can clear. Those conditions narrow the list inside the scope; they don't change the access boundary.

## Troubleshooting

### A record vanished for one user only

Check the conditions `query` adds for that user's role. A record outside them also answers `404` on its pages.

### A count disagrees with the list

Build the count from `scoped_query(&user)?` and apply any table filters the count should follow.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Add widgets to a resource's pages](widgets.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md#show-a-badge-on-the-item)
- Testing: [Test tenant isolation](../testing/tenancy.md)
