---
title: RepeatableEntry
description: Display related records or JSON list items as cards, grids or table rows of read-only entries.
type: reference
related:
  - infolists/entry-basics
  - forms/repeater
  - resources/relation-managers
  - users-and-access/authorization
  - testing/resources
prerequisites:
  - infolists
filament: RepeatableEntry
---

`RepeatableEntry` shows the same read-only entries for each record that a relation relates, or for each item of a JSON list column.

## Usage

The customer resource's `infolist` shows the customer's name over their orders. Inside `RepeatableEntry::relationship(Customer::orders)`, the child entries read `Order` columns.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s name over their orders as the rows of a table: each order’s number, status badge, total in dollars and placed date."'}

Each order is a row of a table, under four headings in the order of the four entries. **Total** takes an end-aligned column 8rem wide. A customer without orders shows **No orders yet**.

**Binds to:** a relation to many records, or a `Json<Vec<T>>` column or an `Option` of one. For a list that users edit, use a [repeater](../forms/repeater.md).

**Compiles only on:** a relation or a column of the parent model, with child components of the related model or of the item type. A JSON column's items derive `Serialize` and `Deserialize`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `schema` | Entries and layouts of the item | Adds to what each item shows. |
| [Item columns](#columns) | `columns` | A number or `Responsive` | Lays out the entries inside each item. |
| [Item grid](#grid) | `grid` | A number or `Responsive` | Places the items beside one another. |
| [Table presentation](#table) | `table` | `TableColumn`s | Shows each item as a table's row. |
| [Container opt-out](#without_container) | `without_container` | Nothing | Removes the card or the table's border. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Sets how many items the entry processes. |
| [Processing limit opt-out](#without_max_items_for_processing) | `without_max_items_for_processing` | Nothing | Processes every item. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the grid span around the entry.

## Related items [#repeatableentryrelationship]

`RepeatableEntry::relationship` takes a relation of the model, such as `Customer::orders`. Write it as a path in the resource's `infolist()` itself, where the resource macro reads it and names the entry after it. Anywhere else, such as in an action's modal, the entry has no relation and panics:

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

The View page loads the relation with the record, in one query. A registered resource of the related model applies its [scope](../../users-and-access/authorization.md#scoping) and its `view_any`. A user whom `view_any` denies gets no records, so the placeholder shows.

Each child entry reads the item's own columns, or computes from the item. An item loads no relation of its own, so a relationship entry among the children panics.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## Stored JSON items [#repeatableentrynew]

`RepeatableEntry::new` repeats the items of a JSON list column, such as `Customer::addresses`. The item type derives `Serialize` and `Deserialize`, and `halogen::Input` gives `Address` the typed fields that the child entries name.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/3]{meta='title="src/models/customer.rs"'}

Export `Address` from the models module. The customer's infolist shows each address's label, a primary mark, the street, the city and the country. Only the values that the child entries show reach the browser, so the stored postal code stays on the server.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/4]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s two addresses as cards side by side: Home with a green check, Office with a red cross, each with street, city and country."'}

A scalar column, such as `Order::notes`, holds no items, even when its text looks like JSON.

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

`schema` takes the entries and layouts that each item shows: a tuple, or an array or a `Vec` of one type. A second call adds its components after the first's. The items load with the record, so a lazy section among them panics:

```text
the `orders` entry's items load with the record, so they hold no lazy section
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### Item columns [#columns]

`columns` lays out the entries inside each item, in one column unless set. The addresses take two, where the street spans both and the city sits beside the country.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### Item grid [#grid]

`grid` places whole items side by side, where they stack unless set. A number fits as many columns as keep 14rem each, and `Responsive` sets the columns at each breakpoint, as it does for `columns`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### Table presentation [#table]

`table` shows the items as the rows of a table, with one `TableColumn` for each component of the schema, in order. Call it before or after `schema`. A second call replaces the first's columns. `TableColumn::new` takes the heading, words or a catalog's key, and `hidden_header_label`, `wrap_header`, `alignment` and `width` set the column. A hidden heading still reads out to screen readers. A column whose component the user may not see goes with it.

A table with another number of columns than the schema has components fails the boot:

```text
CustomerResource's infolist: the `orders` entry's table has 3 columns for the 4 components of its schema: give it a column for each
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### Container opt-out [#without_container]

`without_container()` lists the items without the card around each one, or a table without its border. This `Infolist<Customer>` keeps each address's label and street, and spans the outer grid.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Addresses shows Home at 1480 Valencia Street and Office at 600 Montgomery Street without card borders."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

An entry processes at most 1,000 items, `halogen::entries::MAX_ITEMS_FOR_PROCESSING`. A record with more answers `413` before Halogen builds the items' states. The limit refuses the record rather than paging its items, so put a collection that can grow past it in a [relation manager](../../resources/relation-managers.md).

```text
The `orders` entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

`max_items_for_processing` sets one entry's limit. Here the order resource's `infolist` shows at most 100 lines, each with its quantity and unit price, and an order of 101 lines answers `413`.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/9]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.max_items_for_processing)

### Processing limit opt-out [#without_max_items_for_processing]

`without_max_items_for_processing()` processes every item. Use it only where every related record or stored item fits in one response.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

Each item's state carries its child entries' values under `values`, beside the `urls` that they link to. The [View test](../testing/resources.md) creates a customer whose Austin address has a postal code. It checks the first item's `values.city`, and that `values.postal_code` is absent from the response.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/repeatable_entry.rs#infolists/repeatable-entry/10]{meta='title="tests/customer_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
