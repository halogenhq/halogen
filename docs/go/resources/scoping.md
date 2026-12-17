---
title: Scope the records a user sees
description: Restrict resource reads and writes with a query scope, and reuse its tenant and trash boundaries in your own queries.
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

Restrict the records available to resource operations with a query function. A scope establishes the boundary inside which policies authorize individual operations.

Read [Policies and record scopes](../concepts/authorization.md) and [authorize the resource](authorization.md) before adding per-user record restrictions.

## Narrow the base query

`QueryFunc` takes a function of the request's context, the list's `*model.Builder` and the panel's user, and returns the narrowed builder without running it. The context gives what else the request holds, such as its locale with `i18n.Locale(ctx)`. This catalog scope hides archived products from staff:

::include[../../../go/examples/shop/docs/resources/scoping/admin/products.go#resources/scoping/1]{meta='title="admin/products.go"'}

The function runs on the request, for each query the resource starts. An excluded product disappears from List and returns `404` at its record URLs. A tenant panel supplies a query already narrowed to the tenant; the function adds conditions within that boundary.

## Keep all entry points consistent

The resource uses the scope for lists, searches, filters, tabs, groups, counts, summaries, matching selections and record lookups. Writes find records through it too: actions, bulk operations, editable cells, reorders, import updates and exports. Global search reads through it as well.

Related resources supply the scope for relationship options, manager rows and related entries. Submitting an inaccessible relationship value fails validation. Widgets apply scopes explicitly through `Context.Scope`.

## Reuse the scope in application queries [#reuse-the-scope-in-your-own-code]

`model.Query` doesn't inherit the resource boundary. Start custom counts from the resource's `ScopedQuery`:

::include[../../../go/examples/shop/docs/resources/scoping/admin/stock.go#resources/scoping/2]{meta='title="admin/stock.go"'}

`ScopedQuery` includes tenant ownership, the query function and trash exclusion, for the user and the panel of the request on `ctx`. Calling your function directly applies only the function. For a resource that tenants own, `ScopedQuery` returns an error when `ctx` is under no tenant, as in a command that no request started, rather than a query over every tenant's records. Jobs and commands enter the intended tenant with the panel's `InTenant` first.

## Distinguish filters from access

Tabs, saved views and query filters are user-selectable restrictions inside the scope. Use them for views a user can clear. Use a scope for records they must never reach.

A summary matching List also needs its selected filters and search; scope alone represents access, not the current table view. [Resource widgets](widgets.md) exposes table state for that purpose.

## Verify isolation

Test an accessible key and a key outside the boundary through reads and writes. A record missing for only one persona often reflects its query function; a mismatched count often comes from a query started with `model.Query`.

## See also

- Testing: [Test authorization](../testing/authorization.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
