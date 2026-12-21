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
api:
  rust: halogen::widgets::TableWidget
  go: halogenhq.dev/halogen/widgets.TableWidget
---

:::rust
Use `TableWidget<R>` to bring a resource's table to a [dashboard](dashboards.md). Users can work through a queue without leaving the other widgets.
:::

:::go
`widgets.TableWidget[M]` shows the table of the model `M`'s resource in the panel inside a widget.
:::

## Usage

:::rust
In `OrdersToPack`, return a `TableWidget<OrderResource>` from `content`. Open the processing tab by default, show the oldest orders first and enable the resource's row actions.
:::

:::go
Show the processing orders in packing order, with their record actions:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/1]{meta='title="src/admin/widgets/orders_to_pack.rs"'}

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/orders_to_pack.go#widgets/table-widgets/1]{meta='title="admin/widgets/orders_to_pack.go"'}

:::rust
Search, sort, tabs, filters and pagination use the widget's name in the URL. For example, `orders-to-pack[page]=2` loads the second page by refreshing this widget's prop. The table spans the grid by default.

**Binds to** a registered model resource and its model's columns.

**Compiles only on** `R: ModelResource`. Query narrowing also requires `R::Model: HasQuery`.

The widget's visibility ability and the resource's `view_any` both apply. The table keeps the resource's tenant and user scope. It omits saved views, list header actions and toolbar actions. Row navigation and inline editing stay off.
:::

:::go
The table's search, sort, tab, filters and pagination live under the widget's name in the page's query string, such as `orders-to-pack[page]=2`. Its controls reload its own prop and leave the other widgets as they are. The table spans the grid's full width unless its item's `ColumnSpan` says otherwise.

**Binds to:** the resource of `M` that the panel registers, and `M`'s fields as pointers into its probe.

**Checked as it loads:** the panel builds the widget's content for each request, so what Rust's compiler refuses fails the widget's data instead: a field of another struct, a filter's value that isn't text, a list of text or a `schema.FilterValue`, and a limit under one. The application's error handler reports every problem, joined, and the widget shows its fallback.

<details>
<summary>Load error</summary>

The orders to pack with a column whose pointer is to a string variable rather than a field of the order fail with:

```text
the table widget of Order: its columns: a field of type string isn't a column of Order: pass a pointer to one of its columns' fields, such as &p.Name
```

</details>

The resource's `ViewAny` and the item's `VisibleFor` both apply: a user whom either refuses doesn't get the widget, and a panel without a resource of `M` shows it to nobody. The records keep the resource's scope for the user and the tenant. Editable cells and row links are off, and the list's header and toolbar actions aren't embedded.
:::

## Options

:::rust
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
:::

