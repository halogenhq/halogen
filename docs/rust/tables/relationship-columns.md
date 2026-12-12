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

Relationship and aggregate columns show related data beside each record, read through the model's relations for the whole page at once, and a computed column shows what a closure computes from the record.

## Usage

Declare the relation and the related column as typed paths inside the resource's `table` method.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its customer's name, its count of lines and its sum of units."}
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

**Binds to:** a relation of the model and a column of its related model, or a typed closure over the table's model.

**Compiles only on:** relations of the table's model and columns of the related model. Numeric aggregates require numeric related values, and a computed value must serialize.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `TextColumn::relationship` | Relation and related column | Shows the related value; supports text search and belongs-to sorting. |
| [Related record count](#textcolumncount) | `TextColumn::count` | Relation | Shows a sortable count. |
| [Related record presence](#textcolumnexists) | `TextColumn::exists` | Relation | Shows Yes or No. |
| [Related value sum](#textcolumnsum) | `TextColumn::sum` | Relation and numeric column | Shows a total, zero without contributions. |
| [Related value average](#textcolumnavg) | `TextColumn::avg` | Relation and numeric column | Shows a mean, empty without contributions. |
| [Computed values](#textcolumncomputed) | `TextColumn::computed` | Name and `Fn(&M) -> V` | Computes each row's value. |
| [Values loaded after the rows](#lazy) | `lazy` | Nothing | Computes a computed column's values as the rows show. |

Also use the shared [column options](column-basics.md).

## Relationship values [#textcolumnrelationship]

Pass a relation and its related model's column as paths. The macro names the value after both, `customer__name` here.

Through a `#[belongs_to]` relation, whose foreign key the record holds, the list reads that column alone, through the relation as you declared it: its owner key and its `filter` hold. The column comes as an aggregate of the one related record, `with_max` in Laravel for Rust's terms, which the database computes as a subquery of the list's own query, or as one query for the page's foreign keys when the list's query joins another table, as a sort by a relationship does. A customer's password, token or long notes never leave the database for a list that shows their name. A column whose type doesn't order, such as a `bool`, and any other relation, such as a many-to-many, load the related records whole, one batched query for the page, and the cell holds the column of each.

When the panel's resource of the related model [soft-deletes](../resources/soft-deletes.md) its records, a relation to many records loads them without those in the trash, as a [count](#textcolumncount) leaves them out: a product's Tags cell lists the tags that the store still shows. A related model with no resource in the panel, or whose resource keeps no trash, lists every related record.

Sorting requires `#[belongs_to]`, and joins the related table under the column's name. Search looks through the text of other relation kinds too. A CSV export of the column reads its values the same way, one page of the file at a time.

```rust,standalone_crate {preview="A Customer column with each order's customer: Ethan Carter, Poppy Turner and Hugo Fontaine."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::relationship(Order::customer, Customer::name).label("Customer")
# ,)) }
# fn main() {}
```

A record without a related record, its foreign key `NULL` or naming no record that the relation's filter keeps, shows an empty cell. [`url_with`](text-column.md) links a cell to a URL that a closure gives each record, such as the related record's page.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## Related record count [#textcolumncount]

`TextColumn::count` shows the number of related records under `{relation}_count`. It sorts, except under cursor pagination, whose boot check refuses a count sort.

When the panel's resource of the related model [soft-deletes](../resources/soft-deletes.md) its records, the count leaves those in the trash out, and so does its sort: a customer whose cancelled order sits in the trash counts the orders the store still shows. The same holds for [presence](#textcolumnexists), [sums](#textcolumnsum) and [averages](#textcolumnavg). A related model with no resource in the panel, or whose resource keeps no trash, counts every related record.

```rust,standalone_crate {preview="A sortable Orders column with the two customers' order counts, 7 and 1."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders").sortable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## Related record presence [#textcolumnexists]

`TextColumn::exists` shows `{relation}_exists` as **Yes** or **No** in the user's language. It doesn't sort. `IconColumn::exists` shows the same check as a check mark or a cross.

```rust,standalone_crate {preview="An Ever sold column reading Yes for both the headphones and the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::exists(Product::order_items).label("Ever sold")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.exists)

## Related value sum [#textcolumnsum]

`TextColumn::sum` adds a numeric column of the related records under `{relation}_sum_{column}`. The value is zero when no related record contributes. It doesn't sort.

```rust,standalone_crate {preview="A Spent column with the two customers' order totals in dollars, $1,149.00 and $129.00."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::sum(Customer::orders, Order::total).label("Spent").money("USD")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## Related value average [#textcolumnavg]

`TextColumn::avg` averages a numeric column of the related records under `{relation}_avg_{column}`. With no contributing value, the cell is empty. It doesn't sort.

```rust,standalone_crate {preview="An Average order column with $164.14 for the first customer and $129.00 for the second."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::avg(Customer::orders, Order::total).label("Average order").money("USD")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.avg)

## Computed values [#textcolumncomputed]

Give `TextColumn::computed` a name of its own, apart from the table's other columns and the model's attributes, and a closure over the record. The closure runs once for each row of the page. `sortable_by` names the stored columns that the column sorts by, in turn, and `searchable_by` the columns that the search looks in. Call them again for columns of another type. A [client-side table](client-side.md) refuses `sortable_by` at boot, since the browser sorts the values it shows.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

### Values loaded after the rows [#lazy]

`lazy()` keeps a computed column's values out of the list's rows, so that the rows don't wait for a closure that takes long to run. The cell shows a pulsing placeholder, which a screen reader reads as **Loading Fraud risk…**. Once any part of the table is in view, the page asks for the `lazyStates` prop with the route keys of the rows that wait, as `lazy[]=10263&lazy[]=10264`, and the server runs the closure for those records alone, a page's worth at a time, while the page's URL stays as it is. The values render as the rows' own would, Markdown and HTML sanitized.

A row waits again whenever it arrives anew: the next rows of a list that scrolls infinitely, another page or search, and a refresh, a poll, a live update or a cell's write that brings the row back. Each asks for its own rows' values, so a value never outlives the row it was computed for.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::{Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((
        TextColumn::new(Order::number),
        TextColumn::computed("fraud_risk", fraud_risk)
            .label("Fraud risk")
            .lazy(),
    ))
}

// The store's fraud rules, which take a while to run over an order.
fn fraud_risk(order: &Order) -> &'static str {
    match order.shipping_country.as_str() {
        "US" | "CA" => "Low",
        _ if order.gift_wrap => "Review",
        _ => "Medium",
    }
}
# fn main() {}
```

The closure is synchronous, as every computed column's is. A [relation manager](../resources/relation-managers.md) and a table widget compute the value with their rows.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.lazy)

## Testing

Compare the keys that the list gives each row, such as `items_count`. `assert_computed_column_exists` checks a computed column by name, and `sort_relationship` and `sort_computed` sort by one. A lazy column is absent from `records.data`: reload its values with `reload_only(&["lazyStates"])`, and compare `lazyStates.<route key>.<column>` with `equals`. [Test tables](../testing/tables.md) covers each helper, and `laravel::db::listen` records the SQL of a visit when a test holds the list to the related columns it reads.

```rust,no_run,test_harness {title="tests/tables.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_exposes_its_declared_values(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _record = Order::factory().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("records.data.0.items_count", 0);
    Ok(())
}
```

## See also

- How-to: [Keep large tables fast](large-tables.md)
- Reference: [Column basics](column-basics.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Testing: [Test tables](../testing/tables.md)
