---
title: Search and sort loaded records in the browser
description: Let users search and sort a small collection locally while the server applies access rules, filters and tabs.
type: how-to
related:
  - tables/filter-basics
  - tables/tabs
  - tables/grouping
  - tables/saved-views
prerequisites:
  - tables
filament: Client-side tables
---

Shop has eight categories. Load them together so the team can look up a shelf and sort by product count without a visit for every change.

## Load records for local queries

Pass `CategoriesTable` to the categories resource's `Table` method. Mark the columns the user can search or sort and call `ClientSide` on the table.

::include[../../../go/examples/shop/docs/tables/client-side/admin/categories.go#tables/client-side/1]{meta='title="admin/categories.go"'}

The server checks access and applies the resource scope, [filters](filter-basics.md) and [tab](tabs.md). Changing a filter or tab requests another set of records. The browser handles searches and header sorts on the rows it receives and keeps the choices in the URL.

## Match the displayed values

Give the browser a column for each value it needs to search. Text matching ignores case and accents. For example, `cafe` finds **Café**. The browser looks for the complete input as one substring, so `sport pulse` won't find **Pulse Sport Earbuds**. Dates use their ISO values.

A local query can't search data the server left out. Use a server query when staff need to search related records.

## Keep the collection bounded

`ClientSide` calls `WithoutPagination`. The server sends up to 1,000 records at a time. Lower that bound with `MaxSelectableRecords`. If the list needs another batch, the previous and next controls load it from the server.

Local searches cover the active batch. For a catalog that can outgrow the limit, leave the search and sort on the server so a search can find a product on any page.

## Resolve rejected declarations

The panel checks the selection limit and the columns at boot. Remove searches on unshown fields or related records and sorts that use other columns. Use each column's own values. A cursor needs pagination.

[Grouping](grouping.md) also needs the server. Combining `Groups` and `ClientSide` on the categories table produces this error.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table: the table can't group its records in the browser: drop its Groups or ClientSide
```

## Verify access and queries

In a list test, sign in as a member of the team and check which records the server sends. In the browser, search for **Audio** and clear the search. Sort by **Products**. The URL should follow both choices without fetching the categories again. Change a server filter and check that the rows come from a fresh response.

## See also

- How-to: [Lay out filters](filter-layout.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [QueryBuilder](query-builder.md)
