---
title: Relationship and aggregate columns
description: Display related values, relation aggregates and computed values with typed TextColumn constructors.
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

Relationship and aggregate constructors let `TextColumn` display related data or values computed from a record.

## Usage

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

The orders table displays customer names, item counts and quantities through typed relations. A title column must belong to the related model.

**Binds to:** a declared model relation, or the record passed to a computed closure. The resource names relation columns `customer__name`, `items_count`, `items_exists`, `items_sum_quantity` and `items_avg_quantity`; those names appear in record JSON and sort parameters.

A page batches each related-value or aggregate read into an additional query rather than querying per row.

## Options

| Constructor | Shows | Sorts | Searches |
|---|---|---|---|
| [`TextColumn::relationship`](#textcolumnrelationship) | A column of the related record | Through a `#[belongs_to]` relation | Yes, on text |
| [`TextColumn::count`](#textcolumncount) | How many related records there are | Yes | No |
| [`TextColumn::exists`](#textcolumnexists) | Whether there is one, as Yes or No | No | No |
| [`TextColumn::sum`](#textcolumnsum) | The sum of a column of the related records | No | No |
| [`TextColumn::avg`](#textcolumnavg) | Their average | No | No |
| [`TextColumn::computed`](#textcolumncomputed) | What a closure computes from the record | With `sortable_by` | With `searchable_by` |

These constructors accept the [`TextColumn`](text-column.md) formatting methods supported by their result type and the shared [column options](column-basics.md).

## TextColumn::relationship

Displays a related model column, with an empty cell when no record is related.

`sortable()` requires `#[belongs_to]` and joins the related table; other sortable relation types fail at boot. `sort_collation` controls text ordering.

Text search supports any relation. Foreign-key relations can use up to 1,000 matching related keys (`MAX_RELATED_MATCHES`); larger results and other relation types use a subquery. Individual search and folding options follow [Search a table](search.md).

`url_to_related()` uses the related record's authorized page URL, as described in [Column basics](column-basics.md#url_to_related).

```rust,standalone_crate {preview="A Customer column with each order's customer: Ethan Carter, Poppy Turner and Hugo Fontaine."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::relationship(Order::customer, Customer::name).label("Customer")
# ,)) }
# fn main() {}
```

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## TextColumn::count

Counts related records. This aggregate can be sortable, except in cursor-paginated tables, where the boot check rejects it.

```rust,standalone_crate {preview="A sortable Orders column with the two customers' order counts, 7 and 1."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders").sortable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.count)

## TextColumn::exists

Displays localized **Yes** or **No** for whether a relation contains any record. [`IconColumn::exists`](icon-column.md) represents the same result with an icon.

```rust,standalone_crate {preview="An Ever sold column reading Yes for both the headphones and the earbuds."}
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

Totals an integer, float or `Decimal` column across related records. Records without related values display zero.

```rust,standalone_crate {preview="A Spent column with the two customers' order totals in dollars, $1,149.00 and $129.00."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::sum(Customer::orders, Order::total).label("Spent").money("USD")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sum)

## TextColumn::avg

Averages a numeric column across related records. The result is empty when no related value contributes.

```rust,standalone_crate {preview="An Average order column with $164.14 for the first customer and $129.00 for the second."}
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

Runs a Rust closure for each returned record and displays its result under the supplied name. Keep that name distinct from model attributes and other table columns.

Use `sortable_by` to sort by underlying model columns in sequence and `searchable_by` to search underlying model columns. Repeated calls can add columns of different types. `searchable_individually` and `without_global_search` control the computed column's search input.

A [client-side table](custom-data.md#sort-and-search-in-the-browser) cannot use `sortable_by`, because its sorting operates on each displayed column's own value.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.computed)

## Testing

Use `assert_computed_column_exists("contact")` for named computed columns and `assert_table_column_exists` for model columns. `sort_relationship` and `sort_computed` request those sort kinds. [Test tables](../testing/tables.md) provides examples.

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

- Reference: [`TextColumn`](text-column.md)
- Reference: [`IconColumn`](icon-column.md)
- Guide: [Sort a table](sort.md)
- Guide: [Keep large tables fast](large-tables.md)
