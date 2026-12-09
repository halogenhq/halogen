---
title: Filter basics
description: The options every table filter takes, its label, its name in the URL, always on and its default, and how a table lists its filters.
type: reference
related:
  - tables/filters
  - tables/filter-layout
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables/filters
filament: BaseFilter
---

Every kind of filter takes the options on this page. A filter's own page lists the options that only it has.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number).searchable(),))
            .filters((
                SelectFilter::new(Order::status)
                    .options(OrderStatus::options())
                    .multiple()
                    .default([OrderStatus::Pending, OrderStatus::Processing])
                    .always_on(),
                TernaryFilter::new(Order::shipped_at)
                    .name("shipped")
                    .label("Shipped"),
                DateFilter::new(Order::placed_at).label("Placed"),
            ))
    }
}
# fn main() {}
```

The orders list opens on the open orders, those pending or processing, and keeps the status filter on screen. The other two wait in the **Add filter** menu until the user adds them. "Shipped" reads `filter[shipped]` from the URL rather than `filter[shipped_at]`.

### `Table::filters`

Takes the filters as a tuple of up to 32 of any kinds, or as an array or a `Vec` of one kind. Each call adds its filters after those already there, so a long set splits across several calls. A filter of another model's table doesn't compile:

```text
error[E0277]: `TernaryFilter<Customer>` isn't a filter of a `Table<app::models::Order>`
  --> src/admin/resources/orders.rs:18:23
   |
18 |             .filters((TernaryFilter::new(Customer::phone),))
   |              -------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this filter isn't bound to a column of `app::models::Order`
   |              |
   |              required by a bound introduced by this call
   |
   = note: a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a `Table<Post>`
```

A filter named `tab` panics as the panel builds the table, with "a table filter can't be named `tab`: the query string names the list's tab with it", because the list's [tabs](tabs.md) own that key. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.filters)

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | words or a catalog key | The filter's label |
| [`name`](#name) | `&'static str` | The key the filter reads from the URL |
| [`always_on`](#always_on) | | Keeps the filter on screen whatever the user does |
| [`default`](#default) | the filter's value | Filters the list while the URL sets no filter |

## Every filter's options

### `label`

The words over the filter's control, or beside a checkbox or a switch, and the control's accessible name. It takes words or a key of your application's [catalog](../panels/languages.md), which reads in the user's language. Without it, the label is the filter's name in sentence case: "Shipped at" for `shipped_at`, "Category" for a relationship filter on `category`. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.label)

### `name`

The key the filter reads from the URL, as `filter[shipped]`. It defaults to the filter's column or relation, to `trashed` for a [`TrashedFilter`](trashed-filter.md) and to `builder` for a [`QueryBuilder`](query-builder.md). A [`QueryFilter`](query-filter.md) is named by its constructor and has no `name` method. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.name)

### `always_on`

Keeps the filter on screen whatever the user does. Once one filter of a table is always on, the others show only while they filter the list, or once the user adds them from the **Add filter** menu below the filters. A list with many filters stays short this way, with the few that people use every day in view. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.always_on)

### `default`

Filters the list whenever its URL sets none of the table's filters, as when the list first opens from the sidebar. Removing every chip leaves the list unfiltered, without even the defaults, and **Reset** brings them back. Each kind takes its own value:

| Filter | Default |
|---|---|
| [`TernaryFilter`](ternary-filter.md#default) | `default(true)` or `default(false)` |
| [`SelectFilter`](select-filter.md#default) | an option, or a list of options for a `multiple` one |
| [`QueryFilter`](query-filter.md#default) | `default()`, which turns it on; not with a form |
| `DateFilter`, `TrashedFilter`, `QueryBuilder` | none: a list always opens without a span, outside the trash, and without rules |

## Hidden columns take their filters

A column that the user may not see, hidden by `hidden()` or by a `visible_when` that the user fails, leaves the filters on its column out of that user's page, and the query builder drops its constraints on it. Nobody filters by what they may not read, and a URL that names such a filter is ignored. [Column basics](column-basics.md) covers the columns' visibility.

## Testing

A test gives the list the URL that the filters' controls would give it, then asserts on the records. `filter` sets a filter by its typed column, `filter_relationship` a relationship filter by the related record's key, and `filter_named` a filter by its name, such as a renamed one or a [`QueryFilter`](query-filter.md):

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Category, Product, ProductStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalog_filters_by_status_and_category(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let audio = Category::factory().create().await?;
    let aria =
        create!(Product::factory() { category: &audio, status: ProductStatus::Active })
            .await?;
    let draft =
        create!(Product::factory() { category: &audio, status: ProductStatus::Draft })
            .await?;
    let elsewhere = Product::factory().create().await?;

    app.halogen()
        .filter(Product::status, ProductStatus::Active)
        .filter_relationship(Product::category, audio.id)
        .index::<ProductResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<ProductResource>()
        .assert_table_filter_exists("status")
        .assert_can_see_table_records([&aria.slug])
        .assert_can_not_see_table_records([&draft.slug, &elsewhere.slug]);
    Ok(())
}
```

The typed helpers accept only the model's own columns and relations, so a test that filters another model's list by mistake doesn't compile. [Test tables](../testing/tables.md) covers searches, sorts and groups beside the filters.

## See also

- Concept: [Filters](filters.md)
- How-to: [Lay out filters](filter-layout.md)
- Reference: [`SelectFilter`](select-filter.md)
- Testing: [Test tables](../testing/tables.md)
