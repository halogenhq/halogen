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

Use a relationship column to show a related value, an aggregate to summarize related records or a computed column to derive a value from the row.

## Usage

In `OrderResource::table`, write the relation and column paths directly in each constructor. **Customer** shows the buyer's name. **Lines** counts item records. **Units** sums their quantities, so a single line can contribute several units.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."'}

**Binds to:** a relation of the table model and, where needed, a column of the related model. A computed column takes a closure over the table model, and a loaded one a function over a page's keys.

**Compiles only on:** matching relation and column types. Sums and averages require numeric inputs. Computed results must implement `Serialize`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `TextColumn::relationship` | Relation and related column | Displays a column from the related model. |
| [Related record count](#textcolumncount) | `TextColumn::count` | Relation | Counts related records and supports sorting. |
| [Related record presence](#textcolumnexists) | `TextColumn::exists` | Relation | Answers whether a related record exists. |
| [Related value sum](#textcolumnsum) | `TextColumn::sum` | Relation and numeric column | Adds the related values. |
| [Related value average](#textcolumnavg) | `TextColumn::avg` | Relation and numeric column | Finds their mean. |
| [Computed values](#textcolumncomputed) | `TextColumn::computed` | Name and `Fn(&M) -> V` | Derives a value from the record. |
| [Values loaded after the rows](#lazy) | `lazy` | Nothing | Defers computation until the table appears. |
| [Values from another service](#textcolumnloaded) | `TextColumn::loaded` | Name, `Fn(&M) -> K` and an async `Fn(Vec<K>)` | Reads a page's values in one call, once the table appears. |

See [Column basics](column-basics.md) for placement, visibility and links.

## Relationship values [#textcolumnrelationship]

For an order's customer, `TextColumn::relationship` combines `Order::customer` and `Customer::name`. The resource macro names the result `customer__name`.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/2]{meta='preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."'}

A missing key or a customer excluded by the relation's filter leaves the cell empty. [`url_to_related`](column-basics.md#url_to_related) links each name to the customer's page, and [`url_with`](column-basics.md#url_with) links a cell to a URL of your own.

For an orderable value on a `#[belongs_to]` relation, Halogen reads only the requested column. Laravel for Rust's `with_max` applies the relation's owner key and filter to that single related record. The database uses a subquery, or one query for the page's foreign keys when the list already joins another table.

For a value without ordering, such as `bool`, or another relation kind, Halogen loads complete related records in a batch. A collection supplies one value per related record. If its resource [soft-deletes records](../resources/soft-deletes.md), the collection omits the trash.

Sorting by related text requires `#[belongs_to]` and joins the related table under the column name. Search can also match text across other relation types. CSV exports load related values one page at a time.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## Related record count [#textcolumncount]

`TextColumn::count` returns `{relation}_count`. On a customer row, `orders_count` gives the number of orders. You can sort by this count except with [cursor paging](pagination.md#page-by-cursor), which rejects the sort at boot.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/3]{meta='preview="A sortable Orders column with the two customers’ order counts, 7 and 1."'}

When the related resource uses soft deletes, counts and their ordering exclude trashed records. The same rule applies to presence, sums and averages. Without that resource or its soft-delete setting, the aggregate includes every record in the relation.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## Related record presence [#textcolumnexists]

In the products table, `TextColumn::exists` gives `order_items_exists` the heading **Ever sold**. It displays a localized **Yes** or **No**. Use [`IconColumn::exists`](icon-column.md#iconcolumnexists) for a check or cross. Presence has no sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/4]{meta='preview="An Ever sold column reading Yes for both the headphones and the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.exists)

## Related value sum [#textcolumnsum]

In the customers table, `TextColumn::sum` adds `Order::total` under `orders_sum_total`. The cell formats the result as dollars and shows zero without contributing values. A sum can't supply a sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/5]{meta='preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## Related value average [#textcolumnavg]

Use `TextColumn::avg` on the same relation for `orders_avg_total`. This column shows the average order amount in dollars. With no contributing values the cell stays empty. An average has no sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/6]{meta='preview="An Average order column with $164.14 for the first customer and $129.00 for the second."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.avg)

## Computed values [#textcolumncomputed]

Give `TextColumn::computed` a name distinct from other columns and model attributes. Its closure runs once per returned record. The **Contact** cell displays a phone number when present and falls back to email.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/7]

`sortable_by` orders by email even when the cell shows a phone number. Both fields participate in search. Separate `searchable_by` calls accommodate the optional phone and required email types. You can also repeat `sortable_by` for different types. [Browser tables](client-side.md) reject mapped sorts at boot.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

### Values loaded after the rows [#lazy]

Use `lazy()` when the list can display orders before a calculation finishes. The following orders table passes the synchronous `fraud_risk` function to `computed`. US and Canadian orders return **Low**. Elsewhere, gift wrapping gives **Review** and other orders return **Medium**.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/8]{meta='title="src/admin/resources/orders.rs"'}

The initial rows omit the result. A placeholder announces **Loading Fraud risk…**. When the table enters view, the browser requests `lazyStates` for the waiting route keys, such as `lazy[]=10263&lazy[]=10264`. It batches a page at a time and keeps the list URL intact. Markdown and HTML still go through sanitization.

Each incoming row gets its own calculation. That includes rows added by scrolling or replaced by a page change, search, poll, live update or cell write. [Relation managers](../resources/relation-managers.md) and table widgets compute the value with their rows.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.lazy)

### Values from another service [#textcolumnloaded]

A computed column runs once for each record, so a value that a service holds would cost a request a row. `TextColumn::loaded` takes a name, a closure that gives each record's key, and an async function that receives the keys of the page's records and returns a `HashMap` of their values. These orders show where the carrier has each:

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/10]{meta='title="src/admin/resources/orders.rs"'}

The column is lazy. The rows show first, and one request to the carrier fills the cells. An order that the carrier doesn't know shows the placeholder. An error from the function fails the request, as any of a page's does, so return an empty map when the list should show without the carrier's answers. The list can't sort or search the column, and it stays empty in relation managers and table widgets.

The View page shows the same value with [`TextEntry::loaded`](../infolists/text-entry.md#textentryloaded), which takes the same function.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.loaded)

## Testing

The test creates an order without items and requests `OrderResource` as a signed-in user. It checks `records.data.0.items_count` for zero. With several orders, put the fixture first or narrow the list to its number.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/relationship_columns.rs#tables/relationship-columns/9]{meta='title="tests/tables.rs"'}

Check computed declarations with `assert_computed_column_exists`. Use `sort_relationship` or `sort_computed` for sorting. For a lazy value, call `reload_only(&["lazyStates"])` and compare `lazyStates.<route key>.<column>` with `equals`.

[Test tables](../testing/tables.md) covers these helpers. To check which columns the query reads, record the SQL with `laravel::db::listen`.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- Reference: [Column basics](column-basics.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
