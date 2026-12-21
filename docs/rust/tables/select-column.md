---
title: SelectColumn
description: Let users change a value in a table row by choosing a fixed option or a related record.
type: reference
related:
  - tables/editable-cells
  - forms/select
  - forms/relationship-select
  - testing/tables
prerequisites:
  - tables
filament: SelectColumn
---

`SelectColumn` lets users choose a fixed option or a related record in a table row and saves the choice immediately.

## Usage

In `OrderResource`, staff can move an order from **Pending** to **Processing** without opening the order. Give the table a `10rem` select and the form a set of `ToggleButtons`. Bind both to `Order::status`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders with a status select in each row, on Shipped, Processing and Pending."'}

`OrderStatus` derives `HasOptions`. The form calls `OrderStatus::options()` and the column calls `SelectColumn::enum_options()`, so staff see the same choices in both places.

**Binds to** a text, number or enum column. An `Option` allows an empty value. A [relationship select](#selectcolumnrelationship) stores a foreign key.

**Compiles only on** a column whose value implements `FormValue`. For `enum_options()`, the enum must implement `HasOptions` and `Serialize`. For a relationship, the foreign key must match the related model's key type.

<details>
<summary><code>enum_options()</code> on a text column</summary>

`enum_options()` needs a column of a type that implements `halogen::HasOptions`. `Product::name` holds a `String`, so pass explicit choices to `options` or bind the select to an enum.

```text
error[E0277]: `String` isn't a column of a type with options
  = help: the trait `HasOptions` is not implemented for `String`
  = note: derive `HasLabel` and `HasOptions` on a unit-only enum, as `#[derive(halogen::HasLabel, halogen::HasOptions)]`
```

</details>

Halogen writes the choice through the Edit form. The field must have the same name as the column and accept writes on Edit. If you omit the field or exclude it from Edit writes, the panel fails to boot.

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option                                              | Method                           | Takes                            | Does                                        |
| --------------------------------------------------- | -------------------------------- | -------------------------------- | ------------------------------------------- |
| [Choices](#options-1)                               | `options`                        | `(value, label)` pairs           | Replaces the choices in display order.      |
| [Enum choices](#enum_options)                       | `enum_options`                   | None                             | Uses the enum's values and labels.          |
| [Related records](#selectcolumnrelationship)        | `SelectColumn::relationship`     | A foreign key and a title column | Lists records from a related resource.      |
| [Disabled choices](#disabled_options_with)          | `disabled_options_with`          | `Fn(&str) -> bool`               | Keeps disabled choices visible.             |
| [Choice search](#searchable_options)                | `searchable_options`             | None                             | Lets users search the open select.          |
| [Empty value text](#placeholder)                    | `placeholder`                    | `impl Into<Label>`               | Labels the empty choice.                    |
| [Clearing opt-out](#without_selectable_placeholder) | `without_selectable_placeholder` | None                             | Prevents clearing a choice.                 |
| [Save before display](#without_optimistic)          | `without_optimistic`             | None                             | Shows a change after it saves.              |
| [Disabled cells](#disabled_with)                    | `disabled_with`                  | `Fn(&M) -> bool`                 | Locks the cell for matching records.        |
| [Sorting](#sortable)                                | `sortable`                       | None                             | Sorts by the stored value.                  |
| [Search](#searchable)                               | `searchable`                     | None                             | Includes the stored text in table searches. |

`M` is the resource's model. See [Column basics](column-basics.md) for labels, widths and visibility and [Edit records in the table](editable-cells.md) for the rules all editable columns share.

## The options

### Choices [#options-1]

Use `SelectColumn::options` to choose the wording and order of the options. Here the warehouse sees **Packing** for `OrderStatus::Processing`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/4]{meta='preview="A Status column of selects with the sample’s own labels: On its way, Packing and Waiting for payment."'}

Pass `(value, label)` pairs in display order. Each call replaces the previous set. A label can be text or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog) that Halogen resolves in the request's locale.

Each value must serialize to a string or number. Halogen converts numbers to text and checks that the column can decode each value. A duplicate or invalid value causes a panic at boot.

The server rejects a write that picks a missing or disabled option. A client that requests JSON for the status change receives `422` with **The selected status is invalid.**

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### Enum choices [#enum_options]

Derive `HasLabel` and `HasOptions` on a unit-only enum. `enum_options()` lists the variants in declaration order and takes each label from `HasLabel`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### Disabled choices [#disabled_options_with]

`disabled_options_with` passes each fixed value to your closure as `&str`. Return `true` for `shipped` to keep **Shipped** visible and prevent staff from choosing it. Staff ship the order through **Mark as shipped**, which also records the shipment time.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/5]

Calling `disabled_options_with` on a relationship select panics at boot.

```text
the `category_id` select column chooses related records, so it can't disable some
```

To restrict which related records a write can choose, set [`query_with`](../../forms/relationship-select.md#limit-the-choices) on the form's relationship select.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_options_with)

## Related records [#selectcolumnrelationship]

Use `SelectColumn::relationship` to show a category name and save its key. Pass the product's foreign key, `Product::category_id`, and `Category::name`, the text column that supplies each title. Register the category resource in the same panel.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/7]{meta='title="src/admin/resources/products.rs"'}

Halogen reads the category names for the page in one query. The closed select shows the name. If the category falls outside the query scope or the user lacks `view_any` on categories, the cell shows the key. On a nullable column, a `null` key shows the [placeholder](#placeholder).

A failed save restores the earlier label. Reloading the list refreshes the names. A CSV export writes the stored key.

Opening the select sends `GET {panel}/{resource}/columns/{column}/options`. The server returns up to 50 categories per page within the category resource's query scope, ordered by title and then by key. Scrolling to the end loads the next page.

The user needs `view_any` on both resources. A denied check, a read-only table or a locked form field returns `403`. If the user's table omits the column, the endpoint returns `404`.

Bind the Edit field to the same foreign key and related model. Both [`Select::relationship`](../../forms/relationship-select.md) and [`Select::tree`](../../forms/relationship-select.md#tree-selects) let the form check the chosen record. Shop uses the tree for product categories. A field with fixed choices fails the boot check.

```text
ProductResource's SelectColumn `category_id` chooses a related record, so the form's field of its name must be a `Select::relationship` over the same column
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.relationship)

