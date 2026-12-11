---
title: Table widgets
description: Embed a resource’s scoped table with independent state, pagination and authorized record actions.
type: reference
related:
  - widgets/write-a-widget
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: TableWidget
---

`TableWidget<R>` displays the registered resource's table inside a widget.

## Usage

Show processing orders in packing order and retain their record actions:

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

Search, sort, tabs, filters and pagination belong to this widget's URL namespace, such as `orders-to-pack[page]=2`. Controls reload its prop without replacing other widgets. The table spans the full grid by default.

**Binds to:** a model resource registered on the panel and its model's typed columns.

**Compiles only on:** `R: ModelResource`; query narrowing additionally requires its model to implement `HasQuery`. A column from another model fails the model-column bound.

The resource's `view_any` and the widget's visibility ability both apply. Records retain the resource's user and tenant scope. Editable cells and row navigation are disabled. Resource-list header actions, toolbar actions and saved views aren't embedded.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Resource table](#resource-table) | `new` | no argument | Uses the resource table. |
| [Columns](#columns) | `columns` | model-column tuple | Selects displayed columns. |
| [Query narrowing](#query-narrowing) | `query_with` | `Fn(Builder<Order>) -> Builder<Order>` | Narrows scoped records. |
| [Filter defaults](#filter-defaults) | `filter` | name, `FilterValue` | Supplies default filter or tab. |
| [Sort defaults](#sort-defaults) | `default_sort` | column, direction | Replaces the default sort. |
| [Page size](#page-size) | `per_page` | `u64` | Chooses an offered size. |
| [Record limits](#record-limits) | `limit`, `without_pagination` | count; no argument | Omits the pager. |
| [Record actions](#record-actions) | `record_actions` | no argument | Enables resource row actions. |

Use shared [registration options](write-a-widget.md#place-and-load-a-widget) for grid placement, loading and visibility.

## Content

### Resource table

`TableWidget::<R>::new()` starts with the resource's columns and controls. Record actions are off until enabled. In a broadcasting panel, resource writes refresh table widgets automatically while retaining state.

[Table widget API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html).

### Columns

Select columns in tuple order. A field hidden from the acting user remains hidden:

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

[Columns API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.columns).

### Query narrowing

`query_with` takes and returns the model's builder. Capture owned context values in the closure. Resource scope and later table filters still apply:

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

[Query API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.query_with).

### Filter defaults

Supply named defaults, using `TAB` for a tab:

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

An explicit tab overrides only the default tab. Other filter keys suppress all non-tab defaults together, including an empty `filter[]` when the user clears filters. A tab alone leaves other defaults active; search, sort and page changes don't suppress them.

[Filter API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.filter).

### Sort defaults

Choose a sortable column and direction. An explicit URL sort takes precedence:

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

[Sort API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.default_sort).

## Pagination

### Page size

Choose a size the resource offers, normally 10, 25, 50 or 100. The URL can select another offered size:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::TableWidget;
# use crate::admin::resources::OrderResource;
# fn table() -> TableWidget<OrderResource> {
TableWidget::<OrderResource>::new().per_page(10)
# }
# fn main() {}
```

An unsupported configured size panics when loading content, even when the URL supplies a supported size. Cursor and infinite-scroll resource tables use previous/next cursor controls inside widgets.

[Page-size API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.per_page).

### Record limits

`limit` caps the first sorted records and removes pagination controls:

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

`without_pagination` shows only the first page at the effective page size, unless a limit supplies the cap. It doesn't fetch every matching record.

[Limit API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.limit).

## Record actions

`record_actions()` enables the resource's row actions with their authorization and endpoint checks. A modal loads record content from the resource without leaving the dashboard.

After a run, the dashboard reloads the originating widget prop and `navigationBadges`. It retains that widget's state and other widgets' content. Editable cells remain disabled.

[Record-action API](https://docs.rs/halogen/latest/halogen/widgets/struct.TableWidget.html#method.record_actions).

## Testing

Assert widget visibility, then test the resource's scoped records through its list. Table widgets don't expose typed `widget_data` access:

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

[Table assertions](../testing/tables.md) cover row and filter checks; [widget assertions](../testing/pages-and-widgets.md) cover placement.


## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
