---
title: Edit records in the table
description: Let users change a value in the list and apply the same policy and validation as the Edit page.
type: how-to
related:
  - tables/toggle-column
  - tables/select-column
  - tables/text-input-column
  - testing/tables
prerequisites:
  - concepts/writes
filament: Editable columns
---

A catalog admin can correct a stock count, publish a product and feature it on the home page without leaving the list. Start with a [resource](../../resources/index.md) that allows updates.

## Add editable columns

Pass `ProductForm` to the resource's `Form` and `ProductsTable` to its `Table`. Point each editable column at the same model field as the form control that saves it.

::include[../../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/1]{meta='title="admin/products.go"'}

Use a [switch](toggle-column.md) or [checkbox](checkbox-column.md) for a boolean. Both save on change. A [select](select-column.md) saves when the user picks an option. A text input saves a changed value on Enter or when focus leaves the input. Escape restores the loaded value. Clearing a nullable input sends `null`.

## What guards a cell's write

The stock cell sends `PATCH /admin/products/{record}/columns/stock`. Halogen looks up the product in the resource's scope and checks its update policy. The form's [field access](../../users-and-access/authorization.md#field-authorization), validation rules and [save hooks](../concepts/writes.md) still apply. A versioned record also has to match the version the list loaded.

If the form doesn't write `featured` on Edit, registration reports the following problem.

```text
its table's featured column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

Add a writable field or show the value in a display column.

## What the user sees

The cell shows the pending value while the save runs. Success brings a saved toast and a reload with fresh versions. A validation error restores the saved value and appears beneath the control. A version conflict leaves the record untouched and refreshes the row with a warning.

On a list that [scrolls without a pager](pagination.md#scroll-without-a-pager), the redirect supplies the route key in `row`. The partial reload fetches that one record in scope, ignoring the list's search and filters. The browser keeps the other pages and the list URL. A product that left the open tab can stay in place until the next visit.

Use `WithoutOptimistic` to wait for the save before showing a choice.

::include[../../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/3]{meta='title="admin/products.go"'}

A cell waits for an outstanding request. Its toast has no Undo action.

## Where cells stay read-only

The column header names the control. Using it doesn't follow a row link, select the row or expand it. A user without update access can't save a cell.

Use `DisabledFunc` to protect particular rows. In the orders table, lock the status once the parcel leaves the warehouse.

::include[../../../go/examples/shop/docs/tables/editable-cells/admin/products.go#tables/editable-cells/4]{meta='title="admin/orders.go"'}

Halogen checks the function when it builds the row and again when it receives a write. A disabled cell shows the saved value and refuses a direct change with `403`. A column the user's table doesn't edit returns `404`.

## Test a cell's write

Pass the record URL, column name and proposed value to `halogentest.UpdateColumn`. The last argument is `nil` for an unversioned record. For a versioned one, pass `halogentest.TableRecordVersion(t, page, key)` from the list the user saw.

::include[../../../go/examples/shop/docs/tables/editable-cells/tests/products_test.go#tables/editable-cells/5]{meta='title="tests/products_test.go"'}

Read the stored value after invalid and stale submissions too. A response status alone can't tell you what the database holds.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Test authorization](../testing/authorization.md)
- Testing: [Test forms](../testing/forms.md)
