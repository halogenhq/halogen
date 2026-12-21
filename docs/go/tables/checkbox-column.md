---
title: CheckboxColumn
description: Edit a boolean in a table checkbox and control which rows accept changes.
type: reference
related:
  - tables/toggle-column
  - forms/validation
  - concepts/type-safety
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: CheckboxColumn
---

`CheckboxColumn` saves a boolean on the record when a user checks or clears the box in its row.

## Usage

Bind the checkbox and the form field to `Featured`. Checking the box puts the product on the home page. The box changes that product alone, independently of any row selection for bulk actions.

::include[../../../go/examples/shop/docs/tables/checkbox-column/admin/products.go#tables/checkbox-column/1]{meta='title="admin/products.go"'}

**Binds to:** a non-null `bool` field. Pass the address of the field on the product probe.

**Checked at boot:** the field must be boolean and the edit form must write its column. Omitting `Featured` from the form gives this error.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's featured column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Changes the check after the save succeeds. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Product) bool` | Prevents changes for the rows you choose. |
| [Sorting](#sortable) | `Sortable` | None | Offers the boolean in the sort controls. |

Use the shared [column options](https://pkg.go.dev/halogenhq.dev/halogen/table#CheckboxColumn) to set the heading, width and visibility. The heading supplies the checkbox's accessible name.

## Writing

### Save before display [#without_optimistic]

The checkbox normally shows the user's choice while the request runs and restores the saved value on failure. With [WithoutOptimistic](https://pkg.go.dev/halogenhq.dev/halogen/table#CheckboxColumn.WithoutOptimistic), the check stays in place until the server accepts the change.

::include[../../../go/examples/shop/docs/tables/checkbox-column/admin/products.go#tables/checkbox-column/3]{meta='title="admin/products.go"'}

Both modes check the resource's `Update` ability and the [form field's validation](../../forms/validation.md).

### Disabled cells [#disabled_with]

Use [DisabledFunc](https://pkg.go.dev/halogenhq.dev/halogen/table#CheckboxColumn.DisabledFunc) when a product's status determines whether the user can change the box. The function receives the record. Returning true disables the control without changing its value.

::include[../../../go/examples/shop/docs/tables/checkbox-column/admin/products.go#tables/checkbox-column/4]{meta='title="admin/products.go"'}

The server runs the function when it loads the row and when it handles the write. If the product is a draft at the time of the request, the cell returns `403`.

## Sorting

### Sorting [#sortable]

[Sortable](https://pkg.go.dev/halogenhq.dev/halogen/table#CheckboxColumn.Sortable) adds the stored boolean to the available sorts. Choose **Featured** in the header or the **Sort by** menu. Sorting changes the order of the rows and leaves the boxes untouched.

## Testing

Send the same cell request as a member of staff. Shop allows staff to list products and reserves changes for admins. Check the response and read the product again to verify that the flag stayed clear.

::include[../../../go/examples/shop/docs/tables/checkbox-column/tests/products_test.go#tables/checkbox-column/5]{meta='title="tests/products_test.go"'}

## See also

- Reference: [ToggleColumn](toggle-column.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Testing: [Test forms](../testing/forms.md)
