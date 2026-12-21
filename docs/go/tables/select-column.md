---
title: SelectColumn
description: Edit one value per row with a list of choices, labelled constants or records from a related resource.
type: reference
related:
  - tables/editable-cells
  - forms/relationship-select
  - tables/text-column
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: SelectColumn
---

`SelectColumn` saves a choice on the record when the user picks an option in its row, from fixed options or from the records of a related resource.

## Usage

The orders resource's form offers the order statuses as toggle buttons, and its list as a `10rem` select. Both write the status, so staff move an order from **Pending** to **Processing** without opening it. `models.OrderStatuses` gives both controls the same choices.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/1]{meta='title="admin/orders.go"'}

**Binds to:** a text or integer field, named types included. A pointer field holds a nullable value, which lets the user clear the choice. A [relationship](#selectcolumnrelationship) column holds a foreign key.

**Checked at boot:** the field's type, the choices and the edit form's field. A `bool` or a float fails the boot, which points to a `ToggleColumn` or a [`TextInputColumn`](text-input-column.md). A cell writes through the edit form's field of the same column, with its rules, policy and hooks, and a form without that field fails the boot:

```text
its table's status column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `Options` | `...form.SelectOption` | Adds values and labels, in display order. |
| [Enum choices](#enum_options) | `EnumOptions` | Values that implement `form.Labeled` | Reads the labels from the values. |
| [Related records](#selectcolumnrelationship) | `Relationship` | A relationship's pointer and a title column | Loads the choices from a related resource. |
| [Disabled choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Shows some choices that no one can pick. |
| [Choice search](#searchable_options) | `SearchableOptions` | None | Filters the choices as the user types. |
| [Empty value text](#placeholder) | `Placeholder` | Words or an `i18n.Label` | Labels the empty choice. |
| [Clearing opt-out](#without_selectable_placeholder) | `WithoutSelectablePlaceholder` | None | Removes the empty choice. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Waits for a successful save. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*M) bool` | Locks the cells of some records. |
| [Sorting](#sortable) | `Sortable` | None | Sorts by the stored value. |
| [Search](#searchable) | `Searchable` | None | Adds the stored value to the table's search. |

`M` is the resource's model. The [column's shared setters](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn) set its label, width and visibility, and [Edit records in the table](editable-cells.md) covers what every editable column shares.

## The options

### Choices [#options-1]

[`Options`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Options) takes options from `form.Option(value, label)`, in display order, after those of an earlier call. A label is words or an `i18n.Label`, which each request reads in its own language. The warehouse calls a stage **Packing** while the order stores `processing`.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/4]{meta='title="admin/orders.go"'}

A repeated value fails the boot. A write of a value that isn't an enabled choice answers `422` with **The selected status is invalid.**

```text
the status select column has two options with the value "pending": keep one
```

### Enum choices [#enum_options]

[`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.EnumOptions) takes the constants in display order, each with a `Label` method that returns words or an `i18n.Label`. In the usage sample, `models.OrderStatuses...` supplies both controls. A fixed select without choices fails the boot:

```text
the status select column offers no options: set them with Options or EnumOptions
```

### Disabled choices [#disabled_options_with]

[`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledOptionsFunc) receives each choice's value as text. Returning `true` for `shipped` keeps **Shipped** in view and leaves the change to the action that records the dispatch time. The server refuses a disabled value too.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/5]{meta='title="admin/orders.go"'}

A relationship's choices come from a query, so a relationship with fixed choices or disabled ones fails the boot:

```text
the category_id column chooses related records: remove Options, EnumOptions and DisabledOptionsFunc
```

Narrow the related records that a write may choose with the form field's [query](../../forms/relationship-select.md#limit-the-choices).

## Related records [#selectcolumnrelationship]

[`Relationship`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Relationship) takes the address of the relationship's field, here the product's category, and the related model's text column that labels each choice, `"name"`. The select's field is the `belongs_to` relationship's foreign key, which refers to the category's primary key. The categories need a resource on the same panel.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/7]{meta='title="admin/products.go"'}

One query reads the titles of every category key on the page, and the closed select shows the category's name. A `null` key shows the [placeholder](#placeholder). A failed write restores the earlier label, and a reload refreshes the names. A CSV export writes the stored key.

The open select asks `GET /admin/products/columns/category_id/options`. It loads 50 categories at a time within the related resource's scope, ordered by title, then by key, and fetches the next page as the user reaches the end. The request answers `403` unless the user may `ViewAny` both resources and edit the column.

The edit form's field of the same column checks the chosen record, as an edit does. Bind it to the same field and related model, with [`Select.Relationship`](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Relationship) or a [tree select](../../forms/relationship-select.md#tree-selects). A mismatch fails the boot with the error under [Usage](#usage).

## Choosing

### Choice search [#searchable_options]

[`SearchableOptions`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.SearchableOptions) adds a search input to the open select. It filters fixed choices in the browser, and searches a relationship's titles on the server. Typing in it leaves the table's search as it is.

### Empty value text [#placeholder]

[`Placeholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Placeholder) labels the empty choice in place of a dash, in words or as a label of your [catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog). Choosing it clears a nullable field.

### Clearing opt-out [#without_selectable_placeholder]

[`WithoutSelectablePlaceholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutSelectablePlaceholder) removes the empty choice, and the server refuses `null` even for a nullable field. The rule holds for fixed and related choices alike.

## Writing

### Save before display [#without_optimistic]

The cell shows the chosen value at once, and restores the saved one when the write fails. [`WithoutOptimistic`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.WithoutOptimistic) keeps the saved choice in view until the request succeeds. Both go through the [form's checks](editable-cells.md#what-guards-a-cells-write).

### Disabled cells [#disabled_with]

[`DisabledFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.DisabledFunc) receives the record and locks its cell. Here the status stays as it is once the parcel leaves the warehouse. A cell that the user can't change shows its choice's label as text, in place of a select.

::include[../../../go/examples/shop/docs/tables/select-column/admin/orders.go#tables/select-column/9]{meta='title="admin/orders.go"'}

The function runs over each row that the list reads and again over the record that a write reaches, so a write to a disabled cell answers `403`. [Read-only cells](editable-cells.md#where-cells-stay-read-only) lists the other cases.

## Sorting and search

### Sorting [#sortable]

[`Sortable`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Sortable) offers the column in its header and in **Sort by**. A sort compares the stored value, a relationship's key included, so relabelling a choice leaves the order as it is. [Sort a table](sort.md) covers the default order and several levels.

### Search [#searchable]

[`Searchable`](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectColumn.Searchable) adds the stored value to the [table's search](search.md). To find a choice by name in the open select, use [choice search](#searchable_options).

## Testing

`halogentest.UpdateColumn` sends a valid choice, then one that isn't, and the test reads the record back to check which value stayed. Shop's `withStatusColumn` test option installs the sample's form and table, and a resource that already has them leaves it out.

::include[../../../go/examples/shop/docs/tables/select-column/tests/orders_test.go#tables/select-column/10]{meta='title="tests/orders_test.go"'}

Check a denied write and a stale one too. For a relationship, check the chosen record's label in the list with `AssertCellLabel` of `halogentest.ReadList`, then ask the options endpoint with `?search=Coffee` for the choices that the user gets. [Test tables](../testing/tables.md) covers the other helpers.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Select parents and related records from a tree](../../forms/relationship-select.md#tree-selects)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
