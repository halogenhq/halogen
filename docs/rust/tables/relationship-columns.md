---
title: Relationship and aggregate columns
description: Show related records, counts, totals and averages in a table, or compute values per row and load them in batches.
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

Use `TextColumn` to read a related value, summarize related records, compute a value from each row or fetch values for a whole page.

## Usage

In `OrderResource::table`, pass the relation and any column you need as typed paths. **Customer** shows the buyer's name. **Lines** counts the order items and **Units** adds up their quantities. Order 10265 has one line for three units.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."'}

**Binds to** a relation on the table's model. For a related value, sum or average, also pass a column on the related model. A computed column takes a closure over the row's model. A loaded column takes a key from each row and passes the keys to one function.

**Compiles only on** matching models. For example, pair `Order::items` with `OrderItem::quantity` to sum the units. Sums and averages require a numeric column. Computed and loaded values must implement `Serialize`.

Of these constructors, only `relationship` and `count` offer `sortable()`. Only `relationship` offers `searchable()` for related text. To sort or search a computed column, [name the underlying columns](#textcolumncomputed).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `TextColumn::relationship` | A relation and a related column | Shows one value or a list. |
| [Related record count](#textcolumncount) | `TextColumn::count` | A relation | Counts matching records. |
| [Related record presence](#textcolumnexists) | `TextColumn::exists` | A relation | Shows **Yes** or **No**. |
| [Related value sum](#textcolumnsum) | `TextColumn::sum` | A relation and a numeric column | Totals the values, starting at zero. |
| [Related value average](#textcolumnavg) | `TextColumn::avg` | A relation and a numeric column | Shows the mean, or an empty cell without values. |
| [Computed values](#textcolumncomputed) | `TextColumn::computed` | A name and `Fn(&M) -> V` | Runs a closure for each row. |
| [Values loaded after the rows](#lazy) | `lazy` | None | Defers the calculation until the table comes into view. |
| [Values from another service](#textcolumnloaded) | `TextColumn::loaded` | A name, `Fn(&M) -> K` and an async `Fn(Vec<K>)` | Fetches a page of values in one call. |

`M` is the table's model, `K` the key you choose and `V` the value to display. See [TextColumn](text-column.md) for formatting and [Column basics](column-basics.md) for labels, visibility and links.

## Relationship values [#textcolumnrelationship]

`TextColumn::relationship(Order::customer, Customer::name)` reads the customer's name for each order. The column name combines the relation and attribute with two underscores, `customer__name`.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/2]{meta='preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."'}

A missing related record or one excluded by the relation's filter leaves the cell empty. A relation to several records, such as a product's tags, gives a list of values. When the related resource [soft-deletes](../../resources/soft-deletes.md) its records, both that list and its [export](../../resources/exports.md#exports) omit records in the trash.

For a `#[belongs_to]` relation and an ordered type such as text or a number, Halogen reads the column with the rows using Laravel Rust's `with_max`. For other types and relations, Halogen loads the page's related records together.

Use [`url_to_related()`](column-basics.md#url_to_related) to link the name to the customer's page. The relation must point to one record with a resource in the panel. Halogen links to the View page when available and allowed. Otherwise it links to Edit if the user can update the record. If neither page is available, the name stays plain text. Use [`url_with`](column-basics.md#url_with) for your own URL.

`sortable()` joins the related table through the foreign key on the row. The panel rejects a sort through any relation other than `#[belongs_to]` at boot. With cursor pagination, the foreign key and the related sort column must both be non-nullable.

`searchable()` matches a related `String` or `Option<String>` through any relation, in the records that the cell shows, so one in the trash that the list leaves out matches nothing. The search ignores case and accents by default. Use `without_search_folding()` to distinguish them.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## Related record count [#textcolumncount]

`TextColumn::count(Customer::orders)` gives each customer an `orders_count`, including zero for a customer without orders. Add `sortable()` to let staff order the list by that count.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/3]{meta='preview="A sortable Orders column with the two customers’ order counts, 7 and 1."'}

A table that [pages by cursor](pagination.md#page-by-cursor), including one with infinite scrolling, fails to boot with a sortable count. Remove `sortable()` or use numbered pages.

If the related resource uses soft deletes, the count and its sort exclude records in the trash. The same rule applies to presence, sums and averages. With no related resource in the panel or no soft deletes on that resource, every record matching the relation counts.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## Related record presence [#textcolumnexists]

`TextColumn::exists(Product::order_items)` checks whether a product appears on any order line. The column name is `order_items_exists`. Under **Ever sold**, the user sees **Yes** or **No** in their own language.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/4]{meta='preview="An Ever sold column reading Yes for both the headphones and the earbuds."'}

You can't sort by this column. To show a check mark or a cross, use [`IconColumn::exists`](icon-column.md#iconcolumnexists).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.exists)

## Related value sum [#textcolumnsum]

`TextColumn::sum(Customer::orders, Order::total)` adds each customer's order totals and puts the result in `orders_sum_total`. Here `money("USD")` displays the sum in dollars under **Spent**. A customer without orders has a total of zero. You can't sort by the sum.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/5]{meta='preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## Related value average [#textcolumnavg]

`TextColumn::avg(Customer::orders, Order::total)` gives the mean order total for each customer in `orders_avg_total`. The **Average order** column shows the amount in dollars. With no values to average, the cell stays empty. You can't sort by the average.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/6]{meta='preview="An Average order column with $164.14 for the first customer and $129.00 for the second."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.avg)

## Computed values [#textcolumncomputed]

Use `TextColumn::computed` when the row already holds the data you need. Give the column a name distinct from the other columns and the model's attributes. Halogen calls your closure once per row on the page. If the result fails to serialize, the cell is empty.

Here **Contact** shows the customer's phone number when available and their email address otherwise.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/7]

`sortable_by` orders rows by the model columns you supply, in sequence. Here staff sort by email even when the cell shows a phone number. `searchable_by` searches both fields. Each call takes columns of one type and adds to the earlier calls, so `Option<String>` for phone and `String` for email need separate calls.

A [browser table](client-side.md) sorts the values it displays. The panel rejects `sortable_by` on this computed column at boot. The browser also needs a column in the table for each field it searches.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

### Values loaded after the rows [#lazy]

Call `lazy()` on a computed column to show the rows before running a slow calculation. In this example `fraud_risk` returns **Low** for orders shipping to the US or Canada. For other destinations it returns **Review** for gift-wrapped orders and **Medium** for the rest.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/8]{meta='title="src/admin/resources/orders.rs"'}

While the cell waits, it shows a skeleton. A screen reader announces **Loading Fraud risk…**. When the table comes into view, it requests `lazyStates` for the waiting rows by route key, for example `lazy[]=10263&lazy[]=10264`. The browser asks for up to one page at a time and keeps the page URL intact.

The server computes values only for the requested records. It sanitizes Markdown and HTML as it does for values sent with the rows. Scrolling, paging and searching can bring in more rows. If a refresh, poll, live update or cell write replaces a row, the table requests that row's values again.

[Relation managers](../../resources/relation-managers.md) and table widgets send computed values with their rows even with `lazy()`. See [Keep large tables fast](large-tables.md#show-the-list-before-its-records) for ways to defer the list itself.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.lazy)

### Values from another service [#textcolumnloaded]

Calling a carrier from a computed column would send one request per order. Use `TextColumn::loaded` to send a page of order numbers in one request. Give it a name, a closure that extracts the key from each record and an async function that accepts `Vec<K>` and returns `laravel::Result<HashMap<K, V>>`.

::include[../../../rust/examples/shop/docs/tables-columns/src/relationship_columns.rs#tables/relationship-columns/10]{meta='title="src/admin/resources/orders.rs"'}

The column loads lazily. Staff see the rows first, then each order's tracking status. If the carrier omits an order number, that cell shows the configured placeholder, **Not with the carrier**.

An error from `deliveries` fails the request for values. To show placeholders when the carrier is unavailable, handle the error in `deliveries` and return an empty map.

Loaded columns offer neither sorting nor search. Relation managers and table widgets leave their values empty. On a View page, [`TextEntry::loaded`](../infolists/text-entry.md#textentryloaded) can reuse `deliveries`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.loaded)

## Testing

This test uses Shop's `OrderResource`. It creates an order without items and searches by order number to put that order first. The test checks that `records.data.0.items_count` equals zero.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/relationship_columns.rs#tables/relationship-columns/9]{meta='title="tests/tables.rs"'}

Use `assert_computed_column_exists` to check a computed column by name. `sort_relationship` and `sort_computed` request the same sorts as a click on the column header.

For a lazy column, check that the initial row in `records.data` omits the value. Open the list with `lazy[]=<route key>` in the query, call `reload_only(&["lazyStates"])` and use `equals` to check `lazyStates.<route key>.<column>`. See [Test tables](../testing/tables.md) for the helpers.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Sort a table](sort.md)
- How-to: [Delete, trash and restore records](../../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
