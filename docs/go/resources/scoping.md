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

`QueryFunc` takes a function of the request's context, the resource's `*model.Builder[M]` and the panel's user, which returns the narrowed builder without running it. The context carries the rest of the request, such as its locale with `i18n.Locale(ctx)`. `Products` leaves out `models.ProductStatusArchived` for anyone who isn't an admin:

::include[../../../go/examples/shop/docs/resources/scoping/admin/products.go#resources/scoping/1]{meta='title="admin/products.go"'}

The function runs on the request, for each query of the resource. The user is nil for a guest of a panel with [guest access](../users-and-access/guest-access.md), on a resource whose policy sets `GuestViewAny`. Shop's panel has no guests, so the sample reads the user's role without a check.

On a panel with [tenants](../tenancy/index.md), the builder that the function receives already keeps to the request's tenant. Add conditions to it, and the tenant's boundary stays. A member of staff who opens an archived product's URL gets a `404`, as if the product didn't exist.

## Keep all entry points consistent

The scope applies before everything else that the list reads: its search, filters, tabs, groups, counts, summaries and selections. Record pages find their record through it, and so does the [global search](../../resources/global-search.md). Writes find their records through it too: actions, bulk actions, editable cells, reorders, import updates and exports.

Related records keep to the scope of the related model's resource. It bounds a relationship field's options, a relation manager's rows and attach picker, and related entries. A submitted key outside it fails validation. A widget applies the scope to its own queries with `Context.Scope`, as [resource widgets](widgets.md#retain-scope-and-current-filters) do.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

`model.Query` starts outside the resource, and calling your function yourself adds its condition alone. `ScopedQuery(ctx)` starts where the list starts, for the user and the panel of the request on `ctx`: the tenant's records, narrowed by the function, outside the trash. `RunningOut` counts the products with fewer than ten units that the user sees:

::include[../../../go/examples/shop/docs/resources/scoping/admin/stock.go#resources/scoping/2]{meta='title="admin/stock.go"'}

For a resource that tenants own, `ScopedQuery` returns an error when `ctx` is under no tenant, as in a command that no request started, rather than a query over every tenant's records. A command or a test enters a tenant with the panel's `InTenant` first, and the jobs that it then dispatches carry the tenant.

## Distinguish filters from access

Tabs, saved views and filters hold the restrictions that a user may clear. Use them for views of the records. Put what a user must never reach in the scope, and leave the decisions about one record to the policy.

A count that matches the visible table needs the table's search and filters too, which the scope doesn't hold. [Resource widgets](widgets.md#retain-scope-and-current-filters) read them with `TableQuery()`.

## Verify isolation

Open one archived product as staff and as an admin, through the list, its URL and a write. Staff see it nowhere, and its URL and its write answer `404`. When the list hides the product and a count still includes it, the count started from `model.Query`. [Test authorization](../testing/authorization.md#check-what-each-record-allows) asserts the `404`.

## See also

- Explanation: [Tenant boundaries](../tenancy/index.md)
- How-to: [Offer another view of a resource](../../resources/lenses.md)
- Reference: [Resource definition](../../resources/definition.md#options)
- Testing: [Test resource pages and writes](../testing/resources.md)
