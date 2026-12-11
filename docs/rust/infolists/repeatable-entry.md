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

`RepeatableEntry` repeats a read-only schema for related records or items stored in a JSON list.

## Usage

Display the customer’s orders as rows in an infolist table:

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

**Binds to:** relations to many through [`RepeatableEntry::relationship`](#repeatableentryrelationship), or `Json<Vec<T>>` and `Option<Json<Vec<T>>>` through [`RepeatableEntry::new`](#repeatableentrynew).

**Compiles only in:** an infolist. Edit items with a [`Repeater`](../forms/repeater.md). Child entries bind to the item type, so `Order::total` accepts [`TextEntry`](text-entry.md) numeric options. [Infolists](index.md#an-infolist-in-a-resource) shows the surrounding resource.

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

Write the relation method as a path inside the resource’s `infolist()`. The macro names the entry after the relation, for example `orders`. Each related record supplies one set of child entry values.

The View page loads the relation in one query. When the related model has a panel resource, that resource’s [query scope](../resources/scoping.md) and `view_any` policy restrict the results. Soft-deleted records are excluded when that resource uses soft deletes. A denied relation shows the placeholder. Without a registered resource, those resource checks do not apply.

Relationship entries require the resource macro to bind their relation. An action modal infolist cannot perform that binding and fails at boot:

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

Child entries can read item columns or compute values from the item. They cannot load an item’s relations; nesting a relationship entry in the schema fails at boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## RepeatableEntry::new

Bind a JSON list column to entries for each item. The item type implements `Serialize` and `Deserialize`; derive `halogen::Input` to expose typed columns:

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

Shop’s `Customer::addresses` stores `Option<Json<Vec<Address>>>`. Arrange its addresses as cards:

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

The response contains only the named entries. Because this schema leaves out `postal_code`, the server does not send that value. Binding a text column instead of a JSON list fails to compile:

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

Declare the entries and layouts repeated for each item. Use tuples for mixed component types, and arrays or vectors for a single type. Calls append to the schema. A [lazy section](entry-basics.md#sectionlazy) in an item fails at boot because each item’s contents load together.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### `columns`

Choose the grid columns within an item. The default is one. Counts and breakpoints follow [`Infolist::columns`](entry-basics.md#infolistcolumns).

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### `grid`

Choose how many cards share a row. `grid(2)` stacks cards below 28rem of container width and displays two columns above it. Use [`Responsive`](../layouts/grid-and-flex.md) for explicit breakpoints. Without a grid option, cards stack.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### `table`

Display an item per row, with column headers matching the schema components in order. Visible headers replace the child labels, which remain available to screen readers. Set `table` after `schema`.

A mismatched count panics with ``the `addresses` entry's table has a column for each component of its schema``. Relationship entries receive their names after construction, so their mismatch message contains an empty name.

`TableColumn::new` accepts header text or a catalog key. These methods configure a column:

| Method | Takes | Does |
|---|---|---|
| `hidden_header_label` | — | Keeps the header available only to screen readers |
| `wrap_header` | — | Wraps long header text |
| `alignment` | `Alignment` | Aligns the header and cells |
| `width` | CSS length | Sets column width, such as `"8rem"` |

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### `without_container`

Leave out item cards or a table’s outer border. The customer’s address labels and streets appear without surrounding cards:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Addresses shows Home at 1480 Valencia Street and Office at 600 Montgomery Street without card borders."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((
        RepeatableEntry::new(Customer::addresses)
            .label("Addresses")
            .schema((
                TextEntry::new(Address::label),
                TextEntry::new(Address::street),
            ))
            .without_container()
            .column_span_full(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

An entry processes at most 1,000 items by default. Exceeding the cap returns `413` before building entry states:

```text
The `orders` entry processes at most 1000 items.
```

This limit does not paginate a relation. Choose a [relation manager](../resources/relation-managers.md) for an unbounded collection.

### `max_items_for_processing`

Choose a cap that fits your data. This order infolist permits up to 100 lines:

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

Remove the cap for data with a known bound, such as a small address book.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

Each item reaches the page as an object with its entry states under `values`. Check nested values and verify that fields omitted from the schema stay absent. [Test resource pages and writes](../testing/resources.md) describes the request helpers:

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
