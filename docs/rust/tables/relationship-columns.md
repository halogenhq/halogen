---
title: Relationship and aggregate columns
description: Display related values, relation aggregates and computed values, loaded with the rows or after them, with typed TextColumn constructors.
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
roadmap: [P26]
---

A relationship column shows a value of a related record, and an aggregate column counts or totals the related records. A computed column shows what a closure derives from the record. Each is a `TextColumn` constructor over typed paths, and the list reads its values for a whole page at once.

## Usage

In `OrderResource::table`, write the relation and the column paths in each constructor. **Customer** shows the buyer's name. **Lines** counts the order's items, and **Units** sums their quantities, so one line can add several units.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."'}

**Binds to:** a relation of the table's model and, for a value, sum or average, a column of the related model. A computed column takes a closure over the model, and a loaded one a function over a page's keys.

**Compiles only on:** a relation of the model and a column of its related model. Sums and averages take numeric columns, and a computed or loaded value implements `Serialize`. Of these constructors, `relationship` and `count` have `sortable`, and `relationship` alone has `searchable`, for a `String` or `Option<String>` column.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `TextColumn::relationship` | A relation and a related column | Shows the related value, or the list of them. |
| [Related record count](#textcolumncount) | `TextColumn::count` | A relation | Shows a count, which sorts. |
| [Related record presence](#textcolumnexists) | `TextColumn::exists` | A relation | Shows **Yes** or **No**. |
| [Related value sum](#textcolumnsum) | `TextColumn::sum` | A relation and a numeric column | Shows a total, zero without related records. |
| [Related value average](#textcolumnavg) | `TextColumn::avg` | A relation and a numeric column | Shows a mean, empty without values. |
| [Computed values](#textcolumncomputed) | `TextColumn::computed` | A name and an `Fn(&M) -> V` | Computes each row's value. |
| [Values loaded after the rows](#lazy) | `lazy` | Nothing | Computes a computed column's values once the table shows. |
| [Values from another service](#textcolumnloaded) | `TextColumn::loaded` | A name, an `Fn(&M) -> K` and an async `Fn(Vec<K>)` | Reads a page's values in one call, once the table shows. |

The setters of [TextColumn](text-column.md) apply too, and [Column basics](column-basics.md) covers labels, visibility and links.

## Relationship values [#textcolumnrelationship]

`TextColumn::relationship(Order::customer, Customer::name)` shows each order's customer. The column is named after the relation and the column, `customer__name`.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/2]{meta='preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."'}

A record without a related record, or whose related record the relation's filter leaves out, shows an empty cell. A relation to several records, such as tags, shows the list of their values, and leaves out those in the trash when the related model's resource [soft-deletes](../resources/soft-deletes.md) its records, as the column's [export](../resources/exports.md) does. [`url_to_related`](column-basics.md#url_to_related) links each name to the customer's page, and [`url_with`](column-basics.md#url_with) links a cell to a URL of your own.

For a `#[belongs_to]` relation and a column whose type orders, such as text or a number, the list reads that one column with its rows, through Laravel for Rust's `with_max`. Any other relation or column type loads the page's related records together.

`sortable` sorts through a `#[belongs_to]` relation alone, whose foreign key the record holds, and joins the related table. The boot refuses it over another relation. `searchable` matches the related records' text through any relation, ignoring case and accents unless `without_search_folding` says otherwise. It looks in the records that the cell shows: one in the trash that the list leaves out matches nothing.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## Related record count [#textcolumncount]

`TextColumn::count(Customer::orders)` shows how many orders each customer has, under `orders_count`. `sortable` sorts by the count, except in a table that [pages by cursor](pagination.md#page-by-cursor), whose boot refuses the sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/3]{meta='preview="A sortable Orders column with the two customers’ order counts, 7 and 1."'}

When the related model's resource soft-deletes its records, the count and its sort leave the trash out: a customer whose cancelled order sits in the trash counts the orders that the shop still shows. Presence, sums and averages do the same. A related model with no resource in the panel, or whose resource keeps no trash, counts every related record.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## Related record presence [#textcolumnexists]

`TextColumn::exists(Product::order_items)` shows `order_items_exists` under the heading **Ever sold**, as **Yes** or **No** in the user's language. It has no sort. [`IconColumn::exists`](icon-column.md#iconcolumnexists) shows the same check as a check mark or a cross.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/4]{meta='preview="An Ever sold column reading Yes for both the headphones and the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.exists)

## Related value sum [#textcolumnsum]

`TextColumn::sum(Customer::orders, Order::total)` adds up each customer's order totals under `orders_sum_total`, in dollars here. A customer without orders shows zero. A sum has no sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/5]{meta='preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## Related value average [#textcolumnavg]

`TextColumn::avg(Customer::orders, Order::total)` shows each customer's average order under `orders_avg_total`, in dollars here. With no value to average, the cell is empty. An average has no sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/6]{meta='preview="An Average order column with $164.14 for the first customer and $129.00 for the second."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.avg)

## Computed values [#textcolumncomputed]

`TextColumn::computed` takes a name of its own, apart from the table's other columns and the model's attributes, and a closure over the record. The closure runs once for each row of the page, and a value that doesn't serialize shows nothing. The **Contact** cell shows the customer's phone number, or the email without one:

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/7]

`sortable_by` names the model's columns that the column sorts by, in turn: here the email, even where the cell shows a phone number. `searchable_by` names the columns that the search looks in. Each call takes columns of one type, so the optional phone and the required email take one call each. A [browser table](client-side.md) refuses `sortable_by` at boot, since the browser sorts the values that it shows.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

### Values loaded after the rows [#lazy]

`lazy()` keeps a computed column's values out of the list's rows, so the rows don't wait for a slow closure. These orders pass the `fraud_risk` function to `computed`: US and Canadian orders are **Low**, gift-wrapped orders elsewhere **Review**, and the others **Medium**.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/8]{meta='title="src/admin/resources/orders.rs"'}

The cell shows a skeleton, which a screen reader reads as **Loading Fraud risk…**. Once the table is in view, the page asks for the `lazyStates` prop with the route keys of the rows that wait, as `lazy[]=10263&lazy[]=10264`. The server computes the values for those records alone, a page's worth at a time, and the page's URL stays as it is. The values render as the rows' own would, Markdown and HTML sanitized.

A row waits again whenever it arrives anew: the next rows of a list that scrolls, another page or search, and a refresh, a poll, a live update or a cell's write that brings the row back. A [relation manager's](../resources/relation-managers.md) and a table widget's rows carry the value with them. [Keep large tables fast](large-tables.md#show-the-list-before-its-records) weighs `lazy` against the list's other loads.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.lazy)

### Values from another service [#textcolumnloaded]

A computed column runs once for each record, so a value that a service holds would cost a request a row. `TextColumn::loaded` takes a name, a closure that gives each record's key, and an async function that receives the keys of the page's records and returns a `HashMap` of their values. These orders show where the carrier has each:

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/10]{meta='title="src/admin/resources/orders.rs"'}

The column is lazy. The rows show first, and one request to the carrier fills the cells. An order whose number the map lacks shows the column's placeholder, **Not with the carrier**. An error from the function fails the request, as any of a page's does, so return an empty map when the list should show without the carrier's answers. The column has no sort and no search, and it stays empty in relation managers and table widgets.

The View page shows the same value with [`TextEntry::loaded`](../infolists/text-entry.md#textentryloaded), which takes the same function.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.loaded)

## Testing

The test creates an order without items and searches the list for its number, so the order is the first row. It checks that `records.data.0.items_count` is zero.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/relationship_columns.rs#tables/relationship-columns/9]{meta='title="tests/tables.rs"'}

`assert_computed_column_exists` checks a computed column by name. `sort_relationship` and `sort_computed` sort the list as a click on the header does. A lazy column is absent from `records.data`: open the list with `lazy[]=<route key>` in its query, reload its values with `reload_only(&["lazyStates"])`, and compare `lazyStates.<route key>.<column>` with `equals`. [Test tables](../testing/tables.md) covers each helper.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Sort a table](sort.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
