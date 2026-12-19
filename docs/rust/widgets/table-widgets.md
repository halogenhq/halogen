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

Use `TableWidget<R>` to bring a resource's table to a [dashboard](dashboards.md). Users can work through a queue without leaving the other widgets.

## Usage

In `OrdersToPack`, return a `TableWidget<OrderResource>` from `content`. Open the processing tab by default, show the oldest orders first and enable the resource's row actions.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/1]{meta='title="src/admin/widgets/orders_to_pack.rs"'}

Search, sort, tabs, filters and pagination use the widget's name in the URL. For example, `orders-to-pack[page]=2` loads the second page by refreshing this widget's prop. The table spans the grid by default.

**Binds to** a registered model resource and its model's columns.

**Compiles only on** `R: ModelResource`. Query narrowing also requires `R::Model: HasQuery`.

The widget's visibility ability and the resource's `view_any` both apply. The table keeps the resource's tenant and user scope. It omits saved views, list header actions and toolbar actions. Row navigation and inline editing stay off.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Resource table](#resource-table) | `new` | No argument | Use the resource's table |
| [Columns](#columns) | `columns` | Model column tuple | Pick columns in display order |
| [Query narrowing](#query-narrowing) | `query_with` | `Fn(Builder<Order>) -> Builder<Order>` for orders | Limit the query |
| [Filter defaults](#filter-defaults) | `filter`, `tab` | Name and filter value, or a tab's name | Start with a filter or a tab |
| [Sort defaults](#sort-defaults) | `default_sort` | Column and direction | Choose the initial sort |
| [Page size](#page-size) | `per_page` | `u64` | Select an offered size |
| [Record limits](#record-limits) | `limit`, `without_pagination` | Count or no argument | Hide the pager |
| [Record actions](#record-actions) | `record_actions` | No argument | Enable row actions |

Choose span, loading and visibility through [widget registration](write-a-widget.md#place-and-load-a-widget).

## Content

### Resource table

Start with `TableWidget::<R>::new()` for the resource's columns and controls. Row actions start disabled. When broadcasting is enabled, resource writes refresh the widget and preserve table state. A column's [summaries](../tables/summaries.md#summaries-of-the-page-and-of-all-records) show in the widget's footer, over every record that it keeps.

### Columns

Select the order number, total and placement date with a tuple. A column hidden from the user stays hidden.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/2]

### Query narrowing

Use `query_with` for a condition that applies across tabs. This example imports `laravel::numeric::Decimal` for a threshold of 500 and includes orders at or above it.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/3]

The closure receives a scoped builder. Capture owned values for predicates that depend on widget context. The user's search and filters apply within the result.

### Filter defaults

`TableWidget::tab` opens one of the resource's tabs, here the pending orders. A name that isn't one of its tabs opens the table's default tab.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/4]

`filter` sets a filter's value by its name, such as one the dashboard's filters choose. A tab in the URL, `orders-to-pack[tab]=processing`, overrides the default tab alone. An explicit set of filters replaces all the filter defaults together. Clearing filters sends an empty `filter[]` to keep those defaults off. Sorting, searching and paging preserve them.

### Sort defaults

Choose a sortable column. Descending totals put the largest orders first until the user selects a different sort.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/5]

## Pagination

### Page size

Set `per_page` to a size offered by the resource, typically 10, 25, 50 or 100. This widget starts at ten rows.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/6]

The URL can select another offered size. An unsupported configured size panics at load time even with a valid URL override. Cursor and infinite-scroll tables use previous and next controls inside widgets.

### Record limits

To show the five latest orders without a pager, sort newest first and apply `limit(5)`.

::include[../../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/7]

Use `without_pagination()` alone to show the first page at the effective page size. A limit takes precedence. Neither option requests the full result set.

## Record actions

`record_actions()` uses the resource's endpoints and checks for each operation. Modals fetch record data while the dashboard stays open.

After the run, the dashboard refreshes the widget and `navigationBadges`. It keeps the table state and the other widgets' content. Editable cells remain disabled.

## Testing

Check [widget placement](../testing/pages-and-widgets.md) separately because table widgets have no typed `widget_data` accessor. Test the processing tab through the orders list as staff. Create one processing order and one pending order.

::include[../../../rust/examples/shop/docs/widgets/tests/samples/table_widgets.rs#widgets/table-widgets/8]{meta='title="tests/orders.rs"'}

[Table assertions](../testing/tables.md) compare route keys. The ID arguments shown here assume ID-based routes. For Shop, use `paid.number` and `pending.number`. Keep the processing order on the page under test.

## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
