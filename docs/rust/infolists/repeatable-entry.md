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

`RepeatableEntry` draws a read-only entry schema for each related record or stored JSON item.

## Usage

Show a customer’s orders as rows, with child entries bound to the order model.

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

**Binds to:** Relations to many, `Json<Vec<T>>` and nullable JSON lists. Child entries bind to the item type. The builder is an infolist component, not an editable repeater.

**Compiles only on:** an infolist whose model matches the parent column, with child entries matching the item type.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `schema` | item entries and layouts | Defines each item’s contents. |
| [Item columns](#columns) | `columns` | number or `Responsive` | Sets columns within each item. |
| [Item grid](#grid) | `grid` | number or `Responsive` | Sets columns of items. |
| [Table presentation](#table) | `table` | `TableColumn` iterator | Uses rows instead of cards. |
| [Container opt-out](#without_container) | `without_container` | — | Removes card or table borders. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Sets the processing cap. |
| [Processing limit opt-out](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Removes the processing cap. |

Also use the shared [entry options](entry-basics.md).

## Related items [#repeatableentryrelationship]

Write the relation as a path inside the resource’s `infolist` so the macro can bind its name. The relation loads in one query. A registered related resource applies its scope, `view_any` policy and soft-delete exclusion. Denial shows the placeholder. Child entries may read or compute item values but cannot load nested item relations.

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## Stored JSON items [#repeatableentrynew]

Bind a stored JSON list whose item type implements serialization and deserialization. Derive `halogen::Input` on the item to expose typed columns. Only declared child entry values travel to the browser; omitted item attributes are not sent.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.new)

## Layout

### Schema

Pass child entries and layouts to `schema`. Their typed columns belong to the JSON item or related model. Relationship entries inside an item schema are rejected at boot.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### Item columns [#columns]

Set the grid column count inside each repeated item. Pass a number or responsive declaration to fit the item’s entries to its available width.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### Item grid [#grid]

Set the number of repeated items beside each other with `grid`. This differs from `columns`, which arranges entries within one item.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### Table presentation [#table]

Call `table` after `schema` with one `TableColumn` per child entry. Header options include `hidden_header_label`, `wrap_header`, `alignment` and `width`. Layout children and mismatched header counts fail while building the declaration.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### Container opt-out [#without_container]

Call `without_container()` to remove the surface and border around repeated items. Their entries and loading behavior remain the same.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

The processing cap protects the response from large collections. Its default is 1,000 items; exceeding it returns `413` before entry states are assembled. This is a rejection rather than pagination. Use a relation manager when the collection can grow without a bound.

```text
The `orders` entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

Set `max_items_for_processing` to bound conversion into entry state. The default is 1,000 items. Exceeding it returns `413` before states are built; it does not paginate the collection. Use a relation manager for unbounded related records.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.max_items_for_processing)

### Processing limit opt-out [#without_max_items_for_processing]

Call `without_max_items_for_processing()` to process every item. This removes the protection against an unexpectedly large relationship or JSON list.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

Each repeated item carries child state under `values`. Compare its nested attributes and assert omitted item fields stay absent. [Test resource pages and writes](../testing/resources.md) covers View requests.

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

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
