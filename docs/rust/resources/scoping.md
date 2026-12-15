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

Hide archived products from staff across the panel, bookmarked record URLs included. Put the restriction in the resource's query. Its [policy](authorization.md) still decides what users may do with the records that remain.

## Narrow the base query

`ProductResource::query` takes the builder, the user and the registration's configuration. With `Builder::when`, it leaves out `ProductStatus::Archived` for anyone who isn't an admin, and returns the builder without running it.

::include[../../../rust/examples/shop/docs/resources/src/scoping.rs#resources/scoping/1]{meta='title="src/admin/resources/products.rs"'}

The hook receives the user as `Option<&User>`: a guest of a panel with [guest access](../users-and-access/guest-access.md) is `None`. A resource that no guest reaches returns `halogen::reaches_nothing(query)` for one, as this one does. On a panel with tenants, the hook receives the tenant's query, so keep that builder and the tenant's restriction stays. A member of staff who opens an archived product gets a `404`.

## Keep all entry points consistent

The scope applies before the list's searches, filters, tabs, groups, counts and selections. Halogen also finds the records of actions, bulk writes, editable cells, import updates and exports through it.

The related resource's scope bounds relationship options, a manager's rows, attach pickers and related entries, and a submitted key out of reach fails validation. A widget applies the scope with `Context::scope`.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

Count the products with fewer than ten units from `ProductResource::scoped_query(user)?`. The `running_out` helper adds the stock's condition and awaits the count.

::include[../../../rust/examples/shop/docs/resources/src/scoping.rs#resources/scoping/2]{meta='title="src/admin/stock.rs"'}

`Product::query()` starts outside the resource, and calling the hook adds its own condition alone. `scoped_query` adds the tenant's ownership and leaves out trashed rows too. On a panel with tenants, a job or a command identifies a tenant before it calls it.

## Distinguish filters from access

Tabs, saved views and filters hold the restrictions that the user may clear. [Access boundaries](../concepts/authorization.md) go in the scope. A count that matches the visible table needs the current filters and search too, which [resource widgets](widgets.md) read.

## Verify isolation

Open one archived product as staff and as an admin, through the list, a direct URL and a write. When the list hides the product and a count includes it, look for a raw model query in the count.

## See also

- Testing: [Test authorization](../testing/authorization.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
