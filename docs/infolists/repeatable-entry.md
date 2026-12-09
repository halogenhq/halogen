---
title: RepeatableEntry
description: Display related records or JSON list items as cards, grids or table rows of read-only entries.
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

`RepeatableEntry` displays a set of entries for each related record or item in a JSON list.

## Usage

Show a customer's orders as a table in the resource's `infolist`:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's name over their orders as the rows of a table: each order's number, status badge, total in dollars and placed date."}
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

**Binds to:** a relation to many through [`RepeatableEntry::relationship`](#repeatableentryrelationship), or `Json<Vec<T>>` and `Option<Json<Vec<T>>>` through [`RepeatableEntry::new`](#repeatableentrynew).

**Compiles only in:** an infolist. Use a [`Repeater`](../forms/repeater.md) to edit items in a form. The child entries use the item type, so `Order::total` above has the numeric options of [`TextEntry`](text-entry.md). See [Infolists](index.md#an-infolist-in-a-resource) for the surrounding resource.

## Options

| Method | Takes | Does |
|---|---|---|
| [`schema`](#schema) | item entries and layouts | Defines each item’s contents |
| [`columns`](#columns) | number or `Responsive` | Sets columns within each item |
| [`grid`](#grid) | number or `Responsive` | Sets columns of items |
| [`table`](#table) | `TableColumn` iterator | Uses rows instead of cards |
| [`without_container`](#without_container) | — | Removes card or table borders |
| [`max_items_for_processing`](#max_items_for_processing) | `usize` | Sets the processing cap |
| [`without_max_items_for_processing`](#without_max_items_for_processing) | — | Removes the processing cap |

`RepeatableEntry` accepts the shared [entry options](entry-basics.md).

## RepeatableEntry::relationship

Pass a relation method as a path in the resource's `infolist()`. The entry takes the relation's name, such as `orders`, and repeats its schema for each related record.

The View page loads each relation in one query. If the related model has a resource in the panel, its [query scope](../resources/scoping.md) and `view_any` policy control which records load. Soft-deleted records stay out when that resource uses soft deletes. A denied relation displays the entry placeholder; a relation without a registered resource loads without those resource checks.

A relationship entry needs the resource macro to bind its relation. An action modal's infolist cannot bind one and fails at boot with:

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

Child entries can read the item's columns or compute state from it. They cannot load a relation of that item; a relationship entry within the schema fails at boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## RepeatableEntry::new

Pass a JSON list column to repeat entries for its items. Each item type must implement `Serialize` and `Deserialize`. Deriving `halogen::Input` exposes typed columns for its fields:

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Address {
    pub label: String,
    pub street: String,
    pub city: String,
    #[serde(default)]
    pub postal_code: Option<String>,
    pub country: String,
    #[serde(default)]
    pub primary: bool,
}
# fn main() {}
```

Shop stores addresses in `Customer::addresses`, an `Option<Json<Vec<Address>>>`. Display them as cards in the customer's `infolist`:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Ethan Carter’s two addresses as cards side by side: Home with a green check, Office with a red cross, each with street, city and country."}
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

Only named entry values reach the page. This schema omits `postal_code`, so its value stays on the server. A column that is not a JSON list fails to compile:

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
```

</details>

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.new)

## Layout

### `schema`

Define the entries and layouts shown for each item. Tuples mix component types; arrays and vectors hold a single type. Repeated calls append components. A schema containing a [lazy section](entry-basics.md#sectionlazy) fails at boot because item contents load together.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### `columns`

Set the grid inside each item. It defaults to one column and follows the sizing rules of [`Infolist::columns`](entry-basics.md#infolistcolumns).

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### `grid`

Arrange cards in columns. `grid(2)` stacks them below 28rem of container width and displays two columns above that width. Use [`Responsive`](../forms/grid-and-flex.md) for explicit breakpoints. Cards stack by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### `table`

Display one row per item, with a header for each schema component in order. Entry labels remain available to screen readers while column headers label the visible cells. Call `table` after `schema`; a mismatched count panics with ``the `addresses` entry's table has a column for each component of its schema``. Relationship entries receive their names after construction, so their mismatch message has an empty entry name.

`TableColumn::new` accepts header text or a catalog key. Configure headers with these methods:

| Method | Takes | Does |
|---|---|---|
| `hidden_header_label` | — | Keeps the header available only to screen readers |
| `wrap_header` | — | Wraps long header text |
| `alignment` | `Alignment` | Aligns the header and cells |
| `width` | CSS length | Sets column width, such as `"8rem"` |

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### `without_container`

Remove the card around each item, or the border around a table.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

The default processing cap is 1,000 items. Exceeding it returns `413` before entry states are built, with:

```text
The `orders` entry processes at most 1000 items.
```

This cap does not paginate the relation. Use a [relation manager](../resources/relation-managers.md) for a collection that can grow without a bound.

### `max_items_for_processing`

Set a cap appropriate to the data. In an order's `infolist`, limit the number of order lines processed:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Remove the cap when your data has a known bound, such as a small address book.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

Each item reaches the page as an object whose `values` holds its entry states. Check nested paths and verify that unselected fields are absent. [Test resource pages and writes](../testing/resources.md) covers the request helpers.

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
    let customer = create!(Customer::factory() {
        addresses: Some(Json(vec![home])),
    })
    .await?;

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

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`Repeater`](../forms/repeater.md), which edits a JSON list
- How-to: [Manage related records](../resources/relation-managers.md), to change a relation's records
- Testing: [Test resource pages and writes](../testing/resources.md)
