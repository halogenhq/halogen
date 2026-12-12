---
title: Keep large tables fast
description: Reduce large-list query costs with indexes, capped counts, keyset pagination, indexed search and records loaded after the page.
type: how-to
related:
  - tables/pagination
  - tables/search
  - deployment/doctor
  - concepts/performance
  - deployment/performance
prerequisites:
  - concepts/performance
filament: Large tables
---

Bound the work a list performs as the catalog and the order history grow, and show the list before its slowest query answers.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Know where the time goes

Measure the records query and its count separately. A [relationship column](relationship-columns.md) through a `#[belongs_to]` relation reads the related column as an aggregate through the relation, and so do counts, sums and averages: a subquery of the list's own query, or one query for the page when the list joins another table, so none adds a query per row. Counted tabs add deferred count queries of their own. Contains matching with a leading wildcard can't use a B-tree prefix lookup. [Where a panel spends its time](../concepts/performance.md) gives the measurement procedure.

## Index what the list sorts and filters by

Create indexes for default sorts, frequent filters and foreign-key lookups. Match a composite index's order to the query's restrictions and sort. An index on `(status, placed_at)` serves a status queue ordered by placement. The related table's key serves a relationship column's subquery, since the relation looks the related record up by it.

Run `halogen:doctor` for unindexed foreign keys and sort columns. It also flags searched columns on tables with at least 100,000 rows.

```rust,standalone_crate {title="database/migrations/0001_01_01_000006_create_orders_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.string("number").length(20).unique();
            table.string("status").default("pending");
            table.decimal("total", 10, 2);
            table.string("shipping_country").length(100);
            table.text("notes").nullable();
            table.timestamp("placed_at");
            table.timestamp("shipped_at").nullable();
            table.timestamps();

            // The list, newest first on each status's tab, and the dashboard's days.
            table.index(["placed_at"]);
            table.index(["status", "placed_at"]);
        })
        .await
}
# fn main() {}
```

## Stop the count early

Set a positive `count_limit` for users who search for subsets. The count reads at most one match beyond the cap, and the list shows **10000+** with previous and next alone; a narrower search or filter keeps its exact total. The tabs' count badges stop at the same cap and read as **10000+** past it. Choose simple pagination if no total helps, and leave out counted tabs whose figures don't help the team.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000)
# }
# fn main() {}
```

## Page by keyset

Choose `cursor_paginate()` or `infinite_scroll()` to read after stored sort values. Index those columns. Sort and group values must be non-null; counts, named sort methods and full-text relevance fail the boot check. Streamed exports also read by keyset, with the record's key as the tie-breaker, and a sort by a related record's column pages after that record's value, which each page of the file reads with its rows.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .cursor_paginate()
    .default_sort(Order::placed_at, SortDirection::Desc)
# }
# fn main() {}
```

## Search through an index

Choose Trigram for PostgreSQL substring indexes, FullText for indexed words, or Engine for an indexed model. Engine results are limited to 1,000 keys before the resource's scope and filters apply. A related search uses up to 1,000 foreign keys before it falls back to a subquery. [Search a table](search.md) supplies matching index examples.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table
    .columns((TextColumn::new(Customer::email).searchable(),))
    .search_mode(SearchMode::Trigram)
# }
# fn main() {}
```

## Show the list before its records

Call `Table::lazy_loaded` when the records query stays slow after indexing, as a filtered count over a million customers can. The list's first response leaves the records out: the page paints its header, widgets, tabs, filters and the table's frame at once, with placeholders of its rows that announce **Loading customers…** to screen readers. The browser then asks for the records in one partial reload, and the rows replace the placeholders in the same frame.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table
    .columns((TextColumn::new(Customer::email).searchable(),))
    .count_limit(10_000)
    .lazy_loaded()
# }
# fn main() {}
```

The records arrive as Inertia's deferred props: `records`, `can` and `query`, and with them the row URLs, actions, versions, groups, summaries and filter indicators. A turned page, a search or a sort reloads them as on any list. A guest's list on a panel with guest access loads its records after its page too. A table widget of the resource loads its rows with the widget's own data, which already arrives after the page.

The boot check refuses two combinations:

```text
CustomerResource can't load its records after its page and scroll infinitely, which appends each page's records to those it holds: remove `lazy_loaded()` or `infinite_scroll()`
```

```text
ItemsRelationManager can't load its records after its tab: a relation manager's tab loads them as it opens. Remove `lazy_loaded()`
```

A feature test reads the list's first response without its records. Call `load_table` on the page to make the partial reload that the browser makes, then assert on the rows:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_customers_arrive_after_the_list(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .index::<CustomerResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([customer.id]);
    Ok(())
}
```

`load_table` returns the page as it is on a list that holds its records already, so a test keeps working when the table drops `lazy_loaded`. The API is [`Table::lazy_loaded`](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.lazy_loaded).

## Ask for less on each visit

The list's partial reloads keep the schema and the navigation across page turns. A cell write reloads its row, and polling refreshes the records alone. A lazy computed column asks for the values of the rows in view that wait for them, and no others. Relationship filter choices load separately. Each record-dependent closure still runs once per returned row, so leave out decorations the team doesn't use.

## See also

- Explanation: [Where a panel spends its time](../concepts/performance.md)
- How-to: [Paginate and count](pagination.md)
- How-to: [Search a table](search.md)
- How-to: [Set content widths and navigation layout](../panels/layout.md)
- Testing: [Test tables](../testing/tables.md)
