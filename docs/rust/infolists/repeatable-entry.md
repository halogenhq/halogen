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

`RepeatableEntry` shows the same read-only entries for each related record or each item of a stored JSON list.

## Usage

Put the entry in the customer resource's `infolist` method, which takes and returns `Infolist<Customer>`. Inside `Customer::orders`, the child entries read `Order` columns.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s name over their orders as the rows of a table: each order’s number, status badge, total in dollars and placed date."'}

The customer's name spans the grid above the orders table. The four headings follow the order of the four entries, and **Total** gets an end-aligned column eight rem wide.

**Binds to:** a relation to many records, `Json<Vec<T>>` or an optional JSON list. For a list that users edit, use a [repeater](../forms/repeater.md).

**Compiles only on:** a relation or a column of the parent model, with components of the related model or the item type. A JSON column's item type implements `EntryItems`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `schema` | Item entries and layouts | Chooses what one item shows. |
| [Item columns](#columns) | `columns` | A number or `Responsive` | Arranges the entries inside a card. |
| [Item grid](#grid) | `grid` | A number or `Responsive` | Places cards beside one another. |
| [Table presentation](#table) | `table` | `TableColumn`s | Gives each item a row. |
| [Container opt-out](#without_container) | `without_container` | Nothing | Removes the surrounding container. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bounds the number of items processed. |
| [Processing limit opt-out](#without_max_items_for_processing) | `without_max_items_for_processing` | Nothing | Processes the whole collection. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the grid span around the entry.

## Related items [#repeatableentryrelationship]

Write `RepeatableEntry::relationship(Customer::orders)` in the resource's `infolist` itself, where the macro reads the relation's path. Built anywhere else, the entry has no relation, and the panel refuses it:

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

The relation loads in one query. A registered orders resource supplies its [scope](../resources/scoping.md), its `view_any` check and its soft-delete exclusion, and a user whom `view_any` denies sees the placeholder. Each child entry reads or computes the order's own values, and loads no relation of the order.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## Stored JSON items [#repeatableentrynew]

`RepeatableEntry::new` repeats a JSON list column, such as `Customer::addresses`. The item type serializes and deserializes, and deriving `halogen::Input` gives `Address` the typed fields that the child entries name.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/3]{meta='title="src/models/customer.rs"'}

Export `Address` from the models module. The customer's infolist shows each address's label, a primary mark, the street, the city and the country. The stored postal code stays out of the entry's state, since no entry of the schema shows it.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/4]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s two addresses as cards side by side: Home with a green check, Office with a red cross, each with street, city and country."'}

A scalar column such as `Order::notes` holds no items, even when its text looks like JSON.

<details>
<summary>Why optional order notes can't supply a repeated entry</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/repeatable_entry/repeatableentrynew_3.rs#infolists/repeatable-entry/5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

```text
error[E0277]: a repeatable entry can't repeat a column of type `Option<String>`
```

</details>

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.new)

## Layout

### Schema

`schema` takes a tuple of entries and layouts, or an array or a vector of one type. A second call appends its components. Each item loads with its parent, so a lazy section inside the schema fails the boot.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### Item columns [#columns]

`columns` arranges the entries within one item, in one column by default. In the address example, the street spans both columns and the city sits beside the country.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### Item grid [#grid]

`grid` places whole items side by side, where cards otherwise stack. A number fits as many columns as keep 14rem each, and `Responsive` sets the breakpoints of either grid.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### Table presentation [#table]

`table` shows each item as a row, with one `TableColumn` for each component of the schema, in order. Call it before or after `schema`. A column takes `hidden_header_label`, `wrap_header`, `alignment` and `width`.

A table with another number of columns than the schema has components fails the boot:

```text
CustomerResource's infolist: the `orders` entry's table has 3 columns for the 4 components of its schema: give it a column for each
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### Container opt-out [#without_container]

`without_container()` lists the items without a card around each one. This `Infolist<Customer>` keeps the label and the street, and spans the outer grid.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Addresses shows Home at 1480 Valencia Street and Office at 600 Montgomery Street without card borders."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

The entry processes at most 1,000 items. A larger collection answers `413` before Halogen builds the items' state. The cap refuses the record rather than paging its items, so a collection of orders that can grow past it belongs in a [relation manager](../resources/relation-managers.md).

```text
The `orders` entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

`max_items_for_processing` sets the cap of one entry. Here the order resource's `infolist` shows at most 100 lines, each with its quantity and unit price from `OrderItem`, and a 101st line refuses the request.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/9]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.max_items_for_processing)

### Processing limit opt-out [#without_max_items_for_processing]

`without_max_items_for_processing()` removes the cap. Use it only where every related record or stored item can be processed and sent.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

The [View test](../testing/resources.md) creates a customer whose Austin address has a postal code. It checks the first item's `values.city`, and that `values.postal_code` is absent from the response.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/repeatable_entry.rs#infolists/repeatable-entry/10]{meta='title="tests/customer_view.rs"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
