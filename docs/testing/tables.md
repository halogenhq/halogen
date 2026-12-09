---
title: Test tables
description: Give a list the search, sorts, filters, tabs and groups its controls would, assert on its records, and test saved views and other sources.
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

Test which records a list shows each user, in which order and under which filters, through the query string its controls build.

Before you start: [Test resource pages and writes](resources.md), which opens the list and reads its assertions.

## Search, sort and filter the list

Before `index`, give the table the state its controls would give it, as Filament's `searchTable`, `sortTable` and `filterTable` do. The typed helpers take the model's own columns and relations:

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

Each helper adds to the query string of the requests that follow it:

| Helper | Adds |
|---|---|
| `search("headphones")` | `search=headphones` |
| `sort(Product::name, SortDirection::Desc)` | `sort=-name` |
| `sort_relationship(Order::customer, Customer::name, SortDirection::Asc)` | `sort=customer__name`, for the relationship column that shows the customer's name |
| `sort_computed("margin", SortDirection::Asc)` | `sort=margin`, for a computed column that `TextColumn::computed` names |
| `filter(Product::status, ProductStatus::Active)` | `filter[status]=active`; a list adds each of its values, as `filter[status][]=draft`, and a date filter takes its range as text, `from..until` with either end left out, as `"2026-01-01..2026-01-31"` |
| `filter_relationship(Product::category, headphones.id)` | `filter[category]=…`, the related record that a relationship filter picks |
| `filter_named("low_stock", true)` | `filter[low_stock]=true`, for a [query filter](../tables/query-filter.md), a filter renamed with `name`, or a custom filter's form, whose object sets each of its keys |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2`, or any other pairs, each one encoded, brackets included |

The typed helpers accept only the model's own columns and relations: naming another model's column, mixing two models' columns in one query string, or asking for another model's list afterwards doesn't compile. A product goes by its slug, so the rows are checked by `aria.slug`. `SortDirection` comes with the prelude.

## Open a tab, a group or a sort of several levels

A tab, a group and a sort of several levels are one value each, which `query` sets:

- `query([("tab", "pending")])` opens Shop's **Pending** tab of the orders, whose filter the list applies with the user's own;
- `query([("group", "status")])` groups the list by the [group](../tables/grouping.md) of that name, and `-status` from the highest value down. The server orders the records by the group first, so a group's rows stay together from one page to the next;
- `query([("sort", "-status,placed_at")])` sorts by up to five levels, and the server drops a level that the table doesn't offer and keeps the others;
- `query([("search_columns[email]", "mai")])` runs a column's [own search](../tables/search.md).

The page answers with what it applied, which `equals` reads:

- `query.sort` lists the levels it sorts by, each with its `name` and whether it is `descending`;
- `query.group` holds the group's `name` and `descending`, and is `null` when the list is ungrouped, as for a group that the table doesn't offer;
- `groups` lists the groups on this page, each with its `key`, `title`, the position of its first row in `start`, and the `count` of its rows on the page;
- `query.searchColumns` holds the column searches that the list ran, by column.

A [full-text search](../tables/search.md) orders the records by relevance when the query names no sort, and each database ranks in its own way, so a test that checks the order of its records sets a `sort`.

## Count the records

`assert_count_table_records(n)` reads the paginator's `total`, or the rows of the page under simple and cursor pagination, which count nothing. A page that the pager turns to carries the total in its URL as `total`, which the server takes rather than counting again, so a test of a deep page sends it too: `query([("page", "210"), ("total", "10001")])`.

A table with a [count limit](../tables/large-tables.md) counts up to the limit and no further. Past it, `records.total` is the limit plus one, as `10001` for `count_limit(10_000)`, which the pager shows as "10,000+", and `resource.table.countLimit` holds the limit. A search or a filter that brings the list under the limit gives the exact total.

## Filter with a custom filter or the query builder

A [custom filter](../tables/filters.md) sends the fields of its form under its name, as `filter[price][min]=50`, and `filter_named("price", json!({ "min": 50, "max": 200 }))` sets them. The resource's filter method receives them once the form's rules accept them, and a value the rules refuse leaves the list unfiltered, as though the filter were off. The chips of the custom filters that apply arrive in the page's `filterIndicators`, by filter name, each with its `label`, whether it is `removable`, and the `field` that removing it clears.