:::go
| Option | Method | Takes | Does |
|---|---|---|---|
| [Resource table](#resource-table) | `widgets.NewTableWidget[M]` | nothing | Uses the resource's table. |
| [Columns](#columns) | `Columns` | `func(p *M) []any` | Selects the columns shown. |
| [Query narrowing](#query-narrowing) | `QueryFunc` | `func(*model.Builder[M]) *model.Builder[M]` | Narrows the scoped records. |
| [Filter defaults](#filter-defaults) | `Filter`, `Tab` | a filter's name and its text, list of text or `schema.FilterValue`; a tab's name | Supplies a default filter or tab. |
| [Sort defaults](#sort-defaults) | `DefaultSort` | `func(p *M) *V`, `table.SortDirection` | Replaces the default sort. |
| [Page size](#page-size) | `PerPage` | `int` | Chooses an offered size. |
| [Record limits](#record-limits) | `Limit`, `WithoutPagination` | `int`; nothing | Leaves out the pager. |
| [Record actions](#record-actions) | `RecordActions` | nothing | Offers the resource's row actions. |

The setters of a widget's place, its span, its loading, its refreshes and who sees it belong to `widgets.Item`, which `widgets.New` returns, in the [widgets package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Item).
:::

## Content

### Resource table

:::rust
Start with `TableWidget::<R>::new()` for the resource's columns and controls. Row actions start disabled. When broadcasting is enabled, resource writes refresh the widget and preserve table state. A column's [summaries](../rust/tables/summaries.md#summaries-of-the-page-and-of-all-records) show in the widget's footer, over every record that it keeps.
:::

:::go
`widgets.NewTableWidget[models.Order]()` starts from the resource's columns and controls. Its record actions are off until `RecordActions` offers them. A column's [summaries](../rust/tables/summaries.md#summaries-of-the-page-and-of-all-records) show in the widget's footer, over every record that it keeps.

[Table widget API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget).
:::

### Columns

:::rust
Select the order number, total and placement date with a tuple. A column hidden from the user stays hidden.
:::

:::go
`Columns` selects the columns in the order that its function returns their fields, as pointers into the probe. A column that the resource's table hides from the user stays hidden:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/2]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/2]{meta='title="admin/widgets/tables.go"'}

:::go
[Columns API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Columns).
:::

### Query narrowing

:::rust
Use `query_with` for a condition that applies across tabs. This example imports `laravel::numeric::Decimal` for a threshold of 500 and includes orders at or above it.
:::

:::go
`QueryFunc` takes the model's builder, already scoped to the records that the resource lets the user reach, and returns it narrowed. It reads what it needs of the widget's `Context`, such as `c.User()`, through its closure. The table's search, filters and sort apply within the records it keeps:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/3]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/3]{meta='title="admin/widgets/tables.go"'}

:::rust
The closure receives a scoped builder. Capture owned values for predicates that depend on widget context. The user's search and filters apply within the result.
:::

:::go
[Query API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.QueryFunc).
:::

### Filter defaults

:::rust
`TableWidget::tab` opens one of the resource's tabs, here the pending orders. A name that isn't one of its tabs opens the table's default tab.
:::

:::go
`Tab` opens one of the table's tabs, as a click on it does, and `Filter` supplies a filter's value by the filter's name. The pending orders start on their tab:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/4]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/4]{meta='title="admin/widgets/tables.go"'}

:::rust
`filter` sets a filter's value by its name, such as one the dashboard's filters choose. A tab in the URL, `orders-to-pack[tab]=processing`, overrides the default tab alone. An explicit set of filters replaces all the filter defaults together. Clearing filters sends an empty `filter[]` to keep those defaults off. Sorting, searching and paging preserve them.
:::

:::go
A filter's value is text, such as a constant of a string type, a list of text, or a `schema.FilterValue` for a filter of several fields. A tab in the query string replaces the default tab alone, and a name that isn't one of the table's tabs opens its default tab. Any filter key in the query string replaces every default filter together, an empty `filter[]` included, which the user sends by clearing the filters. A tab, a search, a sort or another page leaves the default filters on.

[Filter API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Filter) and [Tab API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Tab).
:::

### Sort defaults

:::rust
Choose a sortable column. Descending totals put the largest orders first until the user selects a different sort.
:::

:::go
`DefaultSort` chooses a sortable column and a direction. A sort in the query string takes precedence:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/5]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/5]{meta='title="admin/widgets/tables.go"'}

:::go
[Sort API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.DefaultSort).
:::

## Pagination

### Page size

:::rust
Set `per_page` to a size offered by the resource, typically 10, 25, 50 or 100. This widget starts at ten rows.
:::

:::go
`PerPage` chooses one of the sizes that the resource's table offers: 10, 25, 50 and 100, unless the table's `Paginated` says otherwise. The query string can choose another offered size:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/6]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/6]{meta='title="admin/widgets/tables.go"'}

:::rust
The URL can select another offered size. An unsupported configured size panics at load time even with a valid URL override. Cursor and infinite-scroll tables use previous and next controls inside widgets.
:::

:::go
A size that the table doesn't offer fails the widget's data, even when the query string asks for an offered one:

```text
halogen: TableWidget.PerPage(5) isn't a page size of the orders table, which offers [10 25 50 100]: offer it with the table's Paginated, or choose one of those
```

[Page-size API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.PerPage).
:::

### Record limits

:::rust
To show the five latest orders without a pager, sort newest first and apply `limit(5)`.
:::

:::go
`Limit` shows the first records of the sort, at most that many, without a pager:
:::

::include[../../rust/examples/shop/docs/widgets/src/table_widgets.rs#widgets/table-widgets/7]

::include[../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/7]{meta='title="admin/widgets/tables.go"'}

:::rust
Use `without_pagination()` alone to show the first page at the effective page size. A limit takes precedence. Neither option requests the full result set.
:::

:::go
`WithoutPagination` shows the first page alone, at the page's size unless a limit sets the count. Neither reads every matching record.

[Limit API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Limit).
:::

## Record actions

:::rust
`record_actions()` uses the resource's endpoints and checks for each operation. Modals fetch record data while the dashboard stays open.

After the run, the dashboard refreshes the widget and `navigationBadges`. It keeps the table state and the other widgets' content. Editable cells remain disabled.
:::

:::go
`RecordActions` offers the resource's row actions, with their authorization and their endpoints' checks. A modal loads the record's content from the resource without leaving the dashboard.

After a run, the dashboard reloads the widget's prop and `navigationBadges`. The widget keeps its state, and the other widgets their content. Editable cells stay off.

[Record-action API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.RecordActions).
:::

## Testing

:::rust
Check [widget placement](../rust/testing/pages-and-widgets.md) separately because table widgets have no typed `widget_data` accessor. Test the processing tab through the orders list as staff. Create one processing order and one pending order.
:::

:::go
`halogentest.TableWidgetData[W]` reads the table's data from the page, or from the partial reload of the widget's prop that the browser sends, and checks it against the contract. It returns the `schema.TableWidgetData`: the page of records, what the user may do to each, their record actions and the query that read them, whose `Tab` names the open tab. `halogentest.AssertWidgetVisible[W]` and `AssertWidgetHidden[W]` check who sees the widget, as [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md) shows.

Check the records that a tab or a filter keeps on the resource's own list, which `halogentest.ReadList` reads. Its `AssertCanSeeTableRecords` and `AssertCanNotSeeTableRecords` take the records' route keys, as the [table assertions](../rust/testing/tables.md) do:
:::

::include[../../rust/examples/shop/docs/widgets/tests/samples/table_widgets.rs#widgets/table-widgets/8]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/table-widgets/tests/orders_test.go#widgets/table-widgets/8]{meta='title="tests/orders_test.go"'}

:::rust
[Table assertions](../rust/testing/tables.md) compare route keys. The ID arguments shown here assume ID-based routes. For Shop, use `paid.number` and `pending.number`. Keep the processing order on the page under test.
:::

## See also

:::rust
- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
:::

:::go
- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- How-to: [Add tabs to a list](../rust/tables/tabs.md)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
:::
