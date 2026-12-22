---
title: Repeatable Entry
description: Show each related record or stored item with entries of its own, one below another, side by side or in a table.
type: reference
related:
  - infolists/entries
  - infolists/text-entry
  - forms/repeater
  - resources/managing-relationships
filament: RepeatableEntry
api:
  rust: halogen::entries::RepeatableEntry
  go: halogenhq.dev/halogen/entries.RepeatableEntry
---

## Introduction

A repeatable entry shows the same entries for each item of a list. For example, a customer has several addresses, and each one has a label and a street. Pass the list to :rust[`RepeatableEntry::new`]:go[`entries.NewRepeatableEntry`] and the entries of an item to :rust[`schema`]:go[`Schema`]:

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/addresses]{meta='title="src/admin/resources/customers.rs" preview="A View page with the Home address at 1480 Valencia Street, a line, and the Office address at 600 Montgomery Street."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/address_cards.go#infolists/repeatable-entry/addresses]{meta='title="admin/customers.go"'}

By default, the items stack with a line between them. In a modal or an expanded table row, each item gets a card instead. A customer without addresses shows the entry's [placeholder](entries.md#explaining-a-value).

A repeatable entry only works in an infolist. In a form, use a [repeater](../forms/repeater.md).

## Reading items from a field

:::rust
The column holds the addresses as JSON, in a `Json<Vec<Address>>` that may sit in an `Option`. Derive `halogen::Input` on the item so its entries can name their fields:
:::

:::go
The field holds the addresses as JSON, in a `db.JSON[[]Address]` or a pointer to one. `Schema` receives an empty address, and each entry takes a pointer to one of its fields:
:::

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/3]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#infolists/repeatable-entry/3]{meta='title="models/customer.go"'}

:::rust
The compiler rejects a column that holds no list, such as an order's notes:

::include[../../rust/examples/shop/tests/compile_fail/infolists/repeatable_entry/repeatableentrynew_3.rs#infolists/repeatable-entry/5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

The compiler reports:

```text
error[E0277]: a repeatable entry can't repeat a column of type `Option<String>`
```
:::

## Showing related records

To show the records of a relationship, use :rust[`RepeatableEntry::relationship`]:go[`entries.NewRelationshipRepeatableEntry`]. :rust[It works with any relationship to many records.]:go[It works with a `has_many` or a `belongs_to_many` relationship.] Here, the customer's orders appear in a [table](#showing-the-items-in-a-table):

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/1]{meta='title="src/admin/resources/customers.rs" preview="A table of three orders with their number, status badge, total and date."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/customers.go#infolists/repeatable-entry/1]{meta='title="admin/customers.go"'}

Halogen only loads the records that the user may list.

The entries inside read the item itself. They can't show another relationship or sit in a section that loads later.

## Arranging the items

You may put the items side by side using :rust[`grid`]:go[`Grid`] and arrange the entries inside each item using :rust[`columns`]:go[`Columns`]:

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/4]{meta='title="src/admin/resources/customers.rs" preview="A View page with Home and Office side by side, each with a check or a cross, a street, a city and a country."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses.go#infolists/repeatable-entry/4]{meta='title="admin/customers.go"'}

By default, the items stack and their entries share one column. When there's less room, fewer items share a row.

If the items are short, you may leave out the lines and the cards using :rust[`without_container`]:go[`WithoutContainer`]:

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/7]{meta='title="src/admin/resources/customers.rs" preview="A View page with the Home and Office addresses below each other without a line between them."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses_without_container.go#infolists/repeatable-entry/7]{meta='title="admin/customers.go"'}

## Showing the items in a table

If your team compares the items, a table is easier to read. Pass a heading for each entry to :rust[`table`]:go[`Table`], as the orders above do. Use :rust[`TableColumn::new`]:go[`entries.NewTableColumn`] to create one.

The first heading belongs to the first entry in :rust[`schema`]:go[`Schema`], the second to the second, and so on. If the numbers differ, the panel fails to start. If a user may not see an entry, its heading disappears too.

If you put several entries in a [group](../forms/layout.md), they share one cell and need one heading. If you call :rust[`schema`]:go[`Schema`] again, its entries come after the ones you already added.

The orders place their totals at the end of the column using :rust[`alignment`]:go[`Alignment`] and give that column a fixed CSS width using :rust[`width`]:go[`Width`].

### Changing the headings

A narrow column may not need a visible heading. Use :rust[`hidden_header_label`]:go[`HiddenHeaderLabel`] to keep it for screen readers alone. To let a long heading take several lines, use :rust[`wrap_header`]:go[`WrapHeader`]:

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/headings]{meta='title="src/admin/resources/customers.rs" preview="A table of addresses with a check or a cross under an empty heading and a heading on two lines."'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/address_table.go#infolists/repeatable-entry/headings]{meta='title="admin/customers.go"'}

## Limiting the number of items

By default, a repeatable entry shows up to 1,000 items. You may set another limit using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/infolists/src/repeatable_entry.rs#infolists/repeatable-entry/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/repeatable-entry/admin/orders.go#infolists/repeatable-entry/9]{meta='title="admin/orders.go"'}

If an order has more items than that, the View page fails with a 413 error. Your team never sees part of an order without knowing it.

To remove the limit, use :rust[`without_max_items_for_processing`]:go[`WithoutMaxItemsForProcessing`]. If the list can keep growing, show the records in a [table below the page](../resources/managing-relationships.md) instead, which loads them a page at a time.

## Available methods

A repeatable entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Stored items | `RepeatableEntry::new` | `NewRepeatableEntry` | Read a list from one field. |
| Related records | `RepeatableEntry::relationship` | `NewRelationshipRepeatableEntry` | Read a relationship to many records. |
| Contents | `schema` | `Schema` | Add entries to what each item shows. |
| Arrangement | `grid`, `columns` | `Grid`, `Columns` | Set the items in a row and the columns inside each. |
| Plain list | `without_container` | `WithoutContainer` | Leave out the lines or cards between the items. |
| Table | `table`, `TableColumn::new` | `Table`, `NewTableColumn` | Show the items as rows under headings. |
| Heading | `hidden_header_label`, `wrap_header` | `HiddenHeaderLabel`, `WrapHeader` | Hide a heading from view or let it wrap. |
| Column | `alignment`, `width` | `Alignment`, `Width` | Align a column or fix its width. |
| Limit | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the limit on items. |
