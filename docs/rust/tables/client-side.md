---
title: Search and sort loaded records in the browser
description: Query a bounded set of loaded model records locally while retaining server filters, tabs and access rules.
type: how-to
related:
  - tables/search
  - tables/pagination
  - tables/custom-data
  - testing/tables
prerequisites:
  - tables
filament: Client-side tables
---

Use `Table::client_side` when a whole catalog fits in one batch. Staff can search categories by name and sort by product count without waiting for a request on each change.

## Load records for local queries

In `CategoryResource`, mark the name searchable and both columns sortable. `TextColumn::count` gives the browser a number for each category. Call `client_side()` on the resulting `Table<Category>`.

::include[../../../rust/examples/shop/docs/tables/src/client_side.rs#tables/client-side/1]{meta='title="src/admin/resources/categories.rs"'}

The server checks [access and record scope](../../users-and-access/authorization.md#policies-and-scopes) and applies the tab and filters before sending records. Changing a tab or filter fetches records again. The browser handles global search, column search and sorting within those records. The URL keeps the query.

While the browser loads the code for local queries, the list shows a placeholder. Open `?search=ha` and the first rows you see already match the search. The table mounts once, so a selection made on first display survives.

## Match the displayed values

Search compares the complete input as one substring. It ignores case and accents, so `ha noi` matches **Hà Nội**. Reversing the words to `noi ha` misses it. Other values, including ISO 8601 dates, compare directly.

Include each search target in the returned columns. To search other attributes or use database indexes, choose [server search](search.md).

## Sum up the loaded records

A column's [summaries](summaries.md) cover the categories that the search leaves, which the browser sums up as it searches. The server sends no summaries of a browser table, and the browser computes each kind as the database does: an exact sum, even of a `Decimal` or of whole numbers past what a JavaScript number holds, a `Decimal`'s average rounded to its scale, and a range of text without case. While the list holds every match, the footer heads them **All categories**. A result past the cap heads them **This page**, since the browser holds one batch.

## Keep the collection bounded

`client_side()` uses `without_pagination()`. Each batch holds at most `MAX_CLIENT_SIDE_RECORDS` (1,000). You can lower the cap with `max_selectable_records`.

If the result exceeds the cap, **Next** and **Previous** load other batches. A search in the first batch can't find a category in the second. Keep queries on the server when users need results across batches.

## Resolve rejected declarations

Boot rejects grouping on a browser table. For example, adding `groups` to the category list gives this error.

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

Keep the search mode at `Contains`. Boot also rejects custom searches, custom or mapped sorts, absent search columns and selection limits above 1,000. Cursor and infinite pagination require a paginated table.

## Verify access and queries

Use [list assertions](../testing/tables.md) to check which categories the server sends each user. In a browser, open a search URL, sort by **Products** and check that both operations stay local. Then change a filter and check which records the server returns.

## See also

- How-to: [Build a table over another data source](custom-data.md)
- How-to: [Paginate and count](pagination.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test in a browser](../testing/browser-tests.md)
