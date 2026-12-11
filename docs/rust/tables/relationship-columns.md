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

Relationship and aggregate columns present related data alongside a record without a query per row.

## Usage

Declare the relation and related column as typed paths inside the resource’s `table` method.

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

**Binds to:** A model relation and a column of its related model, or a typed closure over the table model.

**Compiles only on:** relations of the table model and columns of the related model. Numeric aggregates require numeric related values; computed results must serialize.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `TextColumn::relationship` | Relation and related column | Shows the related value; supports text search and belongs-to sorting. |
| [Related record count](#textcolumncount) | `TextColumn::count` | Relation | Shows a sortable count. |
| [Related record presence](#textcolumnexists) | `TextColumn::exists` | Relation | Shows Yes or No. |
| [Related value sum](#textcolumnsum) | `TextColumn::sum` | Relation and numeric column | Shows a total, zero without contributions. |
| [Related value average](#textcolumnavg) | `TextColumn::avg` | Relation and numeric column | Shows a mean, empty without contributions. |
| [Computed values](#textcolumncomputed) | `TextColumn::computed` | Name and `Fn(&M) -> V` | Computes each row’s value. |

Also use the shared [column options](column-basics.md).

## Relationship values [#textcolumnrelationship]

Pass a relation and its related model’s column as paths. The macro names the value `customer__name`, for example. Sorting requires `#[belongs_to]`; search can inspect text through other relation kinds. `url_to_related()` links an authorized related page. Each relation is loaded for the page in a batched query.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.relationship)

## Related record count [#textcolumncount]

Use `TextColumn::count` to expose the number of related records as `{relation}_count`. It supports sorting, except with cursor pagination, whose boot check rejects a count sort.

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

Use `TextColumn::exists` to expose `{relation}_exists` as localized **Yes** or **No**. It does not offer sorting. Use `IconColumn::exists` for the equivalent check or cross.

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

Use `TextColumn::sum` over a numeric column of related records. The value is zero when no related record contributes. Its name follows `{relation}_sum_{column}`. This aggregate does not offer sorting.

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

Use `TextColumn::avg` over a related numeric column. With no contributing value, the result is empty. Its name follows `{relation}_avg_{column}`. This aggregate does not offer sorting.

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

Give `TextColumn::computed` a distinct name and a closure over the record. It runs once per returned row. `sortable_by` supplies underlying stored columns in sequence; `searchable_by` supplies columns for search. Repeat those calls for columns of different types. Browser tables reject mapped sort columns because they sort displayed values.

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

## Testing

Compare generated record keys such as `items_count`. Use `assert_computed_column_exists` for a named computed column, and `sort_relationship` or `sort_computed` for its query behavior. [Test tables](../testing/tables.md) covers each helper.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
