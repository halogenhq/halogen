---
title: SelectColumn
description: Edit an option-valued or related-record column with a select in each table row.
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

`SelectColumn` saves the option chosen in a table cell through the resource's form: one of a fixed set of options, or one of a related model's records.

## Usage

Offer the order status choices on each row. The server rejects invalid and disabled choices.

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

**Binds to:** selectable text, numbers, enums and their nullable forms. `enum_options` requires `HasOptions`, and `SelectColumn::relationship` a foreign key of the related model's key type. The form's field of the same name must write on the edit page.

**Compiles only on:** the form's `FormValue` types; `enum_options` also requires an enum with `HasOptions`, and `SelectColumn::relationship` a key column whose type holds the related model's key.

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

The panel refuses to boot when the form has no field of the column's name that its edit page writes:

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `options` | `(value, label)` pairs | Sets the options, in order. |
| [Enum choices](#enum_options) | `enum_options` | — | Sets an enum's values as the options. |
| [Related records](#selectcolumnrelationship) | `SelectColumn::relationship` | a foreign key and a title column | Offers the related model's records, a page at a time. |
| [Disabled choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows some options but keeps them from being chosen. |
| [Choice search](#searchable_options) | `searchable_options` | — | Lets the user filter the options by typing. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | The text while nothing is chosen. |
| [Clearing opt-out](#without_selectable_placeholder) | `without_selectable_placeholder` | — | Keeps a choice from being cleared. |
| [Save before display](#without_optimistic) | `without_optimistic` | — | Shows the value only once the server saved. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Order) -> bool` | Disables the select of the records it holds for, and refuses their writes. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [Search](#searchable) | `searchable` | — | Adds the column to the table's search. |

Also use the shared [column options](column-basics.md).

## The options

### Choices [#options-1]

Set `(value, label)` choices in display order. Each value must serialize to a string or number and decode as the column's type. A duplicate value panics while the table is built. Writes accept only enabled options.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### Enum choices [#enum_options]

Call `enum_options()` when the column's enum implements `HasOptions`. Its variants and labels supply the choices in declaration order.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### Disabled choices [#disabled_options_with]

Use `disabled_options_with(|value: &str| ..)` to keep options visible while denying their selection. The closure receives the option's value as text. The server rejects disabled choices too.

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

A column of [related records](#selectcolumnrelationship) loads its options as the user searches, so it disables none of them, and `disabled_options_with` on it panics while the table is built:

```text
the `category_id` select column chooses related records, so it can't disable some
```

Narrow the records that its write may choose with the form's [`query_with`](../forms/relationship-select.md#query_with) instead.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_options_with)

## Related records [#selectcolumnrelationship]

`SelectColumn::relationship` takes the model's foreign key and the related model's title column, and offers the related model's records in each row's select:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::models::{Category, Product};
# use halogen::table::SelectColumn;
# fn main() {
SelectColumn::relationship(Product::category_id, Category::name)
    .label("Category")
    .searchable_options();
# }
```

The options are the records of the related model's resource in the panel, in its query scope, ordered by title and then by key. The cell loads the first 50 from `GET {panel}/{resource}/columns/{column}/options` as it opens and the next 50 as the list reaches its end, and with `searchable_options()` the server searches the title column as the user types. The user must be allowed to `view_any` the related resource, or the endpoint answers `403`.

Each row carries the title of the record its key names, so the cell shows the category's name rather than its key before it opens. One `in (..)` query reads the titles of the whole page. A row whose key is `null` shows the [placeholder](#placeholder). The cell keeps the title of each record it has shown, so a write that fails puts the earlier record back under its own name, and a reload's titles replace the ones it knew.

The write goes through the form's `Select::relationship` over the same column, which checks the chosen key as an edit does. The cell clears its choice only where a column of fixed options would: the column must be nullable and allow [clearing](#without_selectable_placeholder), or the server rejects the `null`. The panel refuses to boot when the form's field of the column's name chooses no related record:

```text
ProductResource's SelectColumn `category_id` chooses a related record, so the form's field of its name must be a `Select::relationship` over the same column
```

A CSV export writes the column's stored key.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.relationship)

## Choosing

### Choice search [#searchable_options]

Call `searchable_options()` to let users narrow a long set of cell choices by typing: in the column's options, or on the server for [related records](#selectcolumnrelationship). It doesn't add the column to the table's search.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### Empty value text [#placeholder]

Name the empty choice with `placeholder`. Choosing it clears a nullable value unless `without_selectable_placeholder()` forbids clearing.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### Clearing opt-out [#without_selectable_placeholder]

Call `without_selectable_placeholder()` to prevent clearing a choice once one is made, even when the stored column is nullable. The cell offers no empty choice, and the server rejects a `null` write, for fixed options and related records alike.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### Save before display [#without_optimistic]

Call `without_optimistic()` to keep the saved value visible until the server accepts the write. By default the cell shows the pending choice and restores the saved value after a failure. Both paths use the form field's validation and the record's update policy.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Call `disabled_with` to disable the select of each record that the closure holds for, where [disabled choices](#disabled_options_with) disable some options in every row. The cell shows the record's choice in a disabled select, and the server refuses a write of that cell with `403`, as it checks the closure again on the record the write reaches. Here a shipped order's status stays as it is:

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::SelectColumn;
# fn main() {
SelectColumn::new(Order::status)
    .enum_options()
    .disabled_with(|order: &Order| order.shipped_at.is_some());
# }
```

[Edit records in the table](editable-cells.md#where-cells-stay-read-only) lists the other places where a cell stays read-only.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and the **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### Search [#searchable]

Calling `searchable()` includes a text value in the table's search. Column-level text search requires `String` or `Option<String>`. [Search a table](search.md) covers matching and indexed modes.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

Send `update_column` through the matching form field and check its saved value. Include denied, invalid and stale requests to verify that failures write nothing. For a related-record column, `column_options` requests the options that the cell loads, with `search` for a typed search. [Test tables](../testing/tables.md) covers row versions and cell requests.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Relationship selects](../forms/relationship-select.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
