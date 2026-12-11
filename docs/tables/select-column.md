---
title: SelectColumn
description: Edit an option-valued record column with a select in each table row.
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
---

`SelectColumn` edits a record by letting the user choose an option in its table cell.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A list of orders with a status select in each row, on Shipped, Processing and Pending."}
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

Staff can move an order to processing while reading the list. The select saves through the form field for the same column, displays the choice optimistically and restores it on failure. The server rejects unavailable or disabled choices with "The selected status is invalid."

[Edit records in the table](editable-cells.md) explains the shared write checks.

**Binds to:** text, numbers, enums and their nullable forms, as supported by a form `Select`. Nullable columns can clear their choice.

**Compiles only on:** selectable value types. `enum_options` additionally requires `HasOptions`.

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

A same-named form field must participate in edit writes, or boot fails:

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Sets an enum's values as the options |
| [`SelectColumn::relationship`](#selectcolumnrelationship) | a foreign key and a title column | Offers the related model's records |
| [`disabled_options_with`](#disabled_options_with) | `Fn(&str) -> bool` | Shows some options but keeps them from being chosen |
| [`searchable_options`](#searchable_options) | | Lets the user filter the options by typing |
| [`placeholder`](#placeholder) | `impl Into<String>` | The text while nothing is chosen |
| [`without_selectable_placeholder`](#without_selectable_placeholder) | | Keeps a choice from being cleared |
| [`without_optimistic`](#without_optimistic) | | Shows the value only once the server saved |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`searchable`](#searchable) | | Adds the column to the table's search |

`SelectColumn` also accepts the shared [column options](column-basics.md). The header names the control for screen readers.

## The options

### `options`

Sets `(value, label)` pairs in display order. Values must serialize as values the column accepts, and duplicates fail at boot. The server permits only enabled choices from this set.

```rust,standalone_crate {preview="A Status column of selects with the sample's own labels: On its way, Packing and Waiting for payment."}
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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### `enum_options`

Uses the column enum's `HasOptions` values in variant order, labelled through `HasLabel`. Shop's order status choices are Pending, Processing, Shipped, Delivered and Cancelled.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### `disabled_options_with`

Disables options for which the typed closure returns `true`. It receives each option as text, including an enum's serde value. Disabled options remain visible and are rejected by the server.

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::SelectColumn;
# fn main() {
// An order ships through Mark as shipped, which also records when it left.
SelectColumn::new(Order::status)
    .enum_options()
    .disabled_options_with(|value: &str| value == "shipped");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_options_with)

## SelectColumn::relationship

Offers related records by title and writes the selected key to the foreign key column. The arguments match [`Select::relationship`](../forms/relationship-select.md): a foreign key and the related title column. Choices follow the related resource's scope and title order. The current stored key remains acceptable alongside offered keys.

```rust,ignore {title="src/admin/resources/products.rs"}
SelectColumn::relationship(Product::category_id, Category::name)
    .label("Category")
    .searchable_options()
```

## Choosing

### `searchable_options`

Adds text search within the available choices.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### `placeholder`

Sets the text for an empty choice, which defaults to a dash. On nullable columns, selecting it clears the value.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### `without_selectable_placeholder`

Prevents clearing an existing choice, including on nullable columns.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### `without_optimistic`

Displays the selected value after the save succeeds.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

## Sorting and search

### `sortable`

Sorts by the stored value. [Sort a table](sort.md) covers levels and defaults.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### `searchable`

Includes stored text in global search. This requires `String` or `Option<String>`.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

Send a choice with `update_column`. Invalid choices produce a validation error on the column. [Test tables](../testing/tables.md) covers row versions.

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

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [`Select`](../forms/select.md), whose options work the same way
- Reference: [Relationship selects](../forms/relationship-select.md)
- Testing: [Test tables](../testing/tables.md)
- [`SelectColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html)
