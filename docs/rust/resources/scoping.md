---
title: Scope the records a user sees
description: Restrict a resource's reads and writes with a query scope, and reuse its tenant and trash boundaries in your own queries.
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

Hide archived products from the staff everywhere in the panel, bookmarked record URLs included. The restriction goes in the resource's [scope](../concepts/authorization.md): the query that every read and write of its records keeps to. The resource's [policy](authorization.md) then decides what each user may do with the records that remain.

## Narrow the base query

`ResourceHooks::query` takes the resource's builder, the user and the registration's [configuration](../../resources/labels-and-urls.md#register-a-configured-resource), and returns the narrowed builder without running it. `ProductResource` leaves out `ProductStatus::Archived` for anyone who isn't an admin, with Laravel Rust's `Builder::when`:

::include[../../../rust/examples/shop/docs/resources/src/scoping.rs#resources/scoping/1]{meta='title="src/admin/resources/products.rs"'}

The user is an `Option<&User>`. A guest of a panel with [guest access](../users-and-access/guest-access.md) is `None`, and a resource that no guest may reach returns `halogen::reaches_nothing(query)` for one, as this one does.

On a panel with [tenants](../tenancy/index.md), the builder that the hook receives already keeps to the request's tenant. Add conditions to it, and the tenant's boundary stays. A member of staff who opens an archived product's URL gets a `404`, as if the product didn't exist.

## Keep all entry points consistent

The scope applies before everything else that the list reads: its search, filters, tabs, groups, counts, summaries and selections. Record pages find their record through it, and so does the [global search](../../resources/global-search.md). Writes find their records through it too: actions, bulk actions, editable cells, reorders, import updates and exports.

Related records keep to the scope of the related model's resource. It bounds a relationship field's options, a relation manager's rows and attach picker, and related entries. A submitted key outside it fails validation. A widget applies the scope to its own queries with `Context::scope`, as [resource widgets](widgets.md#retain-scope-and-current-filters) do.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

`Product::query()` starts outside the resource, and calling `ProductResource::query` yourself adds its condition alone. `ProductResource::scoped_query(user)` starts where the list starts: the tenant's records, narrowed by the hook, outside the trash. The `running_out` helper counts the products with fewer than ten units that the user sees:

::include[../../../rust/examples/shop/docs/resources/src/scoping.rs#resources/scoping/2]{meta='title="src/admin/stock.rs"'}

`scoped_query` narrows under the configuration's default value, the one that `Panel::resource` registers. For a resource that tenants own, it fails unless a tenant is identified: inside a request under a tenant, or in a job that such a request dispatched. A nested resource and a relation manager have no `scoped_query`.

## Distinguish filters from access

Tabs, saved views and filters hold the restrictions that a user may clear. Use them for views of the records. Put what a user must never reach in the scope, and leave the decisions about one record to the policy.

A count that matches the visible table needs the table's search and filters too, which the scope doesn't hold. [Resource widgets](widgets.md#retain-scope-and-current-filters) read them with `table_query()`.

## Verify isolation

Open one archived product as staff and as an admin, through the list, its URL and a write. Staff see it nowhere, and its URL and its write answer `404`. When the list hides the product and a count still includes it, the count started from `Product::query()`. [Test authorization](../testing/authorization.md#check-what-each-record-allows) asserts the `404`.

## See also

- Explanation: [Tenant boundaries](../tenancy/index.md)
- How-to: [Offer another view of a resource](../../resources/lenses.md)
- Reference: [Resource definition](../../resources/definition.md#options)
- Testing: [Test resource pages and writes](../testing/resources.md)
