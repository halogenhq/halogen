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

A relationship column shows a value of a related record, and an aggregate column counts or totals the related records. A computed column shows what a function computes from the record. Each is a constructor of the `table` package, and the list reads its values for a whole page at once.

## Usage

In the resource's `Table`, pass a pointer to the probe's field of a relationship, and the related model's column by name. **Customer** shows the buyer's name. **Lines** counts the order's items, and **Units** sums their quantities, so one line can add several units.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/1]{meta='title="admin/orders.go"'}

**Binds to:** a field of the model that Laravel Go tags as a relationship (`model:"belongs_to"`, `model:"has_many"` and the others) and, for a value, sum or average, a column of its related model. An aggregate also needs a field of the model tagged for it, as `model:"count"`. A computed column takes a function over the table's model, and a loaded one a function over a page's keys.

**Checked at boot:** the field is one of the model's relationships, and not a `morph_to`. The column is one of the related model's, and each aggregate has its field. A column's formats are checked against its value's type, as [text formatting](text-formatting.md#usage) describes. An aggregate that sorts or searches fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the orders_sum_total column aggregates records, which the list neither sorts nor searches by: leave Sortable and Searchable off
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `table.NewRelationshipTextColumn` | A relationship's field and a related column | Shows the related value, or the list of them. |
| [Related record count](#textcolumncount) | `table.NewCountTextColumn` | A relationship's field | Shows a count, which sorts. |
| [Related record presence](#textcolumnexists) | `table.NewExistsTextColumn` | A relationship's field | Shows **Yes** or **No**. |
| [Related value sum](#textcolumnsum) | `table.NewSumTextColumn` | A relationship's field and a numeric column | Shows a total, zero without related records. |
| [Related value average](#textcolumnavg) | `table.NewAvgTextColumn` | A relationship's field and a numeric column | Shows a mean, empty without values. |
| [Computed values](#textcolumncomputed) | `table.NewComputedTextColumn` | A name and a `func(context.Context, *M) V` | Computes each row's value. |
| [Values loaded after the rows](#lazy) | `Lazy` | Nothing | Computes a computed column's values once the table shows. |
| [Values from another service](#textcolumnloaded) | `table.NewLoadedTextColumn` | A name, a `func(*M) K` and a `func(context.Context, []K) (map[K]V, error)` | Reads a page's values in one call, once the table shows. |

The setters of [TextColumn](text-column.md) apply too, and [Column basics](column-basics.md) covers labels, visibility and links.

## Relationship values [#textcolumnrelationship]

`table.NewRelationshipTextColumn(&o.Customer, "name")` shows each order's customer. The column is named after the relationship and the column, `customer__name`.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/2]{meta='title="admin/orders.go"'}

A record without a related record, its foreign key `NULL` or naming no record, shows an empty cell. [`URLToRelated`](column-basics.md#url_to_related) links each name to the customer's page, and [`URLFunc`](column-basics.md#url_with) links a cell to a URL of your own.

The list loads the related records with the page, in one query for each relationship, and sends the browser the column's value alone. A customer's email or long notes stay on the server in a list that shows their name.

A relationship to several records, such as `&p.Tags` over a `[]models.Tag` field tagged `model:"belongs_to_many"`, shows the list of their values, which [`List`, `Bulleted` and `LimitList`](text-formatting.md#lists) format. The list leaves out the records in the trash when the related model's resource [soft-deletes](../../resources/soft-deletes.md) them, and so does the column's [export](../../resources/exports.md#exports). The boot checks the formats against a list of the related column's type, and a relationship to one record's against that type alone, so `Bulleted` on `customer__name` fails the boot.

[Sorting](sort.md) goes through a `belongs_to` alone, and `Sortable` over another kind of relationship fails the boot. `Searchable` matches the related records' text through any relationship to one model, and looks in the records that the cell shows: one in the trash that the list leaves out matches nothing. In a table that pages by cursor, the boot refuses a sort by a related value that may be `NULL`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipTextColumn)

## Related record count [#textcolumncount]

`table.NewCountTextColumn(&c.Orders)` shows how many orders each customer has, under `orders_count`, which the model holds in its field tagged `model:"count"`, as Laravel Go loads a count. `Sortable` sorts by it, with no related records as 0, except in a table that pages by cursor, whose boot refuses the sort. `Searchable` fails the boot, since a search can't look in a count.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/3]{meta='title="admin/customers.go"'}

When the related model's resource soft-deletes its records, the count and its sort leave the trash out: a customer whose cancelled order sits in the trash counts the orders that the shop still shows. [Presence](#textcolumnexists), [sums](#textcolumnsum) and [averages](#textcolumnavg) do the same. A related model with no resource in the panel, or whose resource keeps no trash, counts every related record. [Delete, trash and restore records](../../resources/soft-deletes.md) sets the trash up.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewCountTextColumn)

## Related record presence [#textcolumnexists]

`table.NewExistsTextColumn(&p.OrderItems)` shows `order_items_exists` under the heading **Ever sold**, as **Yes** or **No** in the user's language. The model holds it in a field tagged `model:"exists=order_items"`. It has no sort. [`table.NewExistsIconColumn`](icon-column.md#iconcolumnexists) shows the same check as a check mark or a cross.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/4]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewExistsTextColumn)

## Related value sum [#textcolumnsum]

`table.NewSumTextColumn(&c.Orders, "total")` adds up each customer's order totals under `orders_sum_total`, in dollars here. The model holds it in a field tagged `model:"sum=orders.total"`. A customer without orders shows zero. A sum has no sort.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/5]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSumTextColumn)

## Related value average [#textcolumnavg]

`table.NewAvgTextColumn(&c.Orders, "total")` shows each customer's average order under `orders_avg_total`, in dollars here. The model holds it in a field tagged `model:"avg=orders.total"`. With no value to average, the cell is empty. An average has no sort.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/6]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewAvgTextColumn)

## Computed values [#textcolumncomputed]

`table.NewComputedTextColumn` takes a name of its own, apart from the table's other columns and the model's attributes, and a function of the request's context and the record. The function runs once for each row of the page, and a value that doesn't encode as JSON shows nothing. The **Contact** cell shows the customer's phone number, or the email without one:

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/7]{meta='title="admin/customers.go"'}

The type that the function returns is the column's, which the boot checks its formats against: a `time.Time` takes `Date`, a `[]string` takes `Bulleted`, and `any` takes neither. A function over another model than the table's fails the boot.

`SortableBy` names the model's columns that the column sorts by, in turn: here the email, even where the cell shows a phone number. `SearchableBy` names the columns that the search looks in, the phone and the email in one call. `Sortable` without `SortableBy`, or `Searchable` without `SearchableBy`, fails the boot. So does `SortableBy` in a [browser table](client-side.md), since the browser sorts the values that it shows.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewComputedTextColumn)

### Values loaded after the rows [#lazy]

`Lazy` keeps a computed column's values out of the list's rows, so the rows don't wait for a slow function. These orders pass the `fraudRisk` function to `NewComputedTextColumn`: US and Canadian orders are **Low**, gift-wrapped orders elsewhere **Review**, and the others **Medium**.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/fraud_risk.go#tables/relationship-columns/8]{meta='title="admin/orders.go"'}

The cell shows a skeleton, which a screen reader reads as **Loading Fraud risk…**. Once the table is in view, the page asks for the `lazyStates` prop with the route keys of the rows that wait, as `lazy[]=10263&lazy[]=10264`. The server runs the function for those records alone, a page's worth at a time, and the page's URL stays as it is. The values render as the rows' own would, Markdown and HTML sanitized. `Lazy` on a column that isn't computed fails the boot.

A row waits again whenever it arrives anew: the next rows of a list that scrolls, another page or search, and a refresh, a poll, a live update or a cell's write that brings the row back. A [relation manager's](../../resources/relation-managers.md) and a table widget's rows carry the value with them. [Keep large tables fast](large-tables.md#show-the-list-before-its-records) weighs `Lazy` against the list's other loads.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Lazy)

### Values from another service [#textcolumnloaded]

A computed column runs once for each record, so a value that a service holds would cost a request a row. `table.NewLoadedTextColumn` takes a name, a function that gives each record's key, and a function that receives the request's context with the keys of the page's records and returns a map of their values. These orders show where the carrier has each:

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/deliveries.go#tables/relationship-columns/10]{meta='title="admin/deliveries.go"'}

The column is lazy. The rows show first, and one request to the carrier fills the cells. An order whose number the map lacks shows the column's placeholder, **Not with the carrier**. An error from the function fails the request, as any of a page's does, so return an empty map when the list should show without the carrier's answers. `Sortable`, `Searchable`, `SortableBy` or `SearchableBy` on the column fails the boot, and it stays empty in relation managers and table widgets.

The View page shows the same value with [`entries.NewLoadedTextEntry`](../infolists/text-entry.md#textentryloaded), which takes the same function.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#NewLoadedTextColumn)

## Testing

The test creates an order without items and searches the list for its number, so the order is the first row. `AssertProp` checks that `records.data.0.items_count` is zero.

::include[../../../go/examples/shop/docs/tables/relationship-columns/tests/orders_test.go#tables/relationship-columns/9]{meta='title="tests/orders_test.go"'}

`halogentest.ReadList(t, page).AssertTableColumnExists(name)` checks a column by name, and `?sort=customer__name` sorts by a relationship's column. A lazy column is absent from `records.data`: open the list with `lazy[]=<route key>` in its query, reload its values with `ReloadOnly("lazyStates")`, and compare `lazyStates.<route key>.<column>`. [Test tables](../testing/tables.md) covers each helper.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Sort a table](sort.md)
- How-to: [Delete, trash and restore records](../../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
