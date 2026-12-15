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

`SelectColumn` lets users save a choice in a row, using fixed options or records from a related resource.

## Usage

In `OrderResource`, the form uses `ToggleButtons` and the table uses a `10rem` select. Both write `Order::status`. Import `HasOptions` for `OrderStatus::options()` on the form. The column gets the same choices through `enum_options()`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders with a status select in each row, on Shipped, Processing and Pending."'}

**Binds to:** selectable text, numbers, enums and nullable equivalents. A relationship stores a foreign key.

**Compiles only on:** `FormValue` types. Enum choices require `HasOptions`. A relationship key must hold the related model's key type.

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

The Edit form must write the same field. Omitting the status field fails boot.

```text
OrderResource's SelectColumn `status` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Choices](#options-1) | `options` | `(value, label)` pairs | Lists values and display labels. |
| [Enum choices](#enum_options) | `enum_options` | None | Uses the enum's declared choices. |
| [Related records](#selectcolumnrelationship) | `SelectColumn::relationship` | a foreign key and a title column | Loads records for a foreign key. |
| [Disabled choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Blocks individual values. |
| [Choice search](#searchable_options) | `searchable_options` | None | Filters the cell's options as users type. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Describes an empty selection. |
| [Clearing opt-out](#without_selectable_placeholder) | `without_selectable_placeholder` | None | Prevents clearing a selection. |
| [Save before display](#without_optimistic) | `without_optimistic` | None | Waits for a successful save. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Order) -> bool` | Locks a row's entire select. |
| [Sorting](#sortable) | `sortable` | None | Orders rows by stored value. |
| [Search](#searchable) | `searchable` | None | Includes stored text in table search. |

For width and labels, see [Column basics](column-basics.md).

## The options

### Choices [#options-1]

In the orders column tuple, use `SelectColumn::options` to offer three statuses with workflow labels. Users see **Packing** for `OrderStatus::Processing`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/4]{meta='preview="A Status column of selects with the sample’s own labels: On its way, Packing and Waiting for payment."'}

Pass pairs in display order. Use text or numeric keys that decode as the column type. Duplicate values panic during construction. A write must name an enabled option.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.options)

### Enum choices [#enum_options]

Call `enum_options()` to include all variants in declaration order. The enum's `HasOptions` implementation supplies each label.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.enum_options)

### Disabled choices [#disabled_options_with]

Keep **Shipped** visible but reserve that transition for the shipping action, which records the shipment time. `disabled_options_with` receives the serialized value as `&str`. The server also rejects the disabled value.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/5]

Related options come from a query. Applying this closure to a relationship panics while building the table.

```text
the `category_id` select column chooses related records, so it can't disable some
```

Restrict which related keys the form accepts with [`query_with`](../forms/relationship-select.md#query_with).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_options_with)

## Related records [#selectcolumnrelationship]

To edit a product's category, import `Product` and `Category` from `crate::models`. Add this entry to the products column tuple. `SelectColumn::relationship` takes `Product::category_id` and the title `Category::name`.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/7]{meta='title="src/admin/resources/products.rs"'}

The cell shows the chosen name before opening. One query reads the titles for the page. A null key shows the [placeholder](#placeholder). The cell remembers titles so a failed save can restore the earlier label. A reload refreshes them.

Opening the select requests `GET {panel}/{resource}/columns/{column}/options`. The related resource's scope limits the results. Its `view_any` ability must allow the user or the request returns `403`. The cell loads 50 records at a time, ordered by title and key. Reaching the end fetches the next page.

Use `Select::relationship` on the same form column to validate the key. A mismatch fails boot.

```text
ProductResource's SelectColumn `category_id` chooses a related record, so the form's field of its name must be a `Select::relationship` over the same column
```

A CSV export uses the stored key.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.relationship)

## Choosing

### Choice search [#searchable_options]

`searchable_options()` filters fixed choices in the cell. For related records it searches the title on the server. The list's own search stays unchanged.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable_options)

### Empty value text [#placeholder]

Set `placeholder` to describe an empty choice, in words or by a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog). Selecting it clears a nullable value when the column allows clearing.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.placeholder)

### Clearing opt-out [#without_selectable_placeholder]

`without_selectable_placeholder()` removes the empty choice and rejects a `null` write even for a nullable column. The rule covers fixed and related options.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_selectable_placeholder)

## Writing

### Save before display [#without_optimistic]

By default, the select shows the pending choice and restores the saved one on failure. Use `without_optimistic()` to wait for confirmation. The field's rules and update policy apply in both modes.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Use `disabled_with` to lock every choice for a particular record. This orders column displays the saved status but disables the select once `shipped_at` has a value.

::include[../../../rust/examples/shop/docs/tables-columns/src/select_column.rs#tables/select-column/9]

Halogen checks the record again during the write. A disabled cell returns `403`. See [read-only cells](editable-cells.md#where-cells-stay-read-only).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

`sortable()` adds the stored value to the header and **Sort by**. [Sort a table](sort.md) covers the ordering of related titles.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.sortable)

### Search [#searchable]

`searchable()` adds stored `String` or `Option<String>` values to the [table search](search.md). To narrow the options inside the control, use [choice search](#searchable_options).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectColumn.html#method.searchable)

## Testing

Register the orders table with the editable status column. The staff request sends `OrderStatus::Processing` to `update_column` using the order number. It follows the redirect, checks **Order saved** and reads the status back. Sending `"lost"` should fail validation on `status`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/select_column.rs#tables/select-column/10]{meta='title="tests/orders.rs"'}

For a relationship, request `column_options` and include `search` to check title matches. [Test tables](../testing/tables.md) also covers version checks.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Relationship selects](../forms/relationship-select.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
