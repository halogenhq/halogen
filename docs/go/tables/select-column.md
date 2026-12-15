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

Give the list and the Edit form the same order statuses. Staff can move an order from Pending to Processing without opening it.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/1]{meta='title="admin/orders.go"'}

**Binds to:** a text or integer field. Named types work too. Use a pointer for a nullable value.

**Checked at boot:** the Edit form must write the selected column. Leaving `Status` out of the form gives the following error.

```text
its table's status column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `Options` | `...schema.SelectOption` | Sets values and labels in display order. |
| [Enum choices](#enum_options) | `EnumOptions` | Values implementing `form.Labeled` | Reads labels from the values. |
| [Disabled choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(string) bool` | Marks some choices unavailable. |
| [Related records](#selectcolumnrelationship) | `Relationship` | Relationship pointer and title column | Loads records from a resource. |
| [Choice search](#searchable_options) | `SearchableOptions` | None | Filters choices as the user types. |
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Labels the empty choice. |
| [Clearing opt-out](#without_selectable_placeholder) | `WithoutSelectablePlaceholder` | None | Prevents clearing. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Waits for a successful save. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Order) bool` for orders | Locks particular rows. |
| [Sorting](#sortable) | `Sortable` | None | Sorts by stored value. |
| [Search](#searchable) | `Searchable` | None | Includes a text field in table search. |

Use the [shared column settings](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn) for the heading, width and visibility.

## The options

### Choices [#options-1]

Pass `form.Option(value, label)` pairs to [Options](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Options). The warehouse can call a stage Packing while the order still stores `processing`.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/4]{meta='title="admin/orders.go"'}

Choose distinct values that the field can read. The server rejects unknown values on write. Duplicates fail at boot.

```text
the status select column has two options with the value "pending": keep one
```

### Enum choices [#enum_options]

Pass the constants to [EnumOptions](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.EnumOptions) in display order. Each provides `Label() string`. In the order example, `models.OrderStatuses...` supplies both controls. Leaving a fixed select without choices gives this error.

```text
the status select column offers no options: set them with Options or EnumOptions
```

### Disabled choices [#disabled_options_with]

[DisabledOptionsFunc](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledOptionsFunc) receives each fixed value as text. Return true for Shipped to keep it visible while reserving that transition for the action that records the dispatch time. Submitting a disabled value returns `422`.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/5]{meta='title="admin/orders.go"'}

For related choices, constrain the records the form field accepts. Combining a relationship with fixed choices fails at boot.

```text
the category_id column chooses related records: remove Options, EnumOptions and DisabledOptionsFunc
```

## Related records [#selectcolumnrelationship]

Point the select at the product's category ID. Pass the address of the category relationship and its text title column to [Relationship](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Relationship).

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/7]{meta='title="admin/products.go"'}

Register the categories resource on the same panel. The `belongs_to` relationship must use the selected field as its foreign key and reference the category's primary key. Bind the Edit form to the same field and related model with [Select.Relationship](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Relationship) or a [tree select](../forms/tree-selects.md). A mismatch produces the writable-field error under [Usage](#usage).

One query reads the titles for all category keys on the page. The closed select shows the category name. A failed write restores the earlier label, and a reload refreshes the names. CSV exports use the stored key.

The open select requests `GET /admin/products/columns/category_id/options`. Halogen loads 50 categories at a time in the resource's scope, ordered by title and then key. The user needs `ViewAny` on both resources and access to the field.

## Choosing

### Choice search [#searchable_options]

[SearchableOptions](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.SearchableOptions) filters fixed choices in the browser and searches related titles on the server. Typing in the select leaves the table's search unchanged.

### Empty value text [#placeholder]

[Placeholder](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Placeholder) supplies the text shown when the field is empty, in words or as a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog). Choosing that option clears a nullable field if the form accepts the change.

### Clearing opt-out [#without_selectable_placeholder]

[WithoutSelectablePlaceholder](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutSelectablePlaceholder) removes the empty choice. The server then refuses `null` for fixed and related choices alike.

## Writing

### Save before display [#without_optimistic]

By default the cell shows the pending choice and restores the saved one on failure. [WithoutOptimistic](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutOptimistic) keeps the saved choice visible until the request succeeds. Both modes use the [edit form's checks](editable-cells.md#what-guards-a-cells-write).

### Disabled cells [#disabled_with]

[DisabledFunc](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledFunc) receives the record. Here the entire select stays disabled once the parcel leaves the warehouse.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/9]{meta='title="admin/orders.go"'}

Halogen checks the record again on write. A request to change a disabled cell returns `403`.

## Sorting and search

### Sorting [#sortable]

[Sortable](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Sortable) offers the stored value in the column header and **Sort by** menu. Relabelling a choice leaves the sort order unchanged.

### Search [#searchable]

[Searchable](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Searchable) includes the stored text in the table search. Use [choice search](#searchable_options) to find a category by name inside the select.

## Testing

Use `halogentest.UpdateColumn` to send a valid choice and then an invalid one. Read the record back to check which value survived. Shop's `withStatusColumn` test option installs the example form and table. Omit the option when the resource already uses them.

::include[../../../go/examples/shop/docs/tables/select-column/tests/orders_test.go#tables/select-column/10]{meta='title="tests/orders_test.go"'}

Check denied and stale writes too. For a relationship, check the label of the chosen record on the list with `AssertCellLabel` of `halogentest.ReadList`, then request the options endpoint with `?search=Coffee` to verify the choices available to that user.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
