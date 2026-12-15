---
title: Test tables
description: Check which records a list returns, how it orders them and what happens when the user changes the query or page.
type: how-to
related:
  - testing/resources
  - tables/filter-basics
  - tables/saved-views
  - tables/custom-data
prerequisites:
  - testing/set-up
---

Start with a [resource request](resources.md) as a member of the team. Pick records that tell you which part of the query worked. A draft with the right name tests the status filter. An active cable on the same shelf tests the search.

## Search, sort and filter the list

Send the choices in the [list URL](../tables/index.md#query-and-access). This test creates a category so the active headphones on other shelves stay out of the count.

::include[../../../go/examples/shop/docs/testing/tables/tests/products_test.go#testing/tables/1]{meta='title="tests/products_test.go"'}

`halogentest.ReadList(t, page)` checks the page against the contract and returns its table. Each assertion returns the table again, so one chain covers the columns, the filters, the records and their number. A record is named by its route key, a slug for a product and an ID for an order's item. `AssertCanSeeTableRecords` checks that the records are on the page, whatever their position. Use `AssertProp` on a particular position to check the order, with an explicit sort when search relevance can vary by database.

| Query | What to check |
|---|---|
| `search=headphones` | The name matches the requested text. |
| `sort=-name` | Solo comes before Aria. |
| `sort=customer__name` | Orders follow the related customer's name. |
| `filter[status]=active` | A matching draft stays out. |
| `filter[category]=5` | Only products in category 5 qualify. |
| `filter[low_stock]=true` | Shop's named filter keeps products with fewer than ten units. |
| `per_page=25&page=2` | The page starts after the first 25 matches. |

A list whose table loads after the page has no records in its first response, and `ReadList` fails with that reason. Pass the response through `halogentest.LoadTable(t, response)`, which requests the deferred props and returns the original response when the records are already there, and read the list from what it returns.

## Open a tab, a group or a sort of several levels

Check the accepted choices on the response as well as the records. Halogen drops a sort the table doesn't offer.

| Request | Response |
|---|---|
| `tab=pending` | `query.tab` names the open [tab](../tables/tabs.md), apart from the filters: the table's default tab, or its first, for a name that isn't one of its tabs, and `null` on a table without tabs. |
| `group=-status` | `query.group` gives the [group](../tables/grouping.md) and direction. The `groups` prop describes the spans on this page. |
| `sort=-status,placed_at` | `query.sort` lists the accepted levels in priority order. |
| `search_columns[email]=mai` | `query.searchColumns.email` holds the text on a table that offers individual email search. |

Only `tab` opens a tab. A `filter[tab]` is a filter like any other, which a table without a filter named `tab` drops. Groups order the records first. The sort levels order records within each group. Halogen considers the first five distinct sort names.

## Count the records

`AssertCountTableRecords` checks the paginator's total when the list counts one. With [simple or cursor pagination](../tables/pagination.md), it counts the records on this page.

Test a count limit on both sides of the threshold. On page one, a limit of 10,000 gives a total of 10,001 when there are more matches. Narrow the search below that limit and check the exact total.

## Filter with a custom filter or the query builder

Use the [form filter's](../tables/query-filter.md#schema) name and field names in the URL, as in `filter[price][min]=100`. Check the chips in `filterIndicators` and the records they describe. Form values that the fields' rules refuse leave the filter inactive.

For a [query builder](../tables/query-builder.md), include each rule's position. Shop's orders list accepts `filter[builder][0][constraint]=shipped_at&filter[builder][0][operator]=is_filled.inverse`. The suffix negates the test, so orders awaiting shipment pass.

In an **or** block, include both the alternative's position and the rule's position, as in `filter[builder][1][or][0][0][constraint]`. Try an unknown constraint, an unsupported operator or a tree over the configured limits. The whole tree should be inactive.

## Test saved views

Start with `orders := halogentest.ResourceAt("/admin/orders")`. Pass `orders.SaveView` the test, browser and a `halogentest.View` with a name and query string without the leading `?`. Set `Layout`, `Shared` or `IsDefault` when the test needs them. A view starts private.

Read the menu with `halogentest.SavedViews` or find one entry by name with `halogentest.SavedView`. Check ownership and `State.Layout`. Use the ID with `UpdateView` and `DeleteView`. A colleague can apply a [shared view](../tables/saved-views.md#share-views-with-the-team) but gets `404` on either write. Sharing without permission returns `403`.

Check for `422` on an empty name, a name over 255 characters, a query over 8,000 characters or an invalid layout. For a default view, visit the bare list URL with redirects disabled to check the destination. An explicit query or a partial reload keeps its own state.

## Test a table from another source

Give the [shipping rates page](../tables/custom-data.md) three services at the same price. With two rows per page, the tie crosses a page boundary. The test requests descending prices. The service names should still run in ascending order within the tie.

::include[../../../go/examples/shop/docs/testing/tables/tests/shipping_rates_test.go#testing/tables/3]{meta='title="tests/shipping_rates_test.go"'}

Booting the panel checks the source's capabilities. The requests exercise the page's `table` query parameters and the source's `Records` method together. Check the total across both pages and the first service when the user leaves the sort to the table.

## Test the global search

Send `halogentest.GlobalSearch(browser, "/admin", term)` and pass the response to `halogentest.AssertGlobalSearch`. It checks the result groups against the contract. Use `AssertGlobalSearchGroup` for the resource slug and `AssertGlobalSearchResultURL` for the destination of a record.

Repeat the search as a user with narrower access. Use `AssertGlobalSearchResultMissing` for a record outside their scope and `AssertGlobalSearchGroupMissing` for a resource they can't list.

## See also

- Testing · [Test authorization](authorization.md)
- Explanation · [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference · [Query strings and saved-view state](../../shared/query.md)
