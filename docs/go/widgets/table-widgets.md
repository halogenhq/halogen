---
title: Table widgets
description: Embed a resource's scoped table with its own query string, pagination and authorized record actions.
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

`widgets.TableWidget[M]` shows the table of the model `M`'s resource in the panel inside a widget.

## Usage

Show the processing orders in packing order, with their record actions:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/orders_to_pack.go#widgets/table-widgets/1]{meta='title="admin/widgets/orders_to_pack.go"'}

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

## Options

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

## Content

### Resource table

`widgets.NewTableWidget[models.Order]()` starts from the resource's columns and controls. Its record actions are off until `RecordActions` offers them. A column's [summaries](../tables/summaries.md#summaries-of-the-page-and-of-all-records) show in the widget's footer, over every record that it keeps.

[Table widget API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget).

### Columns

`Columns` selects the columns in the order that its function returns their fields, as pointers into the probe. A column that the resource's table hides from the user stays hidden:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/2]{meta='title="admin/widgets/tables.go"'}

[Columns API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Columns).

### Query narrowing

`QueryFunc` takes the model's builder, already scoped to the records that the resource lets the user reach, and returns it narrowed. It reads what it needs of the widget's `Context`, such as `c.User()`, through its closure. The table's search, filters and sort apply within the records it keeps:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/3]{meta='title="admin/widgets/tables.go"'}

[Query API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.QueryFunc).

### Filter defaults

`Tab` opens one of the table's tabs, as a click on it does, and `Filter` supplies a filter's value by the filter's name. The pending orders start on their tab:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/4]{meta='title="admin/widgets/tables.go"'}

A filter's value is text, such as a constant of a string type, a list of text, or a `schema.FilterValue` for a filter of several fields. A tab in the query string replaces the default tab alone, and a name that isn't one of the table's tabs opens its default tab. Any filter key in the query string replaces every default filter together, an empty `filter[]` included, which the user sends by clearing the filters. A tab, a search, a sort or another page leaves the default filters on.

[Filter API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Filter) and [Tab API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Tab).

### Sort defaults

`DefaultSort` chooses a sortable column and a direction. A sort in the query string takes precedence:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/5]{meta='title="admin/widgets/tables.go"'}

[Sort API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.DefaultSort).

## Pagination

### Page size

`PerPage` chooses one of the sizes that the resource's table offers: 10, 25, 50 and 100, unless the table's `Paginated` says otherwise. The query string can choose another offered size:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/6]{meta='title="admin/widgets/tables.go"'}

A size that the table doesn't offer fails the widget's data, even when the query string asks for an offered one:

```text
halogen: TableWidget.PerPage(5) isn't a page size of the orders table, which offers [10 25 50 100]: offer it with the table's Paginated, or choose one of those
```

[Page-size API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.PerPage).

### Record limits

`Limit` shows the first records of the sort, at most that many, without a pager:

::include[../../../go/examples/shop/docs/widgets/table-widgets/widgets/tables.go#widgets/table-widgets/7]{meta='title="admin/widgets/tables.go"'}

`WithoutPagination` shows the first page alone, at the page's size unless a limit sets the count. Neither reads every matching record.

[Limit API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.Limit).

## Record actions

`RecordActions` offers the resource's row actions, with their authorization and their endpoints' checks. A modal loads the record's content from the resource without leaving the dashboard.

After a run, the dashboard reloads the widget's prop and `navigationBadges`. The widget keeps its state, and the other widgets their content. Editable cells stay off.

[Record-action API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#TableWidget.RecordActions).

## Testing

`halogentest.TableWidgetData[W]` reads the table's data from the page, or from the partial reload of the widget's prop that the browser sends, and checks it against the contract. It returns the `schema.TableWidgetData`: the page of records, what the user may do to each, their record actions and the query that read them, whose `Tab` names the open tab. `halogentest.AssertWidgetVisible[W]` and `AssertWidgetHidden[W]` check who sees the widget, as [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) shows.

Check the records that a tab or a filter keeps on the resource's own list, which `halogentest.ReadList` reads. Its `AssertCanSeeTableRecords` and `AssertCanNotSeeTableRecords` take the records' route keys, as the [table assertions](../testing/tables.md) do:

::include[../../../go/examples/shop/docs/widgets/table-widgets/tests/orders_test.go#widgets/table-widgets/8]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- How-to: [Add tabs to a list](../tables/tabs.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
