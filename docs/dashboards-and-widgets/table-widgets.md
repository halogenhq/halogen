---
title: Table widgets
description: A widget that shows a resource's own table, narrowed and sorted for the dashboard, with its search, filters, pages and row actions.
type: reference
related:
  - dashboards-and-widgets/write-a-widget
  - tables
  - dashboards-and-widgets/dashboards
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: TableWidget
---

`TableWidget<R>` is a widget's content that shows the records of the resource `R` in `R`'s own table.

## Usage

Shop's staff pack the paid orders from the dashboard, oldest first, and ship each one from its row:

```rust,standalone_crate {title="src/admin/widgets/orders_to_pack.rs"}
# use app::*;
use halogen::table::{SortDirection, TAB};
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// The paid orders that wait to be packed, oldest first, with the list's row actions.
pub struct OrdersToPack;

impl Widget for OrdersToPack {
    type User = User;
    type Filters = ();
    type Content = TableWidget<OrderResource>;

    const HEADING: Option<&'static str> = Some("To pack");

    async fn content(
        _context: &Context<'_, Self>,
    ) -> laravel::Result<TableWidget<OrderResource>> {
        Ok(TableWidget::new()
            .filter(TAB, "processing")
            .default_sort(Order::placed_at, SortDirection::Asc)
            .with_actions())
    }
}
# fn main() {}
```

The table is the resource's own: its columns, search, sort, filters and pagination, under the widget's heading. The list's header and toolbar actions stay on the list, and so do its [saved views](../tables/saved-views.md). A table widget spans every column of the dashboard's grid unless its `column_span` says otherwise.

What Halogen guarantees:

- **The resource's policy decides who sees it.** The widget shows only to a user whom `R`'s policy lets `view_any`, with no `can_view` of yours, and its records are those of `R`'s query scope for that user and the current tenant.
- **Its state stays apart.** The table keeps its search, sort, filters and page in the query string under the widget's name, as `orders-to-pack[page]=2`, apart from the page's own table and other widgets' tables. A change to any of them reloads that widget alone.
- **It stays current.** In a panel that broadcasts, the widget reloads as `R`'s records change, keeping all four, with no [`live`](write-a-widget.md#keep-it-current) option.

**Binds to:** any resource of the panel, as `TableWidget<OrderResource>`. `columns`, `default_sort` and `query` take columns and queries of the resource's model, so a column of another model fails to compile.

## Options

| Method | Takes | Does |
|---|---|---|
| [`TableWidget::new`](#tablewidgetnew) | | The resource's table as it is |
| [`columns`](#columns) | a tuple of model columns | Shows those columns alone, in that order |
| [`query`](#query) | `Fn(Builder<Order>) -> Builder<Order>` | Narrows the records within the resource's scope |
| [`filter`](#filter) | `&str`, `impl Into<FilterValue>` | Sets one of the table's filters, or its tab |
| [`default_sort`](#default_sort) | a column, `SortDirection` | Sorts the records |
| [`per_page`](#per_page) | `u64` | The page size |
| [`limit`](#limit) | `u64` | The first records alone, without a pager |
| [`without_pagination`](#without_pagination) | | The first page alone, without a pager |
| [`with_actions`](#with_actions) | | Offers the table's record actions on each row |

The widget's own options, such as when it loads and its height while it does, are in [Write a widget](write-a-widget.md#place-and-load-a-widget).

## Content

### `TableWidget::new`

The resource's table as the list shows it, read-only. `make:halogen-widget --table --resource OrderResource` writes a widget that returns it.

[`TableWidget` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html)

### `columns`

Shows those columns of the table alone, in that order. A column that the table hides from the user stays hidden.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# use crate::models::Order;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new()
    .columns((Order::number, Order::total, Order::placed_at))
# }
# fn main() {}
```

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.columns)

### `query`

Narrows the records inside the resource's scope. The table's search, filters and sort work within what it keeps. The closure takes and returns the model's query, and captures whatever it reads of the widget's context.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use laravel::numeric::Decimal;
# use crate::admin::resources::OrderResource;
# use crate::models::Order;
# fn table() -> TableWidget<OrderResource> {
// The large orders, which the team checks before they ship.
TableWidget::<OrderResource>::new()
    .query(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
# }
# fn main() {}
```

[`query` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.query)

### `filter`

Sets one of the table's filters by name, or its tab under `halogen::table::TAB`, as long as the query string sets none of the table's filters. Once the user picks a filter in the widget, the widget's own query string takes over.

```rust,standalone_crate
# use app::*;
# use halogen::table::TAB;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new().filter(TAB, "pending")
# }
# fn main() {}
```

[`filter` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.filter)

### `default_sort`

Sorts the records by a sortable column of the table, in place of the table's own default sort.

```rust,standalone_crate
# use app::*;
# use halogen::table::SortDirection;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# use crate::models::Order;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new().default_sort(Order::total, SortDirection::Desc)
# }
# fn main() {}
```

[`default_sort` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.default_sort)

## Pages

The widget pages as the resource's list does: by numbered pages, or, for a list that [pages by cursor](../tables/pagination.md) or scrolls infinitely, by cursor with previous and next, since a widget never scrolls on its own.

### `per_page`

Shows pages of that size. The size must be one that the resource's table offers, 10, 25, 50 or 100 unless the table's `paginated` sets others, or the widget panics as it loads.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new().per_page(10)
# }
# fn main() {}
```

[`per_page` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.per_page)

### `limit`

Shows the first records of the sort, at most that many, without a pager, such as the five latest orders.

```rust,standalone_crate
# use app::*;
# use halogen::table::SortDirection;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# use crate::models::Order;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new()
    .default_sort(Order::placed_at, SortDirection::Desc)
    .limit(5)
# }
# fn main() {}
```

[`limit` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.limit)

### `without_pagination`

Shows the first page at the table's page size, without a pager.

[`without_pagination` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.without_pagination)

## Actions

### `with_actions`

Offers the table's record actions on each row, such as Shop's **Mark as shipped**. They run, and are authorized, as on the resource's list, and their modals open over the dashboard. Without it, the table is read-only.

[`with_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.with_actions)

## Testing

A table widget's records are the resource's table, so a test asserts on them through the resource's list with the widget's tab or filters, as [Test tables](../testing/tables.md) shows, and on the widget's presence on a page with `assert_widget_visible` and `assert_widget_hidden`:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_paid_orders_wait_to_be_packed(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let paid = create!(Order::factory() { status: OrderStatus::Processing }).await?;
    let pending = Order::factory().create().await?;
    app.halogen()
        .query([("tab", "processing")])
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_can_see_table_records([paid.id])
        .assert_can_not_see_table_records([pending.id]);
    Ok(())
}
```

[Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers the widget assertions.

## See also

- Guide: [Write a widget](write-a-widget.md)
- Concept: [Tables](../tables/index.md)
- Guide: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
