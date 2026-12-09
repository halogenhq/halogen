---
title: Relationship and aggregate columns
description: Columns that show a related record's value, count or sum up related records, or compute a value from the record, with how each sorts and searches.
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
preview: "A list of orders: each number beside its customer's name, its count of lines and its sum of units."
---

`TextColumn` has six constructors beyond `new`: one follows a relation to a related record's column, four sum up the records a relation leads to, and one computes a value from the record in Rust.

## Usage

The orders list names each order's customer, counts its lines and adds up its units:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderItem, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            TextColumn::relationship(Order::customer, Customer::name)
                .label("Customer")
                .sortable()
                .searchable(),
            TextColumn::count(Order::items).label("Lines").sortable(),
            TextColumn::sum(Order::items, OrderItem::quantity).label("Units"),
        ))
    }
}
# fn main() {}
```

A relation is a relation method of the model, written as a path, as `Order::customer`, and the column takes its type from it: `Customer::name` must be a column of the related model, or the code doesn't compile. In a `#[halogen::resource]` table, the macro names each column after its relation: `customer__name`, `items_count`, `items_exists`, `items_sum_quantity` and `items_avg_quantity`. Those names are what the URL's `sort` and the records' JSON carry.

Whatever the number of rows, a page reads its related records, or each aggregate, in one more query, never one per row.

## Options

| Constructor | Shows | Sorts | Searches |
|---|---|---|---|
| [`TextColumn::relationship`](#textcolumnrelationship) | A column of the related record | Through a `#[belongs_to]` relation | Yes, on text |
| [`TextColumn::count`](#textcolumncount) | How many related records there are | Yes | No |
| [`TextColumn::exists`](#textcolumnexists) | Whether there is one, as Yes or No | No | No |
| [`TextColumn::sum`](#textcolumnsum) | The sum of a column of the related records | No | No |
| [`TextColumn::avg`](#textcolumnavg) | Their average | No | No |
| [`TextColumn::computed`](#textcolumncomputed) | What a closure computes from the record | With `sortable_by` | With `searchable_by` |

Each takes the formatting options of [`TextColumn`](text-column.md) that suit its value, such as `money` on a sum, and every [column option](column-basics.md).

## TextColumn::relationship

Follows a relation and shows a column of the related record, or a blank cell when there is none:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::relationship(Order::customer, Customer::name).label("Customer")
# ,)) }
# fn main() {}
```

`sortable()` sorts through a `#[belongs_to]` relation alone, whose foreign key the record holds, by joining the related table. A sortable relationship column through any other kind of relation stops the panel's boot. `sort_collation` sets how its text sorts, as on any text column.

`searchable()` searches through any kind of relation. The list reads the keys of up to 1,000 related records that contain the word (`MAX_RELATED_MATCHES`) and keeps the records whose foreign key is one of them, through the foreign key's index. Past that many, or through a relation whose key isn't on the record, it uses a subquery. `searchable_individually()`, `without_global_search()` and `without_search_folding()` work as on a plain column (see [Search a table](search.md)).

`url_to_related()` links the cell to the related record's page, as [Column basics](column-basics.md#url_to_related) shows:

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## TextColumn::count

Counts the related records, the one aggregate a user can sort by:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders").sortable()
# ,)) }
# fn main() {}
```

A cursor-paginated table can't sort by a count, which the panel checks at boot. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## TextColumn::exists

Tells whether there is at least one related record, as **Yes** or **No** in the viewer's language. [`IconColumn::exists`](icon-column.md) tells it with a check or a cross.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::exists(Product::order_items).label("Ever sold")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.exists)

## TextColumn::sum

Adds up a number column of the related records, and shows 0 for a record without any:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::sum(Customer::orders, Order::total).label("Spent").money("USD")
# ,)) }
# fn main() {}
```

The summed column must be a number, an integer, a float or a `Decimal`. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## TextColumn::avg

Averages a number column of the related records, and stays blank when none of them has a value:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::avg(Customer::orders, Order::total).label("Average order").money("USD")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.avg)

## TextColumn::computed

Shows what a closure computes from the whole record, under a name of its own, which also gives its default label. Name it apart from the table's other columns and the model's attributes. The closure runs on the server for each row of the page:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::computed("contact", |customer: &Customer| {
    customer.phone.clone().unwrap_or_else(|| customer.email.clone())
})
.sortable_by([Customer::email])
.searchable_by([Customer::phone])
.searchable_by([Customer::email])
# ,)) }
# fn main() {}
```

A computed value has no database column, so its sort and search name the model columns it comes from:

- `sortable_by([..])` sorts by those columns in turn. Call it again to add columns of another type.
- `searchable_by([..])` searches in those columns, as here the phone, an `Option<String>`, and the email, a `String`, in two calls.
- `searchable_individually()` and `without_global_search()` give it a search box of its own.

A [client-side table](client-side.md#sort-and-search-in-the-browser) sorts only by a column's own value, so a computed column's `sortable_by` stops its boot. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

## Testing

`assert_computed_column_exists("contact")` asserts that a list has a computed column, which no model column names, and `assert_table_column_exists` the others. A test sorts by a relationship or computed column with `sort_relationship` and `sort_computed` on `app.halogen()`. [Test tables](../testing/tables.md) has the samples.

## See also

- Reference: [`TextColumn`](text-column.md)
- Reference: [`IconColumn`](icon-column.md)
- Guide: [Sort a table](sort.md)
- Guide: [Keep large tables fast](large-tables.md)
