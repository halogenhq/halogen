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

`entries.RepeatableEntry` shows the same read-only entries for each record that a relationship relates, or for each item of a JSON list column.

## Usage

The customer's infolist shows the customer's name over their orders. Inside `entries.NewRelationshipRepeatableEntry(&c.Orders)`, the `Schema` function's entries bind to a probe of `models.Order`.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/customers.go#infolists/repeatable-entry/1]{meta='title="admin/customers.go"'}

Each order is a row of a table, under four headings in the order of the four entries. **Total** takes an end-aligned column 8rem wide. A customer without orders shows **No orders yet**.

**Binds to:** a has-many or belongs-to-many relationship's field, `*[]R`, or a JSON list column, `*db.JSON[[]T]`. For a list that users edit, use a [repeater](../forms/repeater.md).

**Checked at boot:** that the entry is in the resource's `Infolist`, that it has a `Schema`, and that the `Schema` function takes the relationship's records or the column's items. Each problem fails the boot with the text that `laravel.New` returns.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `Schema` | `func(item *I) []form.Component` | Adds to what each item shows. |
| [Item columns](#columns) | `Columns` | `int` | Lays out the entries inside each item. |
| [Item grid](#grid) | `Grid` | `int` | Places the items beside one another. |
| [Table presentation](#table) | `Table` | `...*entries.TableColumn` | Shows each item as a table's row. |
| [Container opt-out](#without_container) | `WithoutContainer` | Nothing | Removes the card or the table's border. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Sets how many items the entry processes. |
| [Processing limit opt-out](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | Nothing | Processes every item. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the grid span around the entry.

## Related items [#repeatableentryrelationship]

`entries.NewRelationshipRepeatableEntry` takes a pointer to a relationship's field of the probe, such as `&c.Orders`, and names the entry after the relationship. A relationship of another kind than has-many or belongs-to-many fails the boot.

The View page loads the relationship with the record, in one query. When the panel has a resource of the related model, that resource's [scope](../../users-and-access/authorization.md#scoping) keeps the records that it reaches. A user whom its `ViewAny` denies gets no records, so the placeholder shows.

Each child entry reads the item's own columns, or computes from the item. An item loads no relationship of its own, so a relationship entry among the children fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the orders entry's items show their own columns alone, but its customer__name entry reads their customer relationship: show a column of the item
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewRelationshipRepeatableEntry)

## Stored JSON items [#repeatableentrynew]

`entries.NewRepeatableEntry` repeats the items of a JSON list column. The item type is a struct with JSON names, such as `models.Address`.

::include[../../../go/examples/shop/models/customer.go#infolists/repeatable-entry/3]{meta='title="models/customer.go"'}

The customer's `Addresses` field is a `*db.JSON[[]models.Address]`. The customer's infolist shows each address's label, a primary mark, the street, the city and the country. Only the values that the child entries show reach the browser, so the stored postal code stays on the server.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses.go#infolists/repeatable-entry/4]{meta='title="admin/customers.go"'}

A column that holds no list fails the boot, with the type to use:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the email entry repeats a list of items, which its column, of type string, doesn't hold: use a db.JSON[[]models.Address]
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewRepeatableEntry)

## Layout

### Schema

`Schema` takes a function that returns the entries and layouts that each item shows. The function takes a pointer to a probe of the item, so its entries bind to the related model's fields or the JSON item's. A second call adds its components after the first's, over a probe of the same item. The items load with the record, so a lazy section among them fails the boot:

```text
the orders entry's items load with the record, so they hold no lazy section
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Schema)

### Item columns [#columns]

`Columns` lays out the entries inside each item, in one column unless set. The addresses take two, where the street spans both and the city sits beside the country.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Columns)

### Item grid [#grid]

`Grid` places whole items side by side, where they stack unless set. It fits as many columns as keep 14rem each, up to the number that it takes.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Grid)

### Table presentation [#table]

`Table` shows the items as the rows of a table, with one `entries.NewTableColumn` for each component of the schema, in order. Call it before or after `Schema`. A second call replaces the first's columns. `entries.NewTableColumn` takes the heading, words or an `i18n.Label`, and `HiddenHeaderLabel`, `WrapHeader`, `Alignment` and `Width` set the column. A hidden heading still reads out to screen readers. A column whose component the user may not see goes with it.

A table with another number of columns than the schema has components fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the orders entry's table has 1 columns for 2 components: give it a column for each component of its Schema
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Table)

### Container opt-out [#without_container]

`WithoutContainer()` lists the items without the card around each one, or a table without its border. This infolist keeps each address's label and street, and spans the outer grid.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses_without_container.go#infolists/repeatable-entry/7]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.WithoutContainer)

## Item limit

An entry processes at most 1,000 items, `entries.MaxItemsForProcessing`. A record with more answers `413` before Halogen builds the items' states. The limit refuses the record rather than paging its items, so put a collection that can grow past it in a [relation manager](../../resources/relation-managers.md).

```text
The orders entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` sets one entry's limit. Here the order's infolist shows at most 100 lines, each with its quantity and unit price, and an order of 101 lines answers `413`.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/orders.go#infolists/repeatable-entry/9]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.MaxItemsForProcessing)

### Processing limit opt-out [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing()` processes every item. Use it only where every related record or stored item fits in one response.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.WithoutMaxItemsForProcessing)

## Testing

Each item's state carries its child entries' values under `values`, beside the `urls` that they link to. The [View test](../testing/resources.md) creates a customer whose Austin address has a postal code. `halogentest.ReadInfolist` reads the View page, and the test compares the item's whole state, which proves that the postal code is absent.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/tests/customer_test.go#infolists/repeatable-entry/10]{meta='title="tests/customer_test.go"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
