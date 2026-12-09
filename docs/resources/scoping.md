---
title: Scope the records a user sees
description: Narrow every read and write of a resource to the records a user may reach, and reuse that scope in your own queries.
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

Keep a user to the records they may reach, everywhere the panel reads them: Shop's staff never see the products an admin archived.

Before you start: the resource has a policy ([Authorize a resource](authorization.md)). The policy decides what a user does with a record; the scope decides which records reach it at all.

## Narrow the resource's query

`query` receives the resource's query and the user, and returns it narrowed:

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

A member of the staff sees no archived product in the list, and its edit page answers `404`, so they can't learn that it exists. `query` builds the query without running it, which is why it isn't `async`.

## Know where the scope holds

The scope narrows every read and write of the resource:

- the list, with its search, tabs, filters, groups, counts and pages, and a selection of every record that matches;
- the View and edit pages, the record's other pages, and the lists nested under it;
- the record actions, the bulk actions and the [editable cells](../tables/editable-cells.md);
- the exports and the imports' updates;
- the [global search](global-search.md).

It also holds wherever the panel reaches the model through a relationship:

- another resource's relationship select or filter offers only the records inside it, and a write that picks one outside it fails on the field;
- a dashboard's relationship filter offers only those records;
- a relation manager over the model keeps its rows, its **Attach** picker and its writes to the scope;
- another resource's View page lists, in a relationship entry, only the records inside it;
- a [nested resource](nested-resources.md) finds its parent record within the parent resource's scope;
- an import's relationship column looks the related record up within it;
- a widget that narrows its query with `Context::scope` counts only the records inside it.

## Scope by tenant first

In a panel with [tenants](../panels/tenancy.md), the query that `query` receives already holds the request's tenant's records alone. The hook narrows them further and never widens them, so a scope can't leak one tenant's records to another. [Multi-tenancy](../panels/tenancy.md) covers how a resource says whose its records are.

## Reuse the scope in your own code

Laravel for Rust has no global scopes, so the scope lives in the resource's generated queries. A query of your own, or a model's finder such as `Product::find`, reaches every row until you narrow it. Two functions give you the resource's scope:

- `ProductResource::query(Product::query(), &user)` applies the hook alone, when it is `pub` as above;
- `ProductResource::scoped_query(&user)?` gives the records the list starts from: the tenant's, within `query`, and outside the trash.

A count for a custom page, a navigation badge or a widget then counts what the list shows:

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

`scoped_query` fails where no tenant was identified in a panel with tenants, such as in a console command.

## Offer a narrower view as a filter

A scope is the hard edge of what a user may reach. A view that a user turns on and off, such as "Only the products running low", is a filter, which the user can clear: [`QueryFilter`](../tables/query-filter.md). Tabs and saved views narrow the list the same way, inside the scope.

## Troubleshooting

### A record vanished for one user only

The scope leaves it out for them, and its pages answer `404`. Check `query` with that user's role.

### A count disagrees with the list

The count's query isn't scoped. Start it from `scoped_query(&user)?`, not from `Product::query()`.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Add widgets to a resource's pages](widgets.md)
- How-to: [Set labels, URLs and navigation](labels-and-urls.md#show-a-badge-on-the-item)
- Testing: [Test tenant isolation](../testing/tenancy.md)
