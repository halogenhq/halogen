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

`ClientSide` suits a catalog that fits in one batch. Staff search the categories by name and sort them by product count without a request on each change.

## Load records for local queries

In the categories' `Table`, mark the name searchable and both columns sortable. `table.NewCountTextColumn` gives the browser a number for each category. Call `ClientSide` on the table.

::include[../../../go/examples/shop/docs/tables/client-side/admin/categories.go#tables/client-side/1]{meta='title="admin/categories.go"'}

The server checks [access and the record scope](../../users-and-access/authorization.md#policies-and-scopes), and applies the [tab](tabs.md) and the [filters](filter-basics.md) before it sends the records. Changing a tab or a filter fetches the records again. The browser runs the table's search, each column's search and the sort over those records, and the URL keeps the query.

While the browser loads the code for local queries, the list shows a placeholder. Open `?search=ha`, and the first rows on screen already match the search. The table mounts once, so a selection made on first display survives.

## Match the displayed values

The search compares the complete input as one substring. It ignores case and accents, so `ha noi` matches **Hà Nội**, and `noi ha` misses it. Other values, ISO 8601 dates included, compare as they are.

Show each value that the search looks in as a column. To search other columns or a related record, or to use the database's indexes, keep the [search on the server](search.md).

## Sum up the loaded records

A column's [summaries](summaries.md) cover the categories that the search leaves, which the browser sums up as it searches. The server sends no summaries of a browser table, and the browser computes each kind as the database does: an exact sum, even of whole numbers past what a JavaScript number holds, and a range of text without case. While the list holds every match, the footer heads them **All categories**. A result past the cap heads them **This page**, since the browser holds one batch.

## Keep the collection bounded

`ClientSide` calls `WithoutPagination`, so each batch holds at most `MaxSelectableRecords`, 1,000 by default, which is the most a browser table takes. `MaxSelectableRecords` lowers the cap.

When the result exceeds the cap, **Next** and **Previous** load the other batches. A search in the first batch can't find a category in the second, so keep the queries on the server when users need results across batches.

## Resolve rejected declarations

A browser table takes no groups. Adding `Groups` to the categories' table fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table: the table can't group its records in the browser: drop its Groups or ClientSide
```

The boot refuses a `SearchMode` other than `Contains`, a `SearchFunc`, a search in a related record's column or in a column that no column shows, a computed column's `SortableBy` and a `MaxSelectableRecords` above 1,000. Cursor pages and infinite scrolling need a paginated table, so they fail the boot too.

## Verify access and queries

In a list test, sign in as a member of the team and check which categories the server sends, with the [list's assertions](../testing/tables.md). In a browser, search for **Audio**, clear the search and sort by **Products**: the URL follows both without fetching the categories again. Then change a filter, and check that the rows come from a fresh response.

## See also

- How-to: [Search a table](search.md)
- How-to: [Build a table over another data source](custom-data.md)
- How-to: [Paginate and count](pagination.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test in a browser](../testing/browser-tests.md)
