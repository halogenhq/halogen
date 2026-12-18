---
title: SelectColumn
description: Edit an option-valued or related-record column with a select in each table row.
type: reference
related:
  - tables/editable-cells
  - forms/select
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectColumn
roadmap: [P26]
---

`SelectColumn` saves a choice on the record when the user picks an option in its row, from fixed options or from the records of a related resource.

## Usage

In `OrderResource`, the form offers the order statuses as `ToggleButtons`, and the list as a `10rem` select. Both write `Order::status`, so staff move an order from **Pending** to **Processing** without opening it. `HasOptions` gives the form `OrderStatus::options()`, and the column takes the same choices through `enum_options()`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders with a status select in each row, on Shipped, Processing and Pending."'}

**Binds to:** a column of text, a number or an enum, or an `Option` of one, which lets the user clear the choice. A [relationship](#selectcolumnrelationship) column holds a foreign key.

**Compiles only on:** a `FormValue` column. `enum_options` takes a type that implements `HasOptions`, and a relationship's foreign key the related model's key type.

<details>
<summary><code>enum_options()</code> on a text column</summary>

```text
error[E0277]: `std::string::String` isn't a column of a type with options
  --> src/admin/resources/products.rs:16:57
   |
16 |         table.columns((SelectColumn::new(Product::name).enum_options(),))
   |                                                         ^^^^^^^^^^^^ `enum_options()` needs a column of a type that implements `halogen::HasOptions`
   |
   = help: the trait `HasOptions` is not implemented for `std::string::String`
   = note: derive `HasLabel` and `HasOptions` on a unit-only enum, as `#[derive(halogen::HasLabel, halogen::HasOptions)]`
```

</details>

A cell writes through the Edit form's field of the same column, with its rules, policy and hooks. A form without that field fails the boot:

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `options` | `(value, label)` pairs | Sets the values and labels, in display order. |
| [Enum choices](#enum_options) | `enum_options` | None | Takes the choices of the column's enum. |
| [Related records](#selectcolumnrelationship) | `SelectColumn::relationship` | A foreign key and a title column | Loads the choices from a related resource. |
| [Disabled choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows some choices that no one can pick. |
| [Choice search](#searchable_options) | `searchable_options` | None | Filters the choices as the user types. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Labels the empty choice. |
| [Clearing opt-out](#without_selectable_placeholder) | `without_selectable_placeholder` | None | Removes the empty choice. |
| [Save before display](#without_optimistic) | `without_optimistic` | None | Waits for a successful save. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&M) -> bool` | Locks the cells of some records. |
| [Sorting](#sortable) | `sortable` | None | Sorts by the stored value. |
| [Search](#searchable) | `searchable` | None | Adds the stored text to the table's search. |

`M` is the resource's model. [Column basics](column-basics.md) covers the label, the width and visibility, and [Edit records in the table](editable-cells.md) what every editable column shares.

## The options

### Choices [#options-1]

`SelectColumn::options` takes `(value, label)` pairs in display order, and a later call replaces them. A value serializes to a string or a number that the column decodes. A label is words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. The warehouse calls a stage **Packing** while the order stores `OrderStatus::Processing`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/4]{meta='preview="A Status column of selects with the sample’s own labels: On its way, Packing and Waiting for payment."'}

A repeated value, or one that the column can't hold, panics, so the panel fails to boot. A write of a value that isn't an enabled choice answers `422` with **The selected status is invalid.**

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### Enum choices [#enum_options]

`enum_options()` offers each variant in declaration order, labelled by the enum's `HasLabel`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### Disabled choices [#disabled_options_with]

`disabled_options_with` receives each choice's value as a `&str`. Returning `true` for `shipped` keeps **Shipped** in view and leaves the change to the action that records the shipment time. The server refuses a disabled value too.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/5]

A relationship's choices come from a query, so the closure panics on one, and the panel fails to boot:

```text
the `category_id` select column chooses related records, so it can't disable some
```

Narrow the related records that a write may choose with the form field's [`query_with`](../forms/relationship-select.md#query_with).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_options_with)

## Related records [#selectcolumnrelationship]

`SelectColumn::relationship` takes the model's foreign key, here `Product::category_id`, and the related model's text column that labels each choice, `Category::name`. The related model needs a resource in the panel.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/7]{meta='title="src/admin/resources/products.rs"'}

One query reads the titles of every category key on the page, and the closed select shows the category's name. A `null` key shows the [placeholder](#placeholder). A failed write restores the earlier label, and a reload refreshes the names. A CSV export writes the stored key.

The open select asks `GET {panel}/{resource}/columns/{column}/options`. It loads 50 categories at a time within the related resource's scope, ordered by title, then by key, and fetches the next page as the user reaches the end. The request answers `403` unless the user may `view_any` both resources and edit the column.

The Edit form's field of the same column checks the chosen record, as an edit does. It must be a [`Select::relationship`](../forms/relationship-select.md) over that column, or the panel fails to boot:

```text
ProductResource's SelectColumn `category_id` chooses a related record, so the form's field of its name must be a `Select::relationship` over the same column
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.relationship)

## Choosing

### Choice search [#searchable_options]

`searchable_options()` adds a search input to the open select. It filters fixed choices in the browser, and searches a relationship's titles on the server. Typing in it leaves the table's search as it is.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### Empty value text [#placeholder]

`placeholder` labels the empty choice in place of a dash, in words or by a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog). Choosing it clears a nullable column.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### Clearing opt-out [#without_selectable_placeholder]

`without_selectable_placeholder()` removes the empty choice, and the server refuses `null` even for a nullable column. The rule holds for fixed and related choices alike.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### Save before display [#without_optimistic]

The cell shows the chosen value at once, and restores the saved one when the write fails. `without_optimistic()` keeps the saved choice in view until the request succeeds. Both go through the [form's checks](editable-cells.md#what-guards-a-cells-write).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

`disabled_with` receives the record and locks its cell. Here the status stays as it is once `shipped_at` has a value. A cell that the user can't change shows its choice's label as text, in place of a select.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/9]

The closure runs over each row that the list reads and again over the record that a write reaches, so a write to a disabled cell answers `403`. [Read-only cells](editable-cells.md#where-cells-stay-read-only) lists the other cases.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

`sortable()` offers the column in its header and in **Sort by**. A sort compares the stored value, a relationship's key included, so relabelling a choice leaves the order as it is. [Sort a table](sort.md) covers the default order and several levels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### Search [#searchable]

`searchable()` adds a `String` or `Option<String>` column's stored value to the [table's search](search.md). To find a choice by name in the open select, use [choice search](#searchable_options).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

The test serves Shop's panel with the sample's `OrderResource` in place of its own. A staff member sends `OrderStatus::Processing` to `update_column` by the order's number, follows the redirect to **Order saved** and reads the status back. A write of `"lost"` fails validation on `status`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/select_column.rs#tables/select-column/10]{meta='title="tests/orders.rs"'}

Check a denied write and a stale one too. For a relationship, request `column_options` with a `search` and check the titles that the user gets. [Test tables](../testing/tables.md) covers the other helpers.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Relationship selects](../forms/relationship-select.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
