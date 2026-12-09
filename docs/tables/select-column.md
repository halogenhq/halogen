---
title: SelectColumn
description: An editable table column that shows a value as a select of options, which writes the record when the user picks another.
type: reference
related:
  - tables/editable-cells
  - forms/select
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectColumn
roadmap: [P26]
preview: A list of orders with a status select in each row, on Shipped, Processing and Pending.
---

`SelectColumn` is an editable table column: it shows a value of a few options, such as an enum's, as a select in each row, and picking another option writes the record.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput, ToggleButtons};
use halogen::table::{SelectColumn, Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            ToggleButtons::new(Order::status).options(OrderStatus::options()),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            SelectColumn::new(Order::status)
                .enum_options()
                .width("10rem"),
        ))
    }
}
# fn main() {}
```

A member of the staff moves an order from pending to processing in its row, while packing it. The select writes through the form's field of the same column, here its `ToggleButtons`, as the edit page's save of that one field: the policy's `update`, the field's rules and `editable_by`, the save's hooks and events, and the row's version all apply. The chosen value shows at once, the toast "Order saved" confirms the write, and a write that fails puts the old value back. The server takes only one of the column's options, and refuses any other value with the error "The selected status is invalid."

[Edit records in the table](editable-cells.md) explains the write, its errors and its conflicts for every editable column.

**Binds to:** a column that a form's `Select` writes: text, a number, an enum, or an `Option` of one. A nullable column lets the user clear the choice.

**Compiles only on those columns,** and `enum_options` only on a column whose type implements `HasOptions`:

<details>
<summary><code>enum_options()</code> on a text column</summary>

```text
error[E0277]: `std::string::String` isn't a column of a type with options
  --> src/admin/resources/products.rs:16:57
   |
16 |         table.columns((SelectColumn::new(Product::name).enum_options(),))
   |                                                         ^^^^^^^^^^^^ `enum_options()` needs a column of a type that implements `halogen::HasOptions`
   |
   = help: the trait `HasOptions` is not implemented for `std::string::String`
   = note: derive `HasLabel` and `HasOptions` on a unit-only enum, as `#[derive(halogen::HasLabel, halogen::HasOptions)]`
```

</details>

**Fails at boot without its field.** The form must have a field of the column's name that its edit page writes, or the panel refuses to boot with:

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Sets an enum's values as the options |
| [`SelectColumn::relationship`](#selectcolumnrelationship) | a foreign key and a title column | Offers the related model's records |
| [`disable_option_when`](#disable_option_when) | `Fn(&str) -> bool` | Shows some options but keeps them from being chosen |
| [`searchable_options`](#searchable_options) | | Lets the user filter the options by typing |
| [`placeholder`](#placeholder) | `impl Into<String>` | The text while nothing is chosen |
| [`without_selectable_placeholder`](#without_selectable_placeholder) | | Keeps a choice from being cleared |
| [`without_optimistic`](#without_optimistic) | | Shows the value only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`searchable`](#searchable) | | Adds the column to the table's search |

`SelectColumn` also takes every [column option](column-basics.md). Screen readers name each select by the column's header.

## The options

### `options`

Sets the options as `(value, label)` pairs, in the order the select shows them. A value is one the column holds: an enum's variant, a number or text, as `[(1, "Low"), (2, "High")]` on an integer column. A value that the column can't hold, or one that two pairs share, panics as the panel builds the table, so the panel doesn't boot.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::SelectColumn;
# fn main() {
SelectColumn::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Packing"),
    (OrderStatus::Shipped, "On its way"),
]);
# }
```

The server refuses a value that isn't one of the options. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### `enum_options`

Sets the options to every value of the column's enum, in the order of its variants, each labelled by its `HasLabel`. `OrderStatus` derives `HasLabel` and `HasOptions`, so its select reads Pending, Processing, Shipped, Delivered and Cancelled. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### `disable_option_when`

Shows the options whose value the closure holds for, but keeps them from being chosen. The closure receives each option's value as text, the enum's serde name for a variant. The server refuses a disabled option too, with the same message as any other value that isn't an option.

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::SelectColumn;
# fn main() {
// An order ships through Mark as shipped, which also records when it left.
SelectColumn::new(Order::status)
    .enum_options()
    .disable_option_when(|value: &str| value == "shipped");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disable_option_when)

## SelectColumn::relationship

Offers the records of a related model, by a title column, and writes the chosen record's key into the foreign key column. A category's products move to another shelf from the list:

```rust,ignore {title="src/admin/resources/products.rs"}
SelectColumn::relationship(Product::category_id, Category::name)
    .label("Category")
    .searchable_options()
```

The first argument is the model's foreign key column and the second a text column of the related model, as in [`Select::relationship`](../forms/relationship-select.md). The options are the records that the related model's resource lets the user see, from its query scope, ordered by their title. The server accepts only one of them, or the key the record holds.

## Choosing

### `searchable_options`

Adds a search field to the select's list, which narrows the options as the user types. It suits a column of many options, such as a country. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### `placeholder`

The text that the select shows while nothing is chosen, which on a nullable column is also the choice that clears the value. Without it, the select shows a dash. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### `without_selectable_placeholder`

Keeps the user from going back to no choice once one is made, even on a nullable column. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### `without_optimistic`

Shows the chosen value only once the server has saved the record, rather than at once. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

## Sorting and search

### `sortable`

Lets users sort the list by the column's stored value. [Sort a table](sort.md) covers the sort levels. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### `searchable`

Adds the column's stored text to the table's search. Only on a `String` or `Option<String>` column. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

`update_column` sends the write that picking an option sends. A value that isn't an option is a validation error on the column:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_staff_move_an_order_to_processing(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .update_column::<OrderResource, _>(
            &order.number,
            Order::status,
            OrderStatus::Processing,
        )
        .acting_as(&staff)
        .from("/admin/orders")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Order saved");
    assert_eq!(
        Order::find_or_fail(order.id).await?.status,
        OrderStatus::Processing
    );

    app.halogen()
        .update_column::<OrderResource, _>(&order.number, Order::status, "lost")
        .acting_as(&staff)
        .from("/admin/orders")
        .await
        .assert_invalid(&["status"]);
    Ok(())
}
```

[Test tables](../testing/tables.md) covers the versions a write sends.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`Select`](../forms/select.md), whose options work the same way
- Reference: [Relationship selects](../forms/relationship-select.md)
- Testing: [Test tables](../testing/tables.md)
- [`SelectColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html)
