---
title: Relationship and aggregate columns
description: Display related values, relation aggregates and computed values with typed TextColumn constructors.
type: reference
related:
  - tables/text-column
  - tables/icon-column
  - tables/sort
  - tables/search
  - tables/large-tables
prerequisites:
  - tables
filament: TextColumn
---

Relationship and aggregate columns show related data beside each record, with one query per relationship for the page rather than one per record.

## Usage

Point the column at the probe's field of a relationship, and name a column of the related model where the column shows one, in the resource's table function.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/1]{meta='title="admin/orders.go"'}

**Binds to:** a field of the model that Laravel for Go reads as a relationship, `*Customer` tagged `model:"belongs_to"` or `[]OrderItem` tagged `model:"has_many"`, and a column of the related model by its name. An aggregate also needs the model's field that Laravel for Go loads it into, as Shop's order declares for its lines: `` ItemsCount *int64 `json:"items_count,omitzero" model:"count"` `` and `` ItemsSumQuantity *int64 `json:"items_sum_quantity,omitzero" model:"sum=items.quantity"` ``. A computed column binds to a function over the table's model.

**Checked at boot:** the relationship, the related model's column, the aggregate's field and its JSON name, and a sort or a search that the column can't offer. `NewRelationshipTextColumn` takes a pointer to a to-one relationship's field, a `**R`, so the compiler refuses a list of related records. A count with no field to hold it stops the boot with the field to add:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 2: Product has no field for the count of its order_items: add OrderItemsCount *int64 `json:"order_items_count,omitzero" model:"count"`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Relationship values](#textcolumnrelationship) | `NewRelationshipTextColumn` | `**R` relationship and the related column's name | Shows the related value; sorts and searches through a belongs-to relationship. |
| [Related record count](#textcolumncount) | `NewCountTextColumn` | `*R` relationship | Shows a sortable count. |
| [Related record presence](#textcolumnexists) | `NewExistsTextColumn` | `*R` relationship | Shows Yes or No. |
| [Related value sum](#textcolumnsum) | `NewSumTextColumn` | `*R` relationship and a numeric column's name | Shows a total, zero without contributions. |
| [Related value average](#textcolumnavg) | `NewAvgTextColumn` | `*R` relationship and a numeric column's name | Shows a mean, empty without contributions. |
| [Computed values](#textcolumncomputed) | `NewComputedTextColumn` | Name and `func(record *M) any` | Computes each record's value. |

Each returns a `*table.TextColumn`, so the [TextColumn](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) setters apply, such as `Label`, `Money` and `Numeric`.

## Relationship values [#textcolumnrelationship]

`NewRelationshipTextColumn` takes a pointer to the probe's field of a to-one relationship and the name of a column of the related model, and shows that column of each record's related record, or nothing when it relates none. The column is named after both, `customer__name`. `Sortable` and `Searchable` work through a `belongs_to` relationship alone, with the records that relate none last in either direction, and a table that pages by cursor can't sort by it. The list loads the relationship for the whole page in one query.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/orders.go#tables/relationship-columns/2]{meta='title="admin/orders.go"'}

[`NewRelationshipTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipTextColumn)

## Related record count [#textcolumncount]

`NewCountTextColumn` shows how many records the relationship relates to each record, under `{relationship}_count`, which the model holds in its field tagged `model:"count"`. It sorts with no related records as 0, unless the table pages by cursor, which the boot check refuses, and a search can't look in it.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/4]{meta='title="admin/customers.go"'}

[`NewCountTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewCountTextColumn)

## Related record presence [#textcolumnexists]

`NewExistsTextColumn` shows whether the relationship relates any record, as **Yes** or **No** in the user's language, under `{relationship}_exists`, which the model holds in a `*bool` field tagged `model:"exists={relationship}"`. It neither sorts nor searches. `NewExistsIconColumn` shows the same answer as a check or a cross.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/products.go#tables/relationship-columns/5]{meta='title="admin/products.go"'}

[`NewExistsTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewExistsTextColumn)

## Related value sum [#textcolumnsum]

`NewSumTextColumn` adds up a numeric column of the related records, and shows zero when none contributes. Its name is `{relationship}_sum_{column}`, which the model holds in a field tagged `model:"sum={relationship}.{column}"`. Laravel for Go loads a sum into a Go number, so Shop's customers hold the sum of their orders' decimal totals in a `*float64`. The column neither sorts nor searches, and the boot check says so:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 2: the orders_sum_total column aggregates records, which the list neither sorts nor searches by: leave Sortable and Searchable off
```

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/6]{meta='title="admin/customers.go"'}

[`NewSumTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSumTextColumn)

## Related value average [#textcolumnavg]

`NewAvgTextColumn` shows the mean of a numeric column of the related records, and nothing when none has a value. Its name is `{relationship}_avg_{column}`, which the model holds in a `*float64` field tagged `model:"avg={relationship}.{column}"`. It neither sorts nor searches.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/7]{meta='title="admin/customers.go"'}

[`NewAvgTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewAvgTextColumn)

## Computed values [#textcolumncomputed]

`NewComputedTextColumn` takes a name that no other column has and a function over the record, which runs once for each record of the page. `SortableBy` sorts by the model's columns that it names, in turn, and `SearchableBy` makes the search look in the columns it names; each takes pointers to fields of the probe, of any type. `Sortable` or `Searchable` without them stops the boot. A function over another model than the table's stops it too, and a value that doesn't encode as JSON shows nothing.

::include[../../../go/examples/shop/docs/tables/relationship-columns/admin/customers.go#tables/relationship-columns/8]{meta='title="admin/customers.go"'}

[`NewComputedTextColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewComputedTextColumn)

## Testing

Read a record's value under its column's name, such as `items_count`, with webtest's `AssertProp` on the list's `records` prop. `halogentest.AssertTableColumnExists` checks that the table holds a column by its name, and `?sort=customer__name` or `?sort=-orders_count` sorts the list by a relationship's or a count's column.

::include[../../../go/examples/shop/docs/tables/relationship-columns/tests/orders_test.go#tables/relationship-columns/9]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Add tabs to a list](tabs.md)
- Reference: [DateFilter](date-filter.md)
- Reference: [QueryFilter](query-filter.md)
- Reference: [TernaryFilter](ternary-filter.md)
