---
title: SelectColumn
description: Edit one value per row with a list of choices, labelled constants or records from a related resource.
type: reference
related:
  - tables/editable-cells
  - forms/tree-selects
  - tables/text-column
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: SelectColumn
---

`SelectColumn` saves a choice on the record when the user picks an option in its row.

## Usage

Give the list and the edit form the same order statuses, and staff move an order from **Pending** to **Processing** without opening it.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/1]{meta='title="admin/orders.go"'}

**Binds to:** a text or integer field, named types included. A pointer field holds a nullable value. A `bool` or a float fails the boot, which points to a `ToggleColumn` or a [`TextInputColumn`](text-input-column.md).

**Checked at boot:** the edit form writes the selected column. Leaving `Status` out of the form fails the boot:

```text
its table's status column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `Options` | `...schema.SelectOption` | Sets the values and labels, in display order. |
| [Enum choices](#enum_options) | `EnumOptions` | Values that implement `form.Labeled` | Reads the labels from the values. |
| [Disabled choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(string) bool` | Marks some choices unavailable. |
| [Related records](#selectcolumnrelationship) | `Relationship` | A relationship's pointer and a title column | Loads the choices from a resource. |
| [Choice search](#searchable_options) | `SearchableOptions` | None | Filters the choices as the user types. |
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Labels the empty choice. |
| [Clearing opt-out](#without_selectable_placeholder) | `WithoutSelectablePlaceholder` | None | Removes the empty choice. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Waits for a successful save. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Order) bool` for orders | Locks some rows. |
| [Sorting](#sortable) | `Sortable` | None | Sorts by the stored value. |
| [Search](#searchable) | `Searchable` | None | Adds the stored value to the table's search. |

The [column's shared setters](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn) set its heading, width and visibility.

## The options

### Choices [#options-1]

[`Options`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Options) takes `form.Option(value, label)` pairs. The warehouse calls a stage **Packing** while the order stores `processing`.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/4]{meta='title="admin/orders.go"'}

Give each choice a distinct value that the field can hold. The server refuses a value that isn't a choice, and a repeated value fails the boot:

```text
the status select column has two options with the value "pending": keep one
```

### Enum choices [#enum_options]

[`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.EnumOptions) takes the constants in display order, each with a `Label` method that returns words or an `i18n.Label`, which each request reads in its own language. In the orders' sample, `models.OrderStatuses...` supplies both controls. A fixed select without choices fails the boot:

```text
the status select column offers no options: set them with Options or EnumOptions
```

### Disabled choices [#disabled_options_with]

[`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledOptionsFunc) receives each fixed value as text. Returning `true` for **Shipped** keeps it in view and leaves the change to the action that records the dispatch time. A disabled value sent anyway answers `422`.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/5]{meta='title="admin/orders.go"'}

For related choices, constrain the records that the form's field accepts. A relationship with fixed choices fails the boot:

```text
the category_id column chooses related records: remove Options, EnumOptions and DisabledOptionsFunc
```

## Related records [#selectcolumnrelationship]

Point the select at the product's category key, and pass the address of the category relationship and its text title column to [`Relationship`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Relationship).

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/7]{meta='title="admin/products.go"'}

Register the categories' resource on the same panel. The `belongs_to` relationship uses the selected field as its foreign key and refers to the category's primary key. Bind the edit form to the same field and related model, with [`Select.Relationship`](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Relationship) or a [tree select](../forms/tree-selects.md). A mismatch fails the boot with the error under [Usage](#usage).

One query reads the titles of every category key on the page, and the closed select shows the category's name. A failed write restores the earlier label, and a reload refreshes the names. A CSV export writes the stored key.

The open select asks `GET /admin/products/columns/category_id/options`. It loads 50 categories at a time in the resource's scope, ordered by title, then by key. The user needs `ViewAny` on both resources and access to the field.

## Choosing

### Choice search [#searchable_options]

[`SearchableOptions`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.SearchableOptions) filters fixed choices in the browser, and searches related titles on the server. Typing in the select leaves the table's search as it is.

### Empty value text [#placeholder]

[`Placeholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Placeholder) gives the text of the empty choice, in words or as a label of your [catalog](../panels/languages.md#label-your-own-fields-from-a-catalog). Choosing it clears a nullable field when the form accepts the change.

### Clearing opt-out [#without_selectable_placeholder]

[`WithoutSelectablePlaceholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutSelectablePlaceholder) removes the empty choice, and the server refuses `null` for fixed and related choices alike.

## Writing

### Save before display [#without_optimistic]

The cell shows the new choice at once, and restores the saved one when the write fails. [`WithoutOptimistic`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutOptimistic) keeps the saved choice in view until the request succeeds. Both go through the [edit form's checks](editable-cells.md#what-guards-a-cells-write).

### Disabled cells [#disabled_with]

[`DisabledFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledFunc) receives the record. Here the select stays disabled once the parcel leaves the warehouse.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/9]{meta='title="admin/orders.go"'}

The server checks the record again on the write, and a request to change a disabled cell answers `403`. [Read-only cells](editable-cells.md#where-cells-stay-read-only) lists the other cases.

## Sorting and search

### Sorting [#sortable]

[`Sortable`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Sortable) offers the stored value in the column's header and in **Sort by**. Relabelling a choice leaves the order as it is. [Sort a table](sort.md) covers the sort's levels.

### Search [#searchable]

[`Searchable`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Searchable) adds the stored value to the [table's search](search.md). To find a category by name in the select, use [choice search](#searchable_options).

## Testing

`halogentest.UpdateColumn` sends a valid choice, then one that isn't. Read the record back to check which value stayed. Shop's `withStatusColumn` test option installs the sample's form and table, and a resource that already has them leaves it out.

::include[../../../go/examples/shop/docs/tables/select-column/tests/orders_test.go#tables/select-column/10]{meta='title="tests/orders_test.go"'}

Check a denied write and a stale one too. For a relationship, check the chosen record's label in the list with `AssertCellLabel` of `halogentest.ReadList`, then ask the options endpoint with `?search=Coffee` for the choices that the user has. [Test tables](../testing/tables.md) covers the other helpers.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Select parents and related records from a tree](../forms/tree-selects.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
