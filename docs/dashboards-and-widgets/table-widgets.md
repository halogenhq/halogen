---
title: Table widgets
description: Embed a resource table with scoped records, independent tabs and pagination, and record actions that reload the widget.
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

`TableWidget<R>` embeds a [resource's table](../tables/index.md) in a widget, with the resource's columns, scoped records and authorization.

## Usage

Show processing orders, oldest first, with the resource's shipping actions on each row:

```rust,standalone_crate {title="src/admin/widgets/orders_to_pack.rs"}
# use app::*;
use halogen::table::{SortDirection, TAB};
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// The paid orders that wait to be packed, oldest first, with the list's row actions.
#[derive(Widget)]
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
            .record_actions())
    }
}
# fn main() {}
```

The widget includes the resource's search, sorting, tabs, filters and pagination. Header actions, toolbar actions and [saved views](../tables/saved-views.md) belong to the resource list. A table widget spans the full widget grid by default.

The resource's `view_any` ability controls visibility alongside the widget's `visible_for` rule. Every record comes from the resource's query scope for the user and tenant.

Search, sort, tabs, filters and pagination live under the widget's name in the page's query string. For example, `orders-to-pack[tab]=shipped&orders-to-pack[page]=2` selects the shipped tab's second page. Table controls reload only the widget's prop, keeping other widgets in place.

In a broadcasting panel, writes to the resource refresh its table widgets while preserving their state. You don't need the widget's [`live`](write-a-widget.md#keep-it-current) option for this behavior.

**Binds to:** a resource registered in the panel. Columns and query builders belong to that resource's model.

**Compiles only on:** model columns accepted by the resource's model; columns from another model fail to compile.

## Options

| Method | Takes | Does |
|---|---|---|
| [`TableWidget::new`](#tablewidgetnew) | | Embeds the resource's table. |
| [`columns`](#columns) | tuple of model columns | Selects and orders displayed columns. |
| [`query`](#query) | `Fn(Builder<Order>) -> Builder<Order>` | Narrows the resource's scoped query. |
| [`filter`](#filter) | `&str`, `impl Into<FilterValue>` | Supplies a default filter or tab. |
| [`default_sort`](#default_sort) | model column, `SortDirection` | Supplies the widget's default sort. |
| [`per_page`](#per_page) | `u64` | Supplies the default page size. |
| [`limit`](#limit) | `u64` | Caps the records and removes the pager. |
| [`without_pagination`](#without_pagination) | | Shows the first page without a pager. |
| [`record_actions`](#record_actions) | | Offers the resource's record actions. |

Use the shared [widget options](write-a-widget.md#place-and-load-a-widget) for loading, visibility and layout.

## Content and defaults

### `TableWidget::new`

Start with the resource's table. The command `make:halogen-widget --table --resource OrderResource` generates a widget with this constructor.

Embedded rows don't navigate when clicked, and editable cells are disabled. Record actions appear when you enable `record_actions`.

[`TableWidget` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html)

### `columns`

Select the displayed columns in tuple order. A column that the resource hides from this user stays hidden.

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

Narrow the resource model's query with a closure that takes and returns its builder. Search, filters and sorting apply within that result, alongside the resource's user and tenant scope. Capture owned values when the closure needs the widget's context.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use laravel::numeric::Decimal;
# use crate::admin::resources::OrderResource;
# use crate::models::Order;
# fn table() -> TableWidget<OrderResource> {
// The large orders, which the team checks before they ship.
TableWidget::<OrderResource>::new()
    .query_with(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
# }
# fn main() {}
```

[`query` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.query)

### `filter`

Supply a default value for a named filter. Use `halogen::table::TAB` to supply a default [tab](../tables/tabs.md):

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

The tab default and the other filter defaults follow separate rules within the widget's URL state:

- An explicit `tab=` or `filter[tab]` selects the tab in place of the widget's default tab. In the page's query string, these are `orders-to-pack[tab]` and `orders-to-pack[filter][tab]`.
- Any other `filter[...]` key suppresses all of the widget's non-tab filter defaults together. An empty `filter[]` also suppresses them, allowing the user to clear the filters.
- A tab selection alone leaves the other default filters in effect. Other filters leave the default tab in effect unless the query also names a tab.

For the usage example, `orders-to-pack[tab]=shipped` opens the shipped tab despite `.filter(TAB, "processing")`. A search, sort or page selection alone doesn't suppress the widget's filter defaults.

[`filter` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.filter)

### `default_sort`

Choose a sortable column and direction instead of the resource table's default sort. A sort selected through the widget's query string takes precedence.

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

## Pagination

Numbered tables use the resource's pagination. Cursor and infinite-scroll tables show previous and next cursor controls inside the widget; the widget doesn't scroll infinitely.

### `per_page`

Choose a default page size offered by the resource's table. The resource offers 10, 25, 50 and 100 unless `Table::paginated` sets other sizes. A page size selected in the widget's query string takes precedence.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new().per_page(10)
# }
# fn main() {}
```

An unsupported widget size panics when the widget loads, even if the query string supplies a supported size.

[`per_page` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.per_page)

### `limit`

Show at most the given number of records from the start of the sorted result, without a pager. This suits a list of the five latest orders:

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

Show the first page without pagination controls. The effective page size determines its length unless `limit` supplies a cap. The resource's [pagination guide](../tables/pagination.md) explains the paging modes.

[`without_pagination` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.without_pagination)

## Record actions

### `record_actions`

Offer the resource's record actions on each row, such as **Mark as shipped**. Each action uses the resource's action endpoint and authorization rules. Editable cells stay disabled.

A record action's modal opens over the dashboard. When it needs record-specific content or values, it loads the `actionModal` prop from the resource's list page. The user stays on the dashboard while the modal reads the record.

After a run, the dashboard reloads only the originating widget's prop and `navigationBadges`. For this example, those props are `widget:orders-to-pack` and `navigationBadges`. The widget keeps its tab, search, filters, sort and page or cursor. Other widgets keep their loaded data, so you can work through successive rows without reloading the dashboard.

[`record_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.record_actions)

## Testing

Use `assert_widget_visible` and `assert_widget_hidden` to check placement. Table widgets have no typed `widget_data` access. Check the resource's scoped records and filters through its list with the [table assertions](../testing/tables.md):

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
- Guide: [Build a dashboard](dashboards.md)
- Guide: [Add widgets to resource pages](../resources/widgets.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
