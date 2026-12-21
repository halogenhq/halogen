---
title: Test tables
description: Check list queries, totals, saved views, sources and global search.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Start with a [list request](resources.md#open-a-page). Check membership by route key and order by position. A correct row count alone can't tell you whether the right products appeared.

## Search, sort and filter the list

Build the query before `index::<ProductResource>()`. The test gives its products a category of their own, which keeps the seed's products out of the list: two active headphones and a draft, since Shop's factory makes a product active.

::include[../../../rust/examples/shop/docs/testing/tests/samples/tables.rs#testing/tables/1]{meta='title="tests/products.rs"'}

The slug assertions check membership. Reading `records.data.0.name` checks that Solo sorts before Aria. An explicit sort keeps the test independent of search relevance. Call `load_table().await` before checking rows on a lazy list.

| Helper | Query parameter |
|---|---|
| `search("headphones")` | `search=headphones` |
| `sort(Product::name, SortDirection::Desc)` | `sort=-name` |
| `sort_relationship(Order::customer, Customer::name, SortDirection::Asc)` | `sort=customer__name` |
| `sort_computed("margin", SortDirection::Asc)` | `sort=margin` |
| `filter(Product::status, ProductStatus::Active)` | `filter[status]=active` |
| `filter_relationship(Product::category, headphones.id)` | `filter[category]` with the category ID |
| `filter_named("low_stock", true)` | `filter[low_stock]=true` |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2` |

## Open a tab, a group or a sort of several levels

Use `query` to combine parameters. Check the state the server accepted as well as the rows. Groups take priority over sorts within each group.

| Pair | Check |
|---|---|
| `("tab", "pending")` | The **Pending** tab applies alongside the filters. |
| `("group", "-status")` | `query.group` gives the direction and `groups` gives the [group spans](../../tables/grouping.md). |
| `("sort", "-status,placed_at")` | `query.sort` keeps supported levels in order, up to five. |
| `("search_columns[email]", "mai")` | `query.searchColumns` reflects the [column search](../../tables/search.md). |

## Count the records

`assert_count_table_records` uses the total when available. With simple or cursor pagination it counts rows on the page. For a cap of 10,000, expect 10,001 above the limit. Narrow the search and check the exact total below it. A page-only request can reuse a supplied `total`.

## Filter with a custom filter or the query builder

Send a custom form or rule tree through `filter_named`. Check `filterIndicators` and the matching rows. This tree requires a name starting with **aria** and either active status or a featured product.

```json
{
  "0": { "constraint": "name", "operator": "starts_with", "value": "aria" },
  "1": { "or": {
    "0": { "0": { "constraint": "status", "operator": "is", "value": ["active"] } },
    "1": { "0": { "constraint": "featured", "operator": "is_true" } }
  } }
}
```

Keep the numbered positions for both alternatives and their rules. Use `.inverse` to negate supported operators. Invalid form input leaves a filter inactive. An unsupported operator, unknown constraint or oversized tree invalidates the whole tree.

## Test saved views

Pass `SavedViewChoice` to `save_view`. Set the name, default, sharing and layout. Inspect ownership and layout through `saved_views()` or `saved_view(name)`. Try `update_view` and `delete_view` as another user. Both should return `404` even for a shared view.

Views start private. Sharing requires permission. Expect `422` for names outside 1 to 255 characters, queries over 8,000 characters and invalid layouts. A bare visit can redirect to the default view. Explicit queries and reloads keep their state.

## Test a table from another source

`LateParcel` uses the tracking number as its key. `CarrierReport` implements `TableSource<User>`. Its `records` method applies stable sorts in reverse priority order, then slices the result by offset and page size.

::include[../../../rust/examples/shop/docs/testing/tests/samples/tables.rs#testing/tables/3]{meta='title="tests/late_parcels.rs"'}

`source_problems` checks that the source supports the table. The test then requests two pages of two rows. All three parcels are three days late. Sorting by tracking number within the tie keeps each parcel on exactly one page.

## Test the global search

Send `global_search` and inspect `assert_global_search` for resource groups, route keys and destination URLs. Repeat as a user with narrower access and check that records outside the resource scope disappear.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
