---
title: Relationship and aggregate columns
description: Display related values, relation aggregates and computed values, loaded with the rows or after them, with the table package's TextColumn constructors.
type: reference
related:
  - tables/text-column
  - tables/icon-column
  - tables/sort
  - tables/search
  - tables/large-tables
prerequisites:
  - tables
filament: TextColumn
---

A relationship or aggregate column shows related data beside each record, read through the model's relationships for the whole page at once. A computed column shows what a function computes from the record.

## Usage

In the resource's `Table`, pass a pointer to the probe's field of a relationship, and the related model's column by name.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/1]{meta='title="admin/orders.go"'}

**Binds to:** a field of the model that Laravel for Go tags as a relationship (`model:"belongs_to"`, `model:"has_many"` and the others) and a column of its related model, or a function over the table's model.

**Checked at boot:** the field is one of the model's relationships, the column one of the related model's, and each aggregate is held by a field of the model tagged for it, as `model:"count"`. A column's formats are checked against its value's type, as [text formatting](text-formatting.md#usage) describes. An aggregate column that sorts or searches fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the orders_sum_total column aggregates records, which the list neither sorts nor searches by: leave Sortable and Searchable off
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `table.NewRelationshipTextColumn` | A relationship's field and a related column | Shows the related value, or the list of them. Searches it, and sorts by it through a belongs-to. |
| [Related record count](#textcolumncount) | `table.NewCountTextColumn` | A relationship's field | Shows a sortable count. |
| [Related record presence](#textcolumnexists) | `table.NewExistsTextColumn` | A relationship's field | Shows **Yes** or **No**. |
| [Related value sum](#textcolumnsum) | `table.NewSumTextColumn` | A relationship's field and a numeric column | Shows a total, zero without contributions. |
| [Related value average](#textcolumnavg) | `table.NewAvgTextColumn` | A relationship's field and a numeric column | Shows a mean, empty without contributions. |
| [Computed values](#textcolumncomputed) | `table.NewComputedTextColumn` | A name and a `func(context.Context, *M) V` | Computes each row's value. |
| [Values loaded after the rows](#lazy) | `Lazy` | None | Computes a computed column's values once the rows show. |
| [Values from another service](#textcolumnloaded) | `table.NewLoadedTextColumn` | A name, a `func(*M) K` and a `func(context.Context, []K) (map[K]V, error)` | Reads a page's values in one call, once the rows show. |

The setters of [TextColumn](text-column.md) apply too.

## Relationship values [#textcolumnrelationship]

Pass a pointer to the relationship's field and the related model's column. The column is named after both, `customer__name` here.

The list loads the related records with the page, in one query for each relationship, and sends the browser the column's value alone. A customer's email or long notes stay on the server in a list that shows their name.

A relationship to several records, such as `&p.Tags` over a `[]models.Tag` field tagged `model:"belongs_to_many"`, shows the list of their values, which [`List`, `Bulleted` and `LimitList`](text-formatting.md#lists) format. The boot checks the column's formats against a list of the related column's type, and a relationship to one record's against that type alone, so `Bulleted` on `customer__name` fails the boot.

[Sorting](sort.md) and [search](search.md) need a `belongs_to`: `Sortable` or `Searchable` over another kind of relationship fails the boot.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/2]{meta='title="admin/orders.go"'}

A record without a related record, its foreign key `NULL` or naming no record, shows an empty cell. [`URLToRelated`](column-basics.md#url_to_related) links each name to the customer's page, and [`URLFunc`](column-basics.md#url_with) links a cell to a URL of your own.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipTextColumn)

## Related record count [#textcolumncount]

`table.NewCountTextColumn` shows the number of related records under `{relationship}_count`, which the model holds in its field tagged `model:"count"`, as Laravel for Go loads a count. It sorts, with no related records as 0, except on cursor pages, whose boot check refuses a count's sort.

When the panel's resource of the related model soft-deletes its records, the count leaves those in the trash out: a customer whose cancelled order sits in the trash counts the orders that the store still shows. The same holds for [presence](#textcolumnexists), [sums](#textcolumnsum) and [averages](#textcolumnavg). A related model with no resource in the panel, or whose resource keeps no trash, counts every related record. [Delete, trash and restore records](../resources/soft-deletes.md) sets the trash up.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/3]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewCountTextColumn)

## Related record presence [#textcolumnexists]

`table.NewExistsTextColumn` shows `{relationship}_exists`, held in a field tagged `model:"exists=<relationship>"`, as **Yes** or **No** in the user's language. It doesn't sort. [`table.NewExistsIconColumn`](icon-column.md#iconcolumnexists) shows the same check as a check mark or a cross.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/4]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewExistsTextColumn)

## Related value sum [#textcolumnsum]

`table.NewSumTextColumn` adds up a numeric column of the related records under `{relationship}_sum_{column}`, held in a field tagged `model:"sum=<relationship>.<column>"`. The value is zero when no related record contributes. It doesn't sort.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/5]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSumTextColumn)

## Related value average [#textcolumnavg]

`table.NewAvgTextColumn` averages a numeric column of the related records under `{relationship}_avg_{column}`, held in a field tagged `model:"avg=<relationship>.<column>"`. With no value to average, the cell is empty. It doesn't sort.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/6]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewAvgTextColumn)

## Computed values [#textcolumncomputed]

`table.NewComputedTextColumn` takes a name of its own, apart from the table's other columns and the model's attributes, and a function of the request's context and the record. The function runs once for each row of the page, and a value that doesn't encode as JSON shows nothing.

The type that the function returns is the column's, which the boot checks its formats against: a `time.Time` takes `Date`, a `[]string` takes `Bulleted`, and `any` takes neither. `SortableBy` names the stored columns that the column sorts by, in turn, and `SearchableBy` the columns that the search looks in. `Sortable` or `Searchable` on a computed column fails the boot, and so does `SortableBy` on a [browser table](client-side.md), since the browser sorts the values that it shows.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/7]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewComputedTextColumn)

### Values loaded after the rows [#lazy]

`Lazy` keeps a computed column's values out of the list's rows, so the rows don't wait for a slow function. The cell shows a pulsing placeholder, which a screen reader reads as **Loading Fraud risk…**. Once any part of the table is in view, the page asks for the `lazyStates` prop with the route keys of the rows that wait, as `lazy[]=10263&lazy[]=10264`. The server runs the function for those records alone, a page's worth at a time, and the page's URL stays as it is. The values render as the rows' own would, Markdown and HTML sanitized. `Lazy` on a column that isn't computed fails the boot.

A row waits again whenever it arrives anew: the next rows of a list that scrolls infinitely, another page or search, and a refresh, a poll, a live update or a cell's write that brings the row back. Each asks for its own rows' values, so a value never outlives the row that it was computed for.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/fraud_risk.go#tables/relationship-columns/8]{meta='title="admin/orders.go"'}

The function runs on the request, as every computed column's does. A [relation manager's](../resources/relation-managers.md) and a table widget's rows carry the value with them. [Keep large tables fast](large-tables.md#show-the-list-before-its-records) weighs `Lazy` against the list's other loads.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Lazy)

### Values from another service [#textcolumnloaded]

A computed column runs once for each record, so a value that a service holds would cost a request a row. `table.NewLoadedTextColumn` takes a name, a function that gives each record's key, and a function that receives the request's context with the keys of the page's records and returns a map of their values. These orders show where the carrier has each:

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/deliveries.go#tables/relationship-columns/10]{meta='title="admin/deliveries.go"'}

The column is lazy. The rows show first, and one request to the carrier fills the cells. An order that the carrier doesn't know shows the placeholder. An error from the function fails the request, as any of a page's does, so return an empty map when the list should show without the carrier's answers. `SortableBy` or `SearchableBy` on the column fails the boot, and it stays empty in relation managers and table widgets.

The View page shows the same value with [`entries.NewLoadedTextEntry`](../infolists/text-entry.md#textentryloaded), which takes the same function.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewLoadedTextColumn)

## Testing

Compare the keys that the list gives each row, such as `items_count`, with `AssertProp`. `halogentest.ReadList(t, page).AssertTableColumnExists(name)` checks a column by name, and `?sort=customer__name` sorts by a relationship's column.

A lazy column is absent from `records.data`. Open the list with `lazy[]=<route key>`, reload its values with `ReloadOnly("lazyStates")`, and compare `lazyStates.<route key>.<column>`. [Test tables](../testing/tables.md) covers each helper.

::include[../../../go/examples/shop/docs/tables/relationship-columns/tests/orders_test.go#tables/relationship-columns/9]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Keep large tables fast](large-tables.md)
- Reference: [IconColumn](icon-column.md)
- How-to: [Sort a table](sort.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
