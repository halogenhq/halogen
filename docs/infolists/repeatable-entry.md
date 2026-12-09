---
title: RepeatableEntry
description: An entry that repeats its entries for each record of a relation or each item of a JSON list, as cards, a grid or the rows of a table.
type: reference
related:
  - infolists/entry-basics
  - forms/repeater
  - resources/relation-managers
  - resources/scoping
  - testing/resources
prerequisites:
  - infolists
filament: RepeatableEntry
---

`RepeatableEntry` repeats a schema of entries once for each record that a relation relates, or for each item of a JSON list.

![A customer's View page: a table of their orders with the number, a status badge, the total aligned to the end and the placed date, under two address cards side by side](/previews/infolists/repeatable-entry.png)

## Usage

A customer's View page in Shop lists their orders as the rows of a table:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::entries::{Alignment, Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::{HasColor, HasOptions};

use crate::models::{Customer, Order, OrderStatus};

fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((
        TextEntry::new(Customer::name).column_span_full(),
        RepeatableEntry::relationship(Customer::orders)
            .label("Orders")
            .placeholder("No orders yet")
            .schema((
                TextEntry::new(Order::number).prefix("#"),
                TextEntry::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
                TextEntry::new(Order::total).money("USD"),
                TextEntry::new(Order::placed_at).date(),
            ))
            .table([
                TableColumn::new("Order"),
                TableColumn::new("Status"),
                TableColumn::new("Total").alignment(Alignment::End).width("8rem"),
                TableColumn::new("Placed"),
            ])
            .column_span_full(),
    ))
}
# fn main() {}
```

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)). The entries of the schema are typed by the item, `Order` here, so `TextEntry::new(Order::total)` takes every option of a [`TextEntry`](text-entry.md) on a `Decimal`.

**Binds to:** a relation to many of the model, through [`RepeatableEntry::relationship`](#repeatableentryrelationship), or a `Json<Vec<T>>` column, or an `Option` of one, through [`RepeatableEntry::new`](#repeatableentrynew).

**Shows on the View page alone.** The items load with the record, so only an infolist holds a repeatable entry, and a form that holds one doesn't compile: in a form, a [`Repeater`](../forms/repeater.md) edits the items.

## Options

| Method | Takes | Does |
|---|---|---|
| [`schema`](#schema) | entries and layouts of the item | What each item shows |
| [`columns`](#columns) | a number or `Responsive` | The columns inside each item |
| [`grid`](#grid) | a number or `Responsive` | Lays the items out side by side |
| [`table`](#table) | `TableColumn`s | Shows the items as a table's rows |
| [`without_container`](#without_container) | | Drops the card around each item |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Moves or lifts the 1,000-item cap |

`RepeatableEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder`, `column_span_full` and `visible_to`.

## RepeatableEntry::relationship

Repeats the schema for each record that a relation to many relates to the record, as a customer's orders. The relation is a relation method of the model, written as a path in the resource's `infolist()`, which names the entry after it, as `orders`.

The View page loads the relation with the record, in one query, through the related model's resource: only the records in that resource's [query scope](../resources/scoping.md) show, and none to a user whom its policy doesn't let `view_any`, who sees the placeholder instead. A related model without a resource in the panel shows all of its records. When the related resource soft-deletes its records, the ones in the trash stay out.

An infolist that isn't a resource's, as an action modal's `content`, can't name the relation, and the panel fails to boot with:

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

The item's own entries show the item's columns and what `TextEntry::state` computes from it. A relation of the item isn't loaded, so a relationship entry inside the schema fails the panel's boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## RepeatableEntry::new

Repeats the schema for each item of a JSON list column, such as the addresses a customer ships to. The item type derives `halogen::Input`, which gives it typed columns, so the entries name its fields as they name a model's:

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use serde::{Deserialize, Serialize};

/// An address that a customer ships to, one of the list on their record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Address {
    /// What the customer calls it, such as "Home" or "Office".
    pub label: String,
    pub street: String,
    pub city: String,
    #[serde(default)]
    pub postal_code: Option<String>,
    pub country: String,
    /// Where an order ships unless the customer picks another.
    #[serde(default)]
    pub primary: bool,
}
# fn main() {}
```

`Customer::addresses` is an `Option<Json<Vec<Address>>>`, which the customer's View page shows as cards, two to a row:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::entries::{IconEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::table::FontWeight;

use crate::models::{Address, Customer};

fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((RepeatableEntry::new(Customer::addresses)
        .label("Addresses")
        .placeholder("No addresses")
        .grid(2)
        .columns(2)
        .schema((
            TextEntry::new(Address::label).hidden_label().weight(FontWeight::Medium),
            IconEntry::new(Address::primary)
                .boolean()
                .labels([(true, "Primary"), (false, "Other")])
                .icon_only(),
            TextEntry::new(Address::street).column_span_full(),
            TextEntry::new(Address::city),
            TextEntry::new(Address::country),
        ))
        .column_span_full(),))
}
# fn main() {}
```

Only the fields that the entries name reach the page: `postal_code`, which no entry shows here, never leaves the server.

A column that isn't a JSON list is a compile error:

<details>
<summary><code>RepeatableEntry::new</code> on a text column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, RepeatableEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((RepeatableEntry::new(Order::notes),))
}
# fn main() {}
```

```text
error[E0277]: a repeatable entry can't repeat a column of type `Option<String>`
 --> src/admin/resources/orders.rs:6:47
  |
6 |     infolist.components((RepeatableEntry::new(Order::notes),))
  |                          -------------------- ^^^^^^^^^^^^ this column isn't a JSON list of items
  |                          |
  |                          required by a bound introduced by this call
  |
  = help: the trait `EntryItems` is not implemented for `Option<String>`
  = note: `RepeatableEntry::new` takes a `Json<Vec<T>>` column, or an `Option` of one, of a type `T` that derives `Deserialize` and `Serialize`; `RepeatableEntry::relationship` repeats a relation's records
```

</details>

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.new)

## Layout

### `schema`

Adds the components each item shows: entries of the item's type, and layouts of them. A tuple mixes component types, and an array or a `Vec` holds one type. Each call adds after the components already there. The items load with the record, so the schema holds no [lazy section](entry-basics.md#sectionlazy), and the panel fails to boot on one.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### `columns`

Sets the columns that each item lays its components out in, one unless set, as [`Infolist::columns`](entry-basics.md#infolistcolumns) does for the whole infolist.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### `grid`

Lays the items out side by side: a number, of which the container shows as many as keep 14rem each, or a [`Responsive`](../forms/grid-and-flex.md) of them. The items stack, one under the other, unless set.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### `table`

Shows the items as the rows of a table, with a `TableColumn` heading each component of the schema, in the same order. Each cell shows its entry without the entry's label, which the column's header gives, and screen readers still read. Call it after `schema`: the panel fails to boot when the columns don't pair off one for one with the schema's components, with ``the `orders` entry's table has a column for each component of its schema``.

`TableColumn::new` takes the header, as words or a catalog key, and four options:

| Method | Takes | Does |
|---|---|---|
| `hidden_header_label` | | Keeps the header for screen readers alone |
| `wrap_header` | | Lets a long header run onto more lines |
| `alignment` | `Alignment` | Aligns the header and its cells, as `Alignment::End` for amounts |
| `width` | a CSS length | Sets the column's width, as `"8rem"` |

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### `without_container`

Drops the card around each item, or the border around the table, so the items read as a plain list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

An entry processes at most 1,000 items. With more, the View page answers `413` before it builds any of them, rather than show some and leave the reader to guess, with:

```text
The `orders` entry processes at most 1000 items.
```

The cap is a guard, not a pager: a relation that grows without bound, as the order lines that hold a best-selling product, belongs in a [relation manager](../resources/relation-managers.md), which pages through its records.

### `max_items_for_processing`

Moves the cap, down so that a page fails early on a list that should never be long, or up for a list you know stays bounded:

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
RepeatableEntry::relationship(Order::items)
    .schema((
        TextEntry::new(OrderItem::quantity),
        TextEntry::new(OrderItem::unit_price).money("USD"),
    ))
    .max_items_for_processing(100)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Processes every item, however many there are. Use it where the data bounds the list, as the few addresses of a customer.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

The page receives one object per item, with the values of its entries under `values`, so `equals("record.addresses.0.values.city", "Austin")` reads the first address's city:

```rust,no_run,test_harness {title="tests/customer_view.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Address, Customer, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_customer_shows_their_addresses(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let home = Address {
        label: "Home".into(),
        street: "1100 Congress Ave".into(),
        city: "Austin".into(),
        postal_code: Some("78701".into()),
        country: "United States".into(),
        primary: true,
    };
    let customer = create!(Customer::factory() { addresses: Some(Json(vec![home])) }).await?;

    app.halogen()
        .show::<CustomerResource>(customer.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.addresses.0.values.city", "Austin")
        .missing("record.addresses.0.values.postal_code");
    Ok(())
}
```

[Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`Repeater`](../forms/repeater.md), which edits a JSON list
- How-to: [Manage related records](../resources/relation-managers.md), to change a relation's records
- Testing: [Test resource pages and writes](../testing/resources.md)
