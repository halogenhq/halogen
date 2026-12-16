---
title: TextInputColumn
description: Edit text, numbers and decimals from a single-line input in each table row.
type: reference
related:
  - tables/editable-cells
  - forms/text-input
  - forms/validation
  - testing/tables
prerequisites:
  - tables
filament: TextInputColumn
---

`TextInputColumn` lets users edit a single stored value without leaving the row.

## Usage

In the products resource, use a `TextInput` for the stock field and a `TextInputColumn` for the cell. The form rejects negative values. The table gives the input `8rem` and shows the same **units** suffix.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/1]{meta='title="admin/products.go"'}

Press `Enter` or leave the input to save a change. `Escape` restores the loaded value. Clearing a nullable input writes `null`.

**Binds to:** a text field or a number, `numeric.Decimal` included. Named types work too. Use a pointer for a nullable value.

**Checked at boot:** the field's type against the column's settings. `Email()` on the stock column gives this error.

```text
the stock input column holds a number, which Email doesn't apply to
```

The Edit form must write the matching field. A stock input without that field fails boot.

```text
its table's stock column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email input](#email) | `Email` | None | Requests an email control. |
| [Keyboard mode](#input_mode) | `InputMode` | `schema.InputMode` | Hints which keyboard to show. |
| [Number step](#step) | `Step` | `float64` | Sets the increment for a number. |
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Shows a hint in an empty control. |
| [Prefix](#prefix) | `Prefix` | `string` or an `i18n.Label` | Places text before the value. |
| [Suffix](#suffix) | `Suffix` | `string` or an `i18n.Label` | Places text after the value. |
| [Prefix icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Adds a leading icon. |
| [Suffix icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Adds a trailing icon. |
| [Prefix icon color](#prefix_icon_color) | `PrefixIconColor` | `schema.Color` | Colors the leading icon. |
| [Suffix icon color](#suffix_icon_color) | `SuffixIconColor` | `schema.Color` | Colors the trailing icon. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Waits for confirmation after an edit. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Product) bool` for products | Locks the input on matching rows. |
| [Sorting](#sortable) | `Sortable` | None | Orders by the stored value. |
| [Search](#searchable) | `Searchable` | None | Adds text to table search. |

Use the [shared column settings](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn) for widths, labels and visibility.

## Kinds of input

### Email input [#email]

Add this column to the customer table to request an email input. Put the email validation rule on the form's matching field so the server checks the address.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/4]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Email)

### Keyboard mode [#input_mode]

On the optional phone column, `schema.InputModeTel` requests a telephone keyboard. The form still decides which numbers to accept.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/5]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.InputMode)

### Number step [#step]

Use `Step` on the product stock column to increment or decrement by ten. A decimal amount takes a fraction, such as `0.5`. On a text column, `Step` stops the boot.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/6]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Step)

## Look

The texts around a value take words or a [catalog label](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Empty value text [#placeholder]

`Placeholder` shows **No phone** when the customer has no number. The hint supplies no value on submission.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Placeholder)

### Prefix

Use `Prefix("$")` to place a dollar sign before the product price. The input submits the amount alone.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Prefix)

### Suffix

The stock example uses `Suffix` for **units**. The text stays outside the submitted number.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Suffix)

### Prefix icon [#prefix_icon]

`PrefixIcon` places a `schema.Icon` between the prefix and the editable value.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.PrefixIcon)

### Suffix icon [#suffix_icon]

On the customer email column, `SuffixIcon` puts a mail icon after the address and before any suffix.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/8]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.SuffixIcon)

### Prefix icon color [#prefix_icon_color]

`PrefixIconColor` applies a panel color to the leading icon and leaves the input text unchanged.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.PrefixIconColor)

### Suffix icon color [#suffix_icon_color]

`SuffixIconColor` colors the trailing icon. The email example uses `schema.ColorGray` for the envelope.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.SuffixIconColor)

## Writing

### Save before display [#without_optimistic]

The input normally shows the pending edit and restores the stored value on failure. `WithoutOptimistic` keeps the saved value on display while the request runs. Both modes use the form field's rules and the record's update policy.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.WithoutOptimistic)

### Disabled cells [#disabled_with]

Keep the last stock count visible for archived products. Give `DisabledFunc` a function over `*models.Product`.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/9]{meta='title="admin/products.go"'}

Halogen checks the function again when it receives a write. Writes to a disabled cell return `403`. See [read-only cells](editable-cells.md#where-cells-stay-read-only).

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.DisabledFunc)

## Sorting and search

### Sorting [#sortable]

`Sortable` lets users [sort](sort.md) by stock using the header or **Sort by**. The suffix plays no part in the order.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Sortable)

### Search [#searchable]

`Searchable` adds a text value such as a phone number to the [table search](search.md). On a number such as the stock, it stops the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Searchable)

## Testing

With the stock cell on the registered products resource, send `-3` through `halogentest.UpdateColumn` as an admin. The test checks the error on `stock` and reads the product again to verify that the count remains 12.

::include[../../../go/examples/shop/docs/tables/text-input-column/tests/products_test.go#tables/text-input-column/10]{meta='title="tests/products_test.go"'}

Also [test](../testing/tables.md) an allowed value, a policy denial and a stale version.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Edit records in the table](editable-cells.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
