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

`entries.RepeatableEntry` draws a read-only entry schema for each related record or stored JSON item.

## Usage

Show a customer's orders as rows, with child entries bound to the order model:

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/customers.go#infolists/repeatable-entry/1]{meta='title="admin/customers.go"'}

**Binds to:** a has-many or belongs-to-many relationship's field, `*[]R`, or a JSON list column, `*db.JSON[[]T]`. Child entries bind to a probe of the item type, which `Schema`'s function takes. The entry belongs to the resource's infolist, not to an editable form.

**Checked at boot:** the item type that `Schema` reads must be the relationship's records or the column's items, and the entry must be in the resource's `Infolist`. Each problem fails the boot with the text that `laravel.New` returns.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item schema](#schema) | `Schema` | `func(item *I) []form.Component` | Defines each item's contents. |
| [Item columns](#columns) | `Columns` | `int` | Sets columns within each item. |
| [Item grid](#grid) | `Grid` | `int` | Sets columns of items. |
| [Table presentation](#table) | `Table` | `...*entries.TableColumn` | Uses rows instead of cards. |
| [Container opt-out](#without_container) | `WithoutContainer` | no argument | Removes card or table borders. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Sets the processing cap. |
| [Processing limit opt-out](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | no argument | Removes the processing cap. |

The entry also takes the options that every entry has, such as `Label`, `Placeholder` and `ColumnSpanFull`.

## Related items [#repeatableentryrelationship]

`entries.NewRelationshipRepeatableEntry` takes a pointer to the relationship's field of the probe, as `&c.Orders`. The relationship loads with the record. When the panel has a resource of the related model, that resource's scope keeps the records it reaches, and a user whom its `ViewAny` denies gets no records, so the placeholder shows. A relationship that isn't a has-many or a belongs-to-many fails the boot.

Child entries read or compute the item's own values but don't load the item's relationships:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the orders entry's items show their own columns alone, but its customer__name entry reads their customer relationship: show a column of the item
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewRelationshipRepeatableEntry)

## Stored JSON items [#repeatableentrynew]

Bind a stored JSON list whose item type is a struct with JSON names. Only declared child entry values travel to the browser; the item's other fields are not sent.

::include[../../../go/examples/shop/models/customer.go#infolists/repeatable-entry/3]{meta='title="models/customer.go"'}

The customer's `Addresses` field is a `*db.JSON[[]Address]`, which `entries.NewRepeatableEntry` repeats:

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses.go#infolists/repeatable-entry/4]{meta='title="admin/customers.go"'}

A column that holds no list fails the boot, with the type to use:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the email entry repeats a list of items, which its column, of type string, doesn't hold: use a db.JSON[[]models.Address]
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewRepeatableEntry)

## Layout

### Schema

Pass a function that returns the child entries and layouts to `Schema`. It takes a pointer to the item, so its entries bind to the JSON item or the related model. An entry that reads the item's relationships, or a lazy section, fails the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Schema)

### Item columns [#columns]

Set the grid column count inside each repeated item. Pass a number to fit the item's entries to its available width.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Columns)

### Item grid [#grid]

Set the number of repeated items beside each other with `Grid`. This differs from `Columns`, which arranges entries within one item.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Grid)

### Table presentation [#table]

Call `Table` with one `entries.NewTableColumn` per component of the schema. A column's options include `HiddenHeaderLabel`, `WrapHeader`, `Alignment` and `Width`. A count that differs from the schema's fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its infolist: the infolist's component 1: the orders entry's table has 1 columns for 2 components: give it a column for each component of its Schema
```

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.Table)

### Container opt-out [#without_container]

Call `WithoutContainer()` to remove the surface and border around repeated items. Their entries and loading behavior remain the same.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/addresses_without_container.go#infolists/repeatable-entry/7]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.WithoutContainer)

## Item limit

The processing cap protects the response from large collections. Its default is 1,000 items, `entries.MaxItemsForProcessing`; exceeding it returns `413` before entry states are assembled. This is a rejection rather than pagination. Use a relation manager when the collection can grow without a bound.

```text
The orders entry processes at most 1000 items.
```

### Processing limit [#max_items_for_processing]

Set `MaxItemsForProcessing` to bound conversion into entry state. Exceeding it returns `413` before states are built; it does not paginate the collection.

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/admin/orders.go#infolists/repeatable-entry/9]{meta='title="admin/orders.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.MaxItemsForProcessing)

### Processing limit opt-out [#without_max_items_for_processing]

Call `WithoutMaxItemsForProcessing()` to process every item. This removes the protection against an unexpectedly large relationship or JSON list.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/entries#RepeatableEntry.WithoutMaxItemsForProcessing)

## Testing

Each repeated item carries its child entries' states under `values`, beside the `urls` they link to. Compare the item's whole state, so a field that no entry shows is proven absent. `halogentest.ReadInfolist` reads the View page:

::include[../../../go/examples/shop/docs/infolists/repeatable-entry/tests/customer_test.go#infolists/repeatable-entry/10]{meta='title="tests/customer_test.go"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Explanation: [Infolists](index.md)
- Reference: [KeyValueEntry](key-value-entry.md)
