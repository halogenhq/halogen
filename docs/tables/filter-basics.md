---
title: Filter basics
description: Configure shared filter labels, URL names, visibility in the filter form and default values.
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

Shared filter options name controls, identify URL values and choose which filters appear or apply by default.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10264 and 10265 under a Filters button that counts one active filter, and a Status: Pending, Processing chip beside Reset."}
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
                    .always_visible(),
                TernaryFilter::new(Order::shipped_at)
                    .name("shipped")
                    .label("Shipped"),
                DateFilter::new(Order::placed_at).label("Placed"),
            ))
    }
}
# fn main() {}
```

The orders list opens with pending and processing statuses and keeps that control visible. Other filters appear through **Add filter**. The renamed shipped filter reads `filter[shipped]`.

**Binds to:** the table model, through a filter's typed column, relation or query method.

### `Table::filters`

Accepts a tuple of up to 32 mixed filter types, or an array or `Vec` of one type. Repeated calls append filters. A filter bound to a different model fails to compile.

The name `tab` is reserved for list [tabs](tabs.md). Using it panics with "a table filter can't be named `tab`: the query string names the list's tab with it".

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.filters)

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | words or a catalog key | The filter's label |
| [`name`](#name) | `&'static str` | The key the filter reads from the URL |
| [`always_visible`](#always_visible) | | Keeps the filter on screen whatever the user does |
| [`default`](#default) | the filter's value | Filters the list while the URL sets no filter |

## Every filter's options

### `label`

Sets the control's visible label and accessible name. Literal text or a [catalog](../panels/languages.md) key is accepted. The default is the filter name in sentence case, such as **Shipped at**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.label)

### `name`

Sets the URL key under `filter`, such as `filter[shipped]`. Defaults use the column or relation name, `trashed` for [`TrashedFilter`](trashed-filter.md), and `builder` for [`QueryBuilder`](query-builder.md). [`QueryFilter`](query-filter.md) uses its constructor name and has no `name` method.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.name)

### `always_visible`

Keeps this control visible. Once any filter is always on, other controls appear only while active or after the user adds them through **Add filter**.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TernaryFilter.html#method.always_visible)

### `default`

Applies the default when the URL sets none of the table's filters. Removing every chip explicitly suppresses defaults; **Reset** restores them. The value depends on the filter type.

| Filter | Default |
|---|---|
| [`TernaryFilter`](ternary-filter.md#default) | `default(true)` or `default(false)` |
| [`SelectFilter`](select-filter.md#default) | an option, or a list of options for a `multiple` one |
| [`QueryFilter`](query-filter.md#default) | `default()`, which turns it on; not with a form |
| `DateFilter`, `TrashedFilter`, `QueryBuilder` | none: a list always opens without a span, outside the trash, and without rules |

## Hidden columns take their filters

Filters on a withheld model attribute are omitted and ignored in the URL unless another visible column exposes that attribute. Query builders also drop its constraints. [Column basics](column-basics.md) explains server visibility.

## Testing

Use `filter` for typed columns, `filter_relationship` for a related key, and `filter_named` for renamed filters or a [`QueryFilter`](query-filter.md). Typed helpers reject another model's columns and relations. [Test tables](../testing/tables.md) covers the accompanying query assertions.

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

## See also

- Concept: [Filters](filters.md)
- How-to: [Lay out filters](filter-layout.md)
- Reference: [`SelectFilter`](select-filter.md)
- Testing: [Test tables](../testing/tables.md)
