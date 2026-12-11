---
title: Test tables
description: Check list queries, totals, saved views, sources and global search.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test the records a list selects and the order it gives them. Begin with [resource requests](resources.md), then configure the query before the list helper.

## Search, sort and filter the list

Send typed query helpers before `index`: `search`, `sort`, `filter` and `filter_relationship` encode the list query. The compiler keeps model columns tied to the resource. Use route keys in record assertions and select an explicit sort when search relevance could vary by engine.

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

## Open a tab, a group or a sort of several levels

Use `query` for tabs, grouping, column searches and several sort levels. `query.sort`, `query.group` and `query.searchColumns` show accepted state; `groups` describes each page’s group spans. Group ordering precedes user sorts so pages retain contiguous groups.

| Query pair | Effect |
|---|---|
| `("tab", "pending")` | Apply Shop's Pending tab alongside the user's filters |
| `("group", "status")` | [Group](../tables/grouping.md) by status; `-status` reverses group order |
| `("sort", "-status,placed_at")` | Sort at up to five levels, dropping unsupported levels |
| `("search_columns[email]", "mai")` | Run a [column search](../tables/search.md) |

## Count the records

`assert_count_table_records` checks the total when supplied and otherwise counts the current page. Simple and cursor pagination have no total. A count cap returns the limit plus one above the cap, such as `10001` for 10,000; narrower matches keep exact totals. Page-only requests can carry an existing `total`.

## Filter with a custom filter or the query builder

`filter_named` accepts custom filter objects and query-builder trees. Inspect accepted chips through `filterIndicators`. Invalid custom-form values leave the filter inactive. Unsupported operators, constraints or oversized query trees invalidate the entire builder tree. Append `.inverse` to supported operators to negate them.

```json
{
  "0": { "constraint": "name", "operator": "starts_with", "value": "aria" },
  "1": { "or": {
    "0": { "0": { "constraint": "status", "operator": "is", "value": ["active"] } },
    "1": { "0": { "constraint": "featured", "operator": "is_true" } }
  } }
}
```

## Test saved views

Use `save_view`, `update_view` and `delete_view` for saved state. `SavedViewChoice` configures the name, default, sharing and layout. An owned private view is the default choice. Another user’s view returns `404` on writes, even if shared. Sharing requires its ability. Invalid names, queries over 8,000 characters and invalid layouts return `422`; names have 1–255 characters.

Read `saved_views()` and `saved_view(name)` to inspect ownership and layout. A query-free initial visit may redirect to the default view; explicit state and reloads keep their query.

## Test a table from another source

Test `TableSource` with its typed rows and `SourceQuery`. `source_problems` checks that source capabilities support the table. Include the row key last in ordering so tied values neither repeat nor disappear across pages. The example deliberately gives several parcels equal delay values.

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

## Test the global search

Use `global_search` followed by `assert_global_search`. Assert resource groups, record presence and typed destination URLs. Search still uses each resource’s scope; include users with different record access.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