A [query builder](../tables/query-builder.md) reads its rules from `filter[builder]`, keyed by their positions. `filter_named("builder", rules)` takes them as an object whose keys are the positions, each rule with its `constraint`, `operator` and `value`, and each "or" block as `or`, whose groups are keyed by position too:

```json
{
  "0": { "constraint": "name", "operator": "starts_with", "value": "aria" },
  "1": { "or": {
    "0": { "0": { "constraint": "status", "operator": "is", "value": ["active"] } },
    "1": { "0": { "constraint": "featured", "operator": "is_true" } }
  } }
}
```

An inverse operator ends in `.inverse`, as `starts_with.inverse`. The server checks the rules against the builder's constraints and limits, and drops the whole tree when a rule names a constraint the builder lacks or an operator the constraint doesn't have, or when the tree passes the builder's limits: the list is then unfiltered, and nothing of the tree reaches the database. A constraint whose operators can't compare its column doesn't compile.

## Test saved views

A panel with [saved views](../tables/saved-views.md) answers the **Views** menu's requests, which three helpers send from the list:

- `save_view::<R>(choice)` saves the list's query, the one that `search`, `sort`, `filter` and `query` build ahead of it, as one of the user's views. `SavedViewChoice::new("Pending in Asia")` is a private view; `as_default()` makes it the user's default, `shared()` shares it with the team, and `layout(..)` keeps the table's column layout;
- `update_view::<R>(&id, changes)` changes the user's view by what a `halogen::SavedViewChanges` sets: its `name`, its `state`, whether it is `shared`, and whether it `is_default`;
- `delete_view::<R>(&id)` deletes it.

Each answers with a redirect back to the list, which `assert_redirect_back()` checks, and a toast. A view that isn't the user's own answers `404`, whether another user's private view or one the team shares, and so does every request to a table that is `without_saved_views()`. Sharing a view takes the policy's `share_views`, or answers `403`. An empty name or one past 255 characters, a query past 8,000 and a layout that isn't the table's are a `422`.

On the list, `saved_views()` returns the menu's views, the user's own first, then the team's, with `can_share`. `saved_view(name)` returns one, with its `id`, its `state` (the `query` and the `layout`), and whether it is `shared`, the user's default (`is_default`) and their own (`is_own`). `assert_saved_view_missing(name)` passes when the user may apply no view of that name. A user's default view applies when they open the list without a query: the list redirects to the view's query, which `assert_redirect_to` checks, while a visit with a query and the list's own reloads stay where they are.

## Test a table from another source

A table whose rows come from somewhere other than a model, such as the parcels that a carrier's API reports late, is a `Table` of `#[derive(halogen::Row)]` rows that a [`TableSource`](../resources/record-stores.md) fills. Test the source on its own, as a unit:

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

`source_problems::<User, S>(owner, &table)` lists what the table claims of the source `S` that the source can't do, a sortable column its `SORTABLE` doesn't name, a search without `SEARCHABLE` or a filter its `FILTERABLE` doesn't name, each as the sentence that fails the boot. It is empty when the source keeps every claim. `records(&query, &user)` reads a page for a `SourceQuery`, whose sort ends with the row's key, so rows whose values tie keep one order from page to page.

## Test the global search

`global_search("aria")` asks the panel's [global search](../resources/global-search.md) what it finds for the user, and `assert_global_search()` reads the answer's groups:

- `assert_global_search_result::<ProductResource>(&product.slug)` and `assert_global_search_result_missing::<ProductResource>(&product.slug)` check one record;
- `assert_global_search_result_url::<ProductResource, _>(&product.slug, ResourcePage::Edit(&product.slug))` checks where its result leads;
- `assert_global_search_group::<CustomerResource>()` and `assert_global_search_group_missing::<CustomerResource>()` check a resource's whole group, as for a user whose policy doesn't let them list its records.

The search keeps to each resource's query scope as its list does, so test it as each role that sees different records.

## See also

- Guide: [Search a table](../tables/search.md)
- Reference: [Filter basics](../tables/filter-basics.md)
- Guide: [Save views of a list](../tables/saved-views.md)
- Reference: [`halogen::testing`](reference.md#requests-to-a-resource)
