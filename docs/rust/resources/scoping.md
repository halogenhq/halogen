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

Hide archived products from staff across the panel, including at bookmarked record URLs. Apply the restriction to the resource query. Its [policy](authorization.md) still decides which operations users can perform on the remaining records.

## Narrow the base query

In `ProductResource::query`, use `Builder::when` to exclude `ProductStatus::Archived` for anyone who isn't an admin. Return the builder without running it.

::include[../../../rust/examples/shop/src/docs/resources/scoping.rs#resources/scoping/1]{meta='title="src/admin/resources/products.rs"'}

This synchronous hook receives the tenant's query on a tenant panel. Keep that builder so the tenant restriction survives. A staff member who opens an archived product gets `404`.

## Keep all entry points consistent

The scope applies before list searches, filters, tabs, groups, counts and selections. Halogen also uses it to find records for actions, bulk writes, editable cells, import updates and exports.

The related resource scopes relationship options, manager rows, attach pickers and related entries. An inaccessible submitted key fails validation. In widgets, apply the scope with `Context::scope`.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

Count products with fewer than ten units by starting with `ProductResource::scoped_query(user)?`. The `running_out` helper then adds the stock condition and awaits the count.

::include[../../../rust/examples/shop/src/docs/resources/scoping.rs#resources/scoping/2]{meta='title="src/admin/stock.rs"'}

`Product::query()` starts outside the resource. Calling the hook directly adds only its own predicate. The resource helper also applies tenant ownership and excludes trashed rows. In a tenant panel, jobs and commands must identify a tenant before calling it.

## Distinguish filters from access

Use tabs, saved views and filters for restrictions the user can clear. Put [access boundaries](../concepts/authorization.md) in the scope. A count that should match the visible table also needs the current filters and search. [Resource widgets](widgets.md) can read that state.

## Verify isolation

Try the same archived product as staff and as an admin. Check the list, direct URLs and writes. If the list hides the product but the count includes it, look for a raw model query in the count.

## See also

- Testing: [Test authorization](../testing/authorization.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
