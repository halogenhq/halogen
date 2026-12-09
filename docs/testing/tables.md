---
title: Test tables
description: Test table queries, record order, counts, saved views, global search and external data sources.
type: how-to
related:
  - testing/resources
  - tables/search
  - tables/filters
  - tables/saved-views
prerequisites:
  - testing
  - tables
---

Test a list's record selection, ordering and counts through the query string its controls send.

Before you start: [Test resource pages and writes](resources.md) to open a list and read its props.

## Search, sort and filter the list

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Category, Product, ProductStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalog_finds_the_active_headphones(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let headphones = create!(Category::factory() { name: "Headphones" }).await?;
    let aria = create!(Product::factory() {
        category: &headphones,
        name: "Aria headphones",
        status: ProductStatus::Active,
    })
    .await?;
    let solo = create!(Product::factory() {
        category: &headphones,
        name: "Solo headphones",
        status: ProductStatus::Active,
    })
    .await?;
    let draft =
        create!(Product::factory() { category: &headphones, name: "Echo headphones" })
            .await?;

    app.halogen()
        .search("headphones")
        .sort(Product::name, SortDirection::Desc)
        .filter(Product::status, ProductStatus::Active)
        .filter_relationship(Product::category, headphones.id)
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_table_filter_exists("status")
        .assert_count_table_records(2)
        .assert_can_see_table_records([&aria.slug, &solo.slug])
        .assert_can_not_see_table_records([&draft.slug])
        .equals("records.data.0.name", "Solo headphones");
    Ok(())
}
```

Build table state before calling `index`. Typed query helpers accept the resource model's columns and relations; mixing models in the query or opening another model's list fails to compile. Record assertions use route keys, such as a product's slug.

| Helper | Query |
|---|---|
| `search("headphones")` | `search=headphones` |
| `sort(Product::name, SortDirection::Desc)` | `sort=-name` |
| `sort_relationship(Order::customer, Customer::name, SortDirection::Asc)` | `sort=customer__name` |
| `sort_computed("margin", SortDirection::Asc)` | `sort=margin` |
| `filter(Product::status, ProductStatus::Active)` | `filter[status]=active` |
| `filter_relationship(Product::category, headphones.id)` | `filter[category]=…` |
| `filter_named("low_stock", true)` | `filter[low_stock]=true` |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2` |

A list-valued filter emits repeated `filter[name][]` pairs. Date filters accept `from..until`, with either endpoint optional. Use `filter_named` for a renamed filter, a custom form or a [query filter](../tables/query-filter.md). `query` encodes arbitrary pairs, including brackets. `SortDirection` is in the testing prelude.

## Open a tab, a group or a sort of several levels

Use `query` for controls whose values describe more than one column:

| Query pair | Effect |
|---|---|
| `("tab", "pending")` | Apply Shop's Pending tab alongside the user's filters |
| `("group", "status")` | [Group](../tables/grouping.md) by status; `-status` reverses group order |
| `("sort", "-status,placed_at")` | Sort at up to five levels, dropping unsupported levels |
| `("search_columns[email]", "mai")` | Run a [column search](../tables/search.md) |

Inspect the applied state with `equals`: `query.sort` lists names and descending flags; `query.group` is the active group or `null`; `query.searchColumns` holds accepted column searches. `groups` describes each page's groups with `key`, `title`, `start` and `count`. Group ordering comes before the selected sort so groups remain together across pages.

Full-text relevance varies by database. Specify a sort when a test needs a repeatable record order.

## Count the records

`assert_count_table_records(n)` checks `records.total` when present, otherwise the number of rows on the current page. Simple and cursor pagination have no total. To test navigation that carries an existing total, send it explicitly, for example `query([("page", "210"), ("total", "10001")])`.

With a [count limit](../tables/large-tables.md), an over-limit total is the limit plus one: `10001` for `count_limit(10_000)`. The renderer displays "10,000+" using `resource.table.countLimit`. A search or filter with fewer matches returns the exact count.

## Filter with a custom filter or the query builder

A [custom filter](../tables/filters.md) nests its form values under its name. `filter_named("price", json!({ "min": 50, "max": 200 }))` sends `filter[price][min]` and `filter[price][max]`. Invalid form values leave that filter inactive. Inspect applied chips in `filterIndicators`, keyed by filter name, with `label`, `removable` and the `field` cleared on removal.

A [query builder](../tables/query-builder.md) takes a position-keyed object through `filter_named("builder", rules)`. Each rule names a constraint, operator and value; `or` contains position-keyed groups:

```json
{
  "0": { "constraint": "name", "operator": "starts_with", "value": "aria" },
  "1": { "or": {
    "0": { "0": { "constraint": "status", "operator": "is", "value": ["active"] } },
    "1": { "0": { "constraint": "featured", "operator": "is_true" } }
  } }
}
```

Use `.inverse` on an operator to negate it, such as `starts_with.inverse`. Unsupported constraints, operators or excessive tree size invalidate the whole tree, leaving it unapplied. Column types constrain the operators at compile time.

