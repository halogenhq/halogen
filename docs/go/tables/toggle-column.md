---
title: ToggleColumn
description: Let admins switch a boolean value in a table row using the form's rules and the record's update policy.
type: reference
related:
  - tables/checkbox-column
  - forms/toggle
  - forms/validation
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: ToggleColumn
---

`ToggleColumn` puts a switch in each row and saves the field when the user changes it.

## Usage

Give the products form a [Toggle](../../forms/toggle.md) for `Featured`. Bind the table switch to the same field so an admin can feature a product without opening its edit page.

::include[../../../go/examples/shop/docs/tables/toggle-column/admin/products.go#tables/toggle-column/1]{meta='title="admin/products.go"'}

**Binds to:** a non-null `bool` field on the model. Pass its address on the probe to `table.NewToggleColumn`.

**Checked at boot:** the field type and whether the edit form writes the same column. For example, passing the stock count to the first switch gives this error.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the stock column switches a bool, which its column, whose type is int, isn't
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [On icon](#on_icon) | `OnIcon` | `schema.Icon` | Shows an icon for true. |
| [Off icon](#off_icon) | `OffIcon` | `schema.Icon` | Shows an icon for false. |
| [On color](#on_color) | `OnColor` | `schema.Color` | Colors the switch when on. |
| [Off color](#off_color) | `OffColor` | `schema.Color` | Colors the switch when off. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Waits for the save before moving the switch. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Product) bool` | Locks the switch for selected records. |
| [Sorting](#sortable) | `Sortable` | None | Offers the field as a sort. |

The column also takes the shared [table column options](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn). Give the header a label that explains what switching the value on does.

## Look

### On icon [#on_icon]

[OnIcon](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.OnIcon) puts an icon inside the thumb when the value is true. Use this column in the products table to mark featured products with a star.

::include[../../../go/examples/shop/docs/tables/toggle-column/admin/products.go#tables/toggle-column/4]{meta='title="admin/products.go"'}

### Off icon [#off_icon]

[OffIcon](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.OffIcon) selects the icon for false. The example uses `schema.IconEyeOff` for products absent from the home page.

### On color [#on_color]

[OnColor](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.OnColor) replaces the panel's primary color for the on state. The example uses `schema.ColorWarning`.

### Off color [#off_color]

[OffColor](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.OffColor) replaces the gray used for the off state. A switch that's off can still accept a change.

## Writing

### Save before display [#without_optimistic]

The switch normally moves at once and returns to its saved position if the request fails. Use [WithoutOptimistic](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.WithoutOptimistic) when the position should always reflect the confirmed value.

::include[../../../go/examples/shop/docs/tables/toggle-column/admin/products.go#tables/toggle-column/5]{meta='title="admin/products.go"'}

### Disabled cells [#disabled_with]

[DisabledFunc](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.DisabledFunc) runs on each record the server lists. A true result keeps the current value visible and disables the switch. Halogen checks the record again on a write and returns `403` if the cell is disabled.

::include[../../../go/examples/shop/docs/tables/toggle-column/admin/products.go#tables/toggle-column/6]{meta='title="admin/products.go"'}

This protects the switch on archived products. Use the resource policy and form field access to restrict changes through the edit page too.

## Sorting

### Sorting [#sortable]

Call [Sortable](https://pkg.go.dev/halogenhq.dev/halogen/table#ToggleColumn.Sortable) to let users order the products by the stored boolean. Choose the column header or **Sort by** in **View**. The URL `?sort=-featured` puts featured products first.

## Testing

Use `halogentest.UpdateColumn` with the record URL and the database column name. Check that the admin gets the saved toast and that a staff member can't undo the change. The final read checks both writes against the database.

::include[../../../go/examples/shop/docs/tables/toggle-column/tests/products_test.go#tables/toggle-column/7]{meta='title="tests/products_test.go"'}

## See also

- Reference: [CheckboxColumn](checkbox-column.md)
- How-to: [Validate input](../../forms/validation.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test forms](../testing/forms.md)
