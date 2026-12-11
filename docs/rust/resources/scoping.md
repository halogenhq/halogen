---
title: Scope the records a user sees
description: Restrict resource reads and writes with a query scope, and reuse its tenant and trash boundaries in custom queries.
type: how-to
related:
  - resources/authorization
  - resources/widgets
  - tenancy
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: getEloquentQuery
---

Restrict the records available to resource operations with a query hook. A scope establishes the boundary inside which policies authorize individual operations.

Read [Authorization](../concepts/authorization.md) and [authorize the resource](authorization.md) before adding per-user record restrictions.

## Narrow the base query

Return a builder without executing it. This catalog scope hides archived products from staff:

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

The hook is synchronous. An excluded product disappears from List and returns `404` at its record URLs. A tenant panel supplies a query already narrowed to the tenant; the hook adds conditions within that boundary.

## Keep all entry points consistent

The resource uses the scope for lists, searches, filters, tabs, groups, counts, matching selections and record lookups. Writes find records through it too: actions, bulk operations, editable cells, import updates and exports.

Related resources supply the scope for relationship options, manager rows, attach pickers and related entries. Submitting an inaccessible relationship value fails validation. Widgets apply scopes explicitly through `Context::scope`.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

`Model::query()` doesn't inherit the resource boundary. Start custom counts from the resource helper:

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

`scoped_query` includes tenant ownership, the query hook and trash exclusion. Calling the hook directly applies only the hook. In a tenant panel, the helper fails without identified tenant context; jobs and commands must establish the intended tenant.

## Distinguish filters from access

Tabs, saved views and query filters are user-selectable restrictions inside the scope. Use them for views a user can clear. Use a scope for records they must never reach.

A summary matching List also needs its selected filters and search; scope alone represents access, not the current table view. [Resource widgets](widgets.md) exposes table state for that purpose.

## Verify isolation

Test an accessible key and a key outside the boundary through reads and writes. A record missing for only one persona often reflects its query hook; a mismatched count often comes from a raw model query.


## See also

- Testing: [Test authorization](../testing/authorization.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
