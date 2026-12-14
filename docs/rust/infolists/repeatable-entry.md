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

`RepeatableEntry` displays the same set of read-only entries for each related record or each item in a JSON list.

## Usage

Put this builder in the customer resource's `infolist` method. It takes and returns `Infolist<Customer>`. Inside `Customer::orders`, the child entries read `Order` columns.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s name over their orders as the rows of a table: each order’s number, status badge, total in dollars and placed date."'}

The customer's name spans the grid above the orders table. The four headings follow the order of the four entries. **Total** gets an end-aligned column eight rem wide.

**Binds to:** A relation to many records, `Json<Vec<T>>` or an optional JSON list. For an editable list, use a [repeater](../forms/repeater.md).

**Compiles only on:** A relation or column on the parent model and components of the related model or item type. A JSON column must implement `EntryItems`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `schema` | item entries and layouts | Choose what one item shows. |
| [Item columns](#columns) | `columns` | number or `Responsive` | Arrange entries inside a card. |
| [Item grid](#grid) | `grid` | number or `Responsive` | Place cards beside one another. |
| [Table presentation](#table) | `table` | `TableColumn` iterator | Give each item a row. |
| [Container opt-out](#without_container) | `without_container` | None | Remove the surrounding container. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bound the number of items processed. |
| [Processing limit opt-out](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Process the entire collection. |

Use [entry options](entry-basics.md) for the surrounding label, placeholder and grid span.

## Related items [#repeatableentryrelationship]

Write `RepeatableEntry::relationship(Customer::orders)` directly in the resource's `infolist` so the macro can name the relation. Moving the path out of that method can leave it unbound.

```text
an infolist can't name a repeatable entry: write its relation as a path, as in `RepeatableEntry::relationship(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

The relation loads in one query. A registered orders resource supplies its [scope](../resources/scoping.md), `view_any` check and soft-delete exclusion. A denial leaves the placeholder. Each child can read or compute order values. It can't load another relation inside the item.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.relationship)

## Stored JSON items [#repeatableentrynew]

Use `RepeatableEntry::new` for `Customer::addresses`. The item type must serialize and deserialize. Derive `halogen::Input` to give `Address` typed fields for the child entries.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/3]{meta='title="src/models/customer.rs"'}

Export `Address` from the models module. In the customer infolist, use the address label, a primary indicator, street, city and country. The stored postal code stays out of the entry state because the schema omits it.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/4]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s two addresses as cards side by side: Home with a green check, Office with a red cross, each with street, city and country."'}

A scalar such as `Order::notes` can't provide items, even when it holds text that looks like JSON.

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

Pass a tuple of entries and layouts to `schema` for a mix of component types. An array or vector works for one type. Repeated calls append components. Each item loads with its parent, so nested lazy sections fail boot.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.schema)

### Item columns [#columns]

`columns` arranges entries within one item. It defaults to one column. In the address example, the street spans both columns and the city sits beside the country.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.columns)

### Item grid [#grid]

`grid` places whole items side by side. Cards stack by default. A numeric grid fits as many columns as can keep 14rem each. Use `Responsive` for explicit breakpoints on either grid.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.grid)

### Table presentation [#table]

Call `table` after `schema`. Give each component a `TableColumn` in order. A count mismatch panics while building the declaration. Use `hidden_header_label`, `wrap_header`, `alignment` and `width` to adjust individual columns.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.table)

### Container opt-out [#without_container]

To list addresses without a card around each one, call `without_container()`. This `Infolist<Customer>` keeps only the label and street and spans the outer grid.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Addresses shows Home at 1480 Valencia Street and Office at 600 Montgomery Street without card borders."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_container)

## Item limit

The default cap is 1,000 items. A larger collection returns `413` before Halogen assembles item state. For orders that can grow beyond the cap, use a [relation manager](../resources/relation-managers.md) with pagination.

```text
The `orders` entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

To cap one order at 100 lines for display, put this component in the order resource's `infolist`. It reads quantity and unit price from `OrderItem`. A 101st line rejects the request instead of starting another page.

::include[../../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/9]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.max_items_for_processing)

### Processing limit opt-out [#without_max_items_for_processing]

`without_max_items_for_processing()` removes the cap. Use it only when you can afford to process and send every related record or stored item.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.RepeatableEntry.html#method.without_max_items_for_processing)

## Testing

The [View test](../testing/resources.md) creates a customer with an Austin address that includes a postal code. It checks the first item's `values.city` and verifies that `values.postal_code` is absent from the response.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/repeatable_entry.rs#infolists/repeatable-entry/10]{meta='title="tests/customer_view.rs"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