## Choosing

### Choice search [#searchable_options]

`searchable_options()` adds a search box inside the select. The browser filters fixed labels. For related records the server searches the title column. Neither changes the table's search.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### Empty value text [#placeholder]

An empty select shows a dash by default. Pass text or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog) to `placeholder` to change it. On a nullable column, choosing the empty option clears the value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### Clearing opt-out [#without_selectable_placeholder]

`without_selectable_placeholder()` removes the empty option. The server rejects `null` even on a nullable column. This applies to fixed choices and related records.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### Save before display [#without_optimistic]

By default the cell shows the choice immediately and restores the saved value if the write fails. Use `without_optimistic()` to keep the saved value on screen until the server accepts the change.

Both modes send `PATCH {panel}/{resource}/{key}/columns/{column}`. The write checks the `update` policy, the field's rules and the record version, and runs the resource's hooks. See [the form's checks](editable-cells.md#what-guards-a-cells-write).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Use `disabled_with` to lock a cell based on its record. Here staff see the status label as plain text once `shipped_at` has a value.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/9]

Halogen runs the closure for each row it reads and again on the record when a write arrives. A write to a disabled cell returns `403`. See [Read-only cells](editable-cells.md#where-cells-stay-read-only) for other reasons a row can show the label alone.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

`sortable()` lets users sort from the column header or **Sort by**. Halogen compares stored values, including foreign keys. Changing a label leaves the order intact. See [Sort a table](sort.md) for default and multilevel sorts.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### Search [#searchable]

Use `searchable()` on a `String` or `Option<String>` column to include its stored text in the [table's search](search.md). To find a label inside the select, enable [choice search](#searchable_options).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

The test runs Shop with the sample's `OrderResource`. Acting as a staff member, the test calls `update_column` with the order number and `OrderStatus::Processing`. It follows the redirect, checks the **Order saved** notification and reads the status back. Sending `"lost"` gives a validation error on `status`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/select_column.rs#tables/select-column/10]{meta='title="tests/orders.rs"'}

Test a denied write and a stale version too. For related records, call `column_options` with a `search` query and check which titles the user receives. [Test tables](../testing/tables.md) covers the request helpers.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Relationship selects](../../forms/relationship-select.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
