---
title: Edit records in the table
description: Edit individual record values from table cells under the form rules, record policy and version check.
type: how-to
related:
  - tables/toggle-column
  - tables/select-column
  - tables/text-input-column
  - resources/lifecycle-hooks
  - testing/tables
prerequisites:
  - concepts/writes
filament: Editable columns
---

Let catalog admins change stock, select a status and feature a product without opening its Edit page. Start with a [resource table](index.md) and a form that can write those values.

## Add editable columns

In `ProductResource`, pair each editable column with a field on the same model column. The stock field sets the minimum at zero. The table gives its input an `8rem` width and repeats the **units** suffix. Both status controls use the enum's options.

::include[../../../rust/examples/shop/docs/tables/src/editable_cells.rs#tables/editable-cells/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a stock input followed by units, a status select on Active, and a Featured switch with an amber star when on."'}

A select saves on selection. A switch or [checkbox](checkbox-column.md) saves on change. A text input saves a changed value on blur or `Enter`. Press `Escape` to restore the loaded value. Clear a nullable input to write `null`.

## What guards a cell's write

The cell sends `PATCH /admin/products/{product}/columns/{column}`. Halogen checks the record's update policy, the column's disabled state and the matching field's access and validation rules. The write also checks the loaded version and runs the resource's write hooks and events.

Nested resources reject editable columns. A missing field or one excluded from Edit writes fails the boot check. For example, removing the featured toggle from the form gives this error.

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## What the user sees

By default, the control shows the pending value. After a save, a toast confirms the write and the list reloads its rows and versions. A validation error restores the value and appears below the control. Invalid or disabled choices fail validation. A stale version prompts a refresh and reports the conflict. A policy denial returns `403`.

On an [infinite list](pagination.md#scroll-without-a-pager), the redirect identifies the saved record with `row`. The list refreshes that row in place and keeps its URL and loaded pages. The row lookup bypasses the tab, filters and search. An order that leaves the active tab stays visible until the next visit.

To show the saved status until the server accepts a change, replace the status column in `table.columns` with this declaration.

::include[../../../rust/examples/shop/docs/tables/src/editable_cells.rs#tables/editable-cells/3]

Cell writes wait for in-flight requests. Their toasts offer no undo. Use an undoable action if users need to reverse the operation.

## Where cells stay read-only

A control takes its accessible name from the column header. Using it leaves row navigation, selection and expansion alone. The control stays disabled in table widgets, relation managers and read-only tables, and for users who can't update the record.

For an orders table, disable status changes once `shipped_at` has a value. `SelectColumn::disabled_with` receives each `&Order` when Halogen reads the list.

::include[../../../rust/examples/shop/docs/tables/src/editable_cells.rs#tables/editable-cells/4]

The control still shows the saved status. Inside the write transaction Halogen checks the closure again. A disabled cell returns `403` and leaves the record unchanged.

## Test a cell's write

The test imports `ProductResource` from `app::admin::resources`. It creates a staff user, addresses the product by slug and checks that an attempt to feature it returns `403`.

::include[../../../rust/examples/shop/docs/tables/tests/samples/editable_cells.rs#tables/editable-cells/5]{meta='title="tests/products.rs"'}

Also test an allowed edit and read the saved value back. For invalid and stale requests, check that the stored value survives. [Test tables](../testing/tables.md) covers the version argument.

## See also

- Reference: [ToggleColumn](toggle-column.md)
- How-to: [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
