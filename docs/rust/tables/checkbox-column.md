---
title: CheckboxColumn
description: Edit a boolean record value through a table checkbox and the matching form field.
type: reference
related:
  - tables/editable-cells
  - tables/toggle-column
  - forms/checkbox
  - testing/tables
prerequisites:
  - tables
filament: CheckboxColumn
---

`CheckboxColumn` lets users change a boolean in a row by checking or clearing a box.

## Usage

In `ProductResource`, bind both `halogen::form::Checkbox` and `halogen::table::CheckboxColumn` to `Product::featured`. The table shows **Featured** beside the searchable product name. Changing the box saves through the form field.

::include[../../../rust/examples/shop/docs/tables-columns/src/checkbox_column.rs#tables/checkbox-column/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a Featured column of checkboxes, the first one checked."'}

**Binds to:** a non-null `bool`.

**Compiles only on:** columns that satisfy `Boolean`. At boot, Halogen also checks that the Edit form can write the matching field. Removing the field produces this error.

```text
ProductResource's CheckboxColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Save before display](#without_optimistic) | `without_optimistic` | None | Waits for confirmation before changing the check mark. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Locks selected rows against edits. |
| [Sorting](#sortable) | `sortable` | None | Enables sorting by the stored flag. |

Use [Column basics](column-basics.md) for the header and layout options.

## Writing

### Save before display [#without_optimistic]

The box normally reflects the pending edit. A failed request restores the saved check mark. To keep the saved state visible throughout the request, replace the featured column in `table.columns` with this one.

::include[../../../rust/examples/shop/docs/tables-columns/src/checkbox_column.rs#tables/checkbox-column/3]

`without_optimistic()` keeps the same field validation and record update policy.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Import `ProductStatus` alongside `Product`. This `disabled_with` closure receives a `&Product` and locks the checkbox on drafts. It leaves the stored value visible.

::include[../../../rust/examples/shop/docs/tables-columns/src/checkbox_column.rs#tables/checkbox-column/4]

Halogen repeats the check on the record inside the transaction. Attempting to change a disabled cell returns `403`. See [read-only cells](editable-cells.md#where-cells-stay-read-only) for other restrictions.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.disabled_with)

## Sorting

### Sorting [#sortable]

Call `CheckboxColumn::sortable` to order by the stored flag through the header or **Sort by**. [Sort a table](sort.md) explains how to break ties with another column.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.CheckboxColumn.html#method.sortable)

## Testing

With the checkbox on the registered `ProductResource`, send `update_column` as staff using the product slug. The test expects `403` and then reads the product by ID to check that it remains unfeatured.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/checkbox_column.rs#tables/checkbox-column/5]{meta='title="tests/products.rs"'}

Also [test an allowed write](../testing/tables.md) and a stale row version.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
