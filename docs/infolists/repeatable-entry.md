---
title: RepeatableEntry
description: Show related records or stored JSON items as cards, a plain list or rows in a table.
type: reference
related:
  - infolists/entry-basics
  - infolists/text-entry
  - forms/repeater
  - resources/relation-managers
prerequisites:
  - infolists
filament: RepeatableEntry
api:
  rust: halogen::entries::RepeatableEntry
  go: halogenhq.dev/halogen/entries.RepeatableEntry
---

`RepeatableEntry` displays each related record or JSON item as a card or table row.

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/1]{meta='title="src/admin/resources/customers.rs" preview="The customer’s orders appear in a table with a number, status badge, total in dollars and date for each order."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/customers.go#infolists/repeatable-entry/1]{meta='title="admin/customers.go"'}

## Options

See [Entry basics](entry-basics.md) for shared options.

| Option | Rust | Go | Does |
|---|---|---|---|
| Related records | `relationship` | `NewRelationshipRepeatableEntry` | Loads a relationship to many records. |
| JSON items | `new` | `NewRepeatableEntry` | Reads a list from one column. |
| Contents | `schema` | `Schema` | Appends components bound to the item. |
| Item columns | `columns` | `Columns` | Arranges components inside each card, in one column by default. |
| Grid | `grid` | `Grid` | Places cards side by side. They stack by default. |
| Table | `table` | `Table` | Places each item in a row. |
| Container | `without_container` | `WithoutContainer` | Removes the card around each item. |
| Limit | `max_items_for_processing` | `MaxItemsForProcessing` | Changes the default limit of 1,000 items. |
| All items | `without_max_items_for_processing` | `WithoutMaxItemsForProcessing` | Removes the processing limit. |

## Match headings to cells

Declare one :rust[`TableColumn`]:go[`entries.NewTableColumn`] per top-level component, in the same order. A mismatch stops the panel at boot. Bind the entries to the item itself. An item can’t load another relationship or a lazy section.

| Option | Rust | Go | Does |
|---|---|---|---|
| Hidden heading | `hidden_header_label` | `HiddenHeaderLabel` | Keeps the heading for screen readers. |
| Long heading | `wrap_header` | `WrapHeader` | Allows multiple lines. |
| Alignment | `alignment` | `Alignment` | Aligns the heading and cells together. |
| Width | `width` | `Width` | Sets a CSS length such as `8rem`. |

## Show addresses from JSON

:rust[Store addresses in `Json<Vec<Address>>`, optionally inside `Option`. Derive `halogen::Input` to refer to the address fields as typed columns.]:go[Store addresses in `db.JSON[[]Address]` or a pointer to it. Build the item’s entries over a probe of `Address`.]

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/3]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#infolists/repeatable-entry/3]{meta='title="models/customer.go"'}

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/4]{meta='title="src/admin/resources/customers.rs" preview="Ethan Carter’s Home and Office cards show a check and a cross respectively, followed by the street, city and country."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses.go#infolists/repeatable-entry/4]{meta='title="admin/customers.go"'}

For a compact list, leave out the cards.

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Addresses shows Home at 1480 Valencia Street and Office at 600 Montgomery Street without card borders."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses_without_container.go#infolists/repeatable-entry/7]{meta='title="admin/customers.go"'}

:::rust
<details>
<summary>Why order notes can’t supply the items</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/repeatable_entry/repeatableentrynew_3.rs#infolists/repeatable-entry/5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

```text
error[E0277]: a repeatable entry can't repeat a column of type `Option<String>`
```

</details>
:::

## Limit how many items View processes

An order above the processing limit fails the View request with HTTP 413. The user never sees a partial order. If the collection can grow indefinitely, use a paginated [relation manager](../rust/resources/relation-managers.md).

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/orders.go#infolists/repeatable-entry/9]{meta='title="admin/orders.go"'}