## Test saved views

Use these helpers for a table with [saved views](../tables/saved-views.md):

- `save_view::<R>(choice)` stores the preceding query. `SavedViewChoice::new("Pending in Asia")` is private; `as_default()`, `shared()` and `layout(..)` set its other choices.
- `update_view::<R>(&id, changes)` applies `halogen::SavedViewChanges` to its name, state, sharing or default status.
- `delete_view::<R>(&id)` removes it.

Successful writes redirect back with a toast. A view owned by someone else returns `404`, including a shared view; tables with `without_saved_views()` also return `404`. Sharing requires `share_views` or returns `403`. Invalid names, queries over 8,000 characters and invalid layouts return `422`; names must contain 1–255 characters.

Read the menu with `saved_views()`, which includes `can_share` and puts the user's views before shared ones. `saved_view(name)` returns its ID, query and layout state, and `shared`, `is_default` and `is_own` flags. `assert_saved_view_missing(name)` checks that no accessible view has that name.

A query-free initial visit redirects to the user's default view. Explicit queries and list reloads keep their own state. Check the initial redirect with `assert_redirect_to`.

## Test a table from another source

Test an external [`TableSource`](../resources/record-stores.md) directly with typed rows and `SourceQuery`:

```rust,no_run,test_harness {title="tests/late_parcels.rs"}
use std::collections::BTreeMap;

use app::models::User;
use halogen::table::{
    SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
    source_problems,
};
use laravel::testing::prelude::*;
use serde::Serialize;

/// A parcel that the carrier reports late, by its tracking number.
#[derive(halogen::Row, Serialize, Clone)]
pub struct LateParcel {
    #[row(key)]
    pub tracking: String,
    pub days_late: i64,
}

/// The carrier's report, which lists its parcels in whatever order they arrive.
pub struct CarrierReport(Vec<LateParcel>);

impl TableSource<User> for CarrierReport {
    type Row = LateParcel;

    const SORTABLE: &'static [&'static str] = &["days_late", "tracking"];

    async fn records(
        &self,
        query: &SourceQuery,
        _user: &User,
    ) -> laravel::Result<SourcePage<LateParcel>> {
        let mut rows = self.0.clone();
        for &(field, direction) in query.sort.iter().rev() {
            rows.sort_by(|a, b| {
                let order = match field {
                    "days_late" => a.days_late.cmp(&b.days_late),
                    _ => a.tracking.cmp(&b.tracking),
                };
                if direction == SortDirection::Desc {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        let total = rows.len() as u64;
        let offset = query.offset() as usize;
        let rows = rows
            .into_iter()
            .skip(offset)
            .take(query.per_page as usize)
            .collect();
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

#[laravel::test]
async fn parcels_that_tie_keep_one_order(_app: Application) -> laravel::Result<()> {
    let table = Table::new()
        .columns((
            TextColumn::new(LateParcel::tracking),
            TextColumn::new(LateParcel::days_late).sortable(),
        ))
        .paginated([2]);
    assert!(source_problems::<User, CarrierReport>("Late parcels", &table).is_empty());

    let staff = User::factory().staff().create().await?;
    let late = |tracking: &str| LateParcel {
        tracking: tracking.into(),
        days_late: 3,
    };
    let report = CarrierReport(vec![late("1Z-D"), late("1Z-A"), late("1Z-C")]);
    let mut tracking = Vec::new();
    for page in [1, 2] {
        let query = SourceQuery {
            search: None,
            sort: vec![
                ("days_late", SortDirection::Desc),
                ("tracking", SortDirection::Asc),
            ],
            filters: BTreeMap::new(),
            page,
            per_page: 2,
        };
        let rows = report.records(&query, &staff).await?.rows;
        tracking.extend(rows.into_iter().map(|row| row.tracking));
    }
    assert_eq!(tracking, ["1Z-A", "1Z-C", "1Z-D"]);
    Ok(())
}
```

`source_problems::<User, S>(owner, &table)` checks that the source's `SORTABLE`, `SEARCHABLE` and `FILTERABLE` declarations support the table's configuration. An empty result means the declarations agree; each problem is a boot-check message.

Include the row key as the last sort level, as the panel's source query does. The sample checks that tied values neither repeat nor disappear between pages.

## Test the global search

Call `global_search("aria")`, then `assert_global_search()` to inspect the [global search](../resources/global-search.md) groups:

- `assert_global_search_result::<ProductResource>(&product.slug)` and `assert_global_search_result_missing` check a record.
- `assert_global_search_result_url::<ProductResource, _>(&product.slug, ResourcePage::Edit(&product.slug))` checks its destination.
- `assert_global_search_group::<CustomerResource>()` and `assert_global_search_group_missing` check a whole resource group.

Global search uses each resource's query scope. Exercise roles whose record access differs.

## See also

- Guide: [Search a table](../tables/search.md)
- Reference: [Filter basics](../tables/filter-basics.md)
- Guide: [Save views of a list](../tables/saved-views.md)
- Reference: [`halogen::testing`](reference.md#requests-to-a-resource)
