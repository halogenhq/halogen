---
title: Table widgets
description: Embed a resource table with scoped records, independent search and pagination, and optional record actions.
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

`TableWidget<R>` embeds a resource's table in a widget, using that resource's columns, query scope and authorization.

## Usage

This widget shows processing orders in the order they were placed, with row actions for shipping them:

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

The widget retains the resource's search, sorting, filters and pagination. Header actions, toolbar actions and [saved views](../tables/saved-views.md) belong to the resource list. Table widgets span the full widget grid by default.

The resource's `view_any` ability controls visibility in addition to any widget `can_view` rule. Records come from the resource's scoped query for the user and tenant.

Search, sort, filters and page live under the widget's name in the URL, such as `orders-to-pack[page]=2`. Changes reload only that widget. In a broadcasting panel, resource writes refresh the widget automatically, preserving its state; no [`live`](write-a-widget.md#keep-it-current) option is required.

**Binds to:** a resource registered in the panel. Columns and queries must belong to that resource's model; another model's columns fail to compile.

## Options

| Method | Takes | Does |
|---|---|---|
| [`TableWidget::new`](#tablewidgetnew) | | Embeds the resource table. |
| [`columns`](#columns) | tuple of model columns | Selects and orders displayed columns. |
| [`query`](#query) | `Fn(Builder<Order>) -> Builder<Order>` | Narrows the resource's scoped query. |
| [`filter`](#filter) | `&str`, `impl Into<FilterValue>` | Sets default filters or a default tab. |
| [`default_sort`](#default_sort) | model column, `SortDirection` | Overrides the resource's default sort. |
| [`per_page`](#per_page) | `u64` | Sets the default page size. |
| [`limit`](#limit) | `u64` | Limits records and removes the pager. |
| [`without_pagination`](#without_pagination) | | Removes the pager. |
| [`with_actions`](#with_actions) | | Enables the resource's record actions. |

Shared [widget options](write-a-widget.md#place-and-load-a-widget) control loading, visibility and layout.

## Content

### `TableWidget::new`

Start with the resource's table. `make:halogen-widget --table --resource OrderResource` generates a widget using this constructor. Embedded rows do not navigate when clicked. Record actions require `with_actions`, and editable cells are disabled.

[`TableWidget` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html)

### `columns`

Display only the selected columns, in tuple order. A column hidden by the resource for this user remains hidden.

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

Pass a closure that takes and returns the resource model's query. It narrows the resource's user and tenant scope; table search, filters and sorting apply within that result. Capture owned values from the widget context when needed.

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

Set a default named filter, or a tab using `halogen::table::TAB`. Defaults apply only when the widget's URL state contains no table filters. Once it contains a filter, those URL filters take precedence as a group.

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

Choose a sortable column and direction in place of the resource table's default. A sort selected through the widget's URL takes precedence.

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

Numbered pagination follows the resource table. Cursor and infinite-scroll tables use previous and next cursor controls inside the widget; the widget does not scroll infinitely.

### `per_page`

Set the default page size to one offered by the resource's table. Its defaults are 10, 25, 50 and 100; `Table::paginated` can change them. An unsupported size panics when the widget loads, even if the URL supplies another size.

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

Show at most this many records from the start of the sorted result and remove the pager. Use it for a fixed list, such as the five latest orders.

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

Show only the first page without pagination controls. The size follows the effective page size unless `limit` sets a cap. See [Pagination](../tables/pagination.md) for the resource's paging modes.

[`without_pagination` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.without_pagination)

## Actions

### `with_actions`

Enable the resource's record actions on each row, such as **Mark as shipped**. Authorization and action endpoints are the same as on the resource list; modals open over the dashboard. Editable cells remain disabled.

[`with_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.with_actions)

## Testing

Assert widget placement with `assert_widget_visible` and `assert_widget_hidden`, as described in [Test pages, dashboards and widgets](../testing/pages-and-widgets.md). Table widgets do not have typed `widget_data` access. Test the resource query and filters through its list using the [table assertions](../testing/tables.md):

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

## See also

- Guide: [Write a widget](write-a-widget.md)
- Concept: [Tables](../tables/index.md)
- Guide: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
