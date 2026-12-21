---
title: Test tables
description: Check which records a list returns, how it orders them and what happens when the user changes the query or page.
type: how-to
related:
  - testing/resources
  - tables/filters
  - tables/saved-views
  - tables/custom-data
prerequisites:
  - testing/set-up
---

Start with a [resource request](resources.md) as a member of the team. Pick records that tell you which part of the query worked. A draft with the right name tests the status filter, and an active cable on the same shelf tests the search. A correct count alone can't tell you whether the right products appeared.

## Search, sort and filter the list

Send the choices in the [list URL](../../tables/index.md#query-and-access). This test creates a category, so the active headphones on other shelves stay out of the count.

::include[../../../go/examples/shop/docs/testing/tables/tests/products_test.go#testing/tables/1]{meta='title="tests/products_test.go"'}

`halogentest.ReadList(t, page)` checks the page against the contract and returns its table. Each assertion returns the table again, so one chain covers the columns, the filters, the records and their number. A record is named by its route key, a slug for a product and an ID for an order's item.

`AssertCanSeeTableRecords` checks that the records are on the page, whatever their position. Use `AssertProp` on a position to check the order, with an explicit sort when search relevance can vary by database.

| Query | What to check |
|---|---|
| `search=headphones` | The name matches the requested text. |
| `sort=-name` | Solo comes before Aria. |
| `sort=customer__name` | Orders follow the related customer's name. |
| `filter[status]=active` | A matching draft stays out. |
| `filter[category]=5` | Only products in category 5 qualify. |
| `filter[low_stock]=true` | Shop's named filter keeps products with fewer than ten units. |
| `per_page=25&page=2` | The page starts after the first 25 matches. |

A list whose table loads after the page has no records in its first response, and `ReadList` fails with that reason. Pass the response through `halogentest.LoadTable(t, response)`, then read the list from what it returns. It requests the deferred props, or returns the response as it is when the records are already there.

## Open a tab, a group or a sort of several levels

Check the choices that the server accepted, as well as the records. Halogen drops a sort that the table doesn't offer.

| Request | Response |
|---|---|
| `tab=pending` | `query.tab` names the open [tab](../../tables/saved-views.md#tabs), apart from the filters. A name that isn't one of the tabs opens the table's default tab, or its first. A table without tabs answers `null`. |
| `group=-status` | `query.group` gives the [group](../../tables/grouping.md) and its direction. The `groups` prop describes the spans on this page. |
| `sort=-status,placed_at` | `query.sort` lists the accepted levels in priority order. |
| `search_columns[email]=mai` | `query.searchColumns.email` holds the text on a table that offers [the email column's own search](../../tables/search.md). |

Only `tab` opens a tab. A `filter[tab]` is a filter like any other, which a table without a filter named `tab` drops. Groups order the records first, and the sort levels order the records within each group. Halogen reads the first five distinct sort names.

## Count the records

`AssertCountTableRecords` checks the paginator's total when the list counts one. With [simple or cursor pagination](../../tables/search.md#pagination), it counts the records on this page.

Test a count limit on both sides of its threshold. On page one, a limit of 10,000 gives a total of 10,001 when there are more matches. Narrow the search below the limit and check the exact total.

## Filter with a custom filter or the query builder

Use the [form filter's](../../tables/filters.md#schema) name and field names in the URL, as in `filter[price][min]=100`. Check the chips in `filterIndicators` and the records they describe. Form values that the fields' rules refuse leave the filter inactive.

For a [query builder](../../tables/filters.md#query-builder), send each rule's position. Shop's orders list accepts `filter[builder][0][constraint]=shipped_at&filter[builder][0][operator]=is_filled.inverse`. The suffix negates the test, so the orders that wait for shipment pass.

In an **or** block, send the alternative's position and the rule's, as in `filter[builder][1][or][0][0][constraint]`. Try an unknown constraint, an operator the constraint doesn't support and a tree over the configured limits. Each leaves the whole tree inactive.

## Test saved views

Start with `orders := halogentest.ResourceAt("/admin/orders")`. Pass `orders.SaveView` the test, the browser and a `halogentest.View` with a name and a query string without its leading `?`. Set `Layout`, `Shared` or `IsDefault` when the test needs them. A view starts private.

`halogentest.SavedViews` reads the menu, and `halogentest.SavedView` finds one entry by its name. Check its owner and `State.Layout`, and pass its ID to `UpdateView` and `DeleteView`. A colleague can apply a [shared view](../../tables/saved-views.md#share-views-with-the-team) but gets `404` on either write. Sharing without permission answers `403`.

Check the `422` of an empty name, a name over 255 characters, a query over 8,000 characters and an invalid layout. For a default view, visit the bare list URL with redirects disabled and check the destination. An explicit query or a partial reload keeps its own state.

## Test a table from another source

Give the [shipping rates page](../../tables/custom-data.md) three services at the same price. With two rows per page, the tie crosses a page boundary. The test asks for descending prices, and the service names still run in ascending order within the tie.

::include[../../../go/examples/shop/docs/testing/tables/tests/shipping_rates_test.go#testing/tables/3]{meta='title="tests/shipping_rates_test.go"'}

Booting the panel checks what the source supports. The requests exercise the page's `table` query parameters and the source's `Records` method together. Check the total across both pages, and the first service when the user leaves the sort to the table.

## Test the global search

Send `halogentest.GlobalSearch(browser, "/admin", term)` and pass the response to `halogentest.AssertGlobalSearch`, which checks the result groups against the contract. `AssertGlobalSearchGroup` finds a resource's group by its slug, and `AssertGlobalSearchResultURL` checks a record's destination.

Repeat the search as a user with narrower access. `AssertGlobalSearchResultMissing` checks a record outside their scope, and `AssertGlobalSearchGroupMissing` a resource that they can't list.

## See also

- Testing: [Test authorization](authorization.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Reference: [Query strings and saved-view state](../../shared/records.md#query)
