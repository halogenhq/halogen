---
title: TextInputColumn
description: Edit text, numbers, decimals, UUIDs and IP addresses from a single-line input in each table row.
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

`TextInputColumn` lets staff edit one stored value without leaving the row.

## Usage

In the products resource, a [`TextInput`](../../forms/text-input.md) edits the stock on the form and a `TextInputColumn` edits it in the cell. The form rejects a negative count. The column gives the input `8rem` and shows the same **units** suffix.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/1]{meta='title="admin/products.go"'}

Press `Enter` or leave the input to save a change, and press `Escape` to restore the loaded value. Clearing a nullable input writes `null`.

**Binds to:** a text field or a number, `numeric.Decimal` included, named types of either, a `uuid.UUID` and a `netip.Addr`. A pointer makes the value nullable. An integer or a float takes a number input. A decimal takes text with a decimal keyboard, so that its digits reach the server exactly. A UUID and an IP address take text, which the form's field checks.

**Checked at boot:** the field's type against the column's setters. `Email()` on the stock column fails the boot:

```text
the stock input column holds a number, which Email doesn't apply to
```

The Edit form must write the field that the column edits. A stock input without the form's stock field fails the boot:

```text
its table's stock column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email input](#email) | `Email` | None | Asks for an email input. |
| [Keyboard mode](#input_mode) | `InputMode` | `schema.InputMode` | Hints which keyboard to show. |
| [Number step](#step) | `Step` | `float64` | Sets the increment of a number. |
| [Empty value text](#placeholder) | `Placeholder` | Words or an `i18n.Label` | Shows a hint in an empty input. |
| [Prefix](#prefix) | `Prefix` | Words or an `i18n.Label` | Places text before the value. |
| [Suffix](#suffix) | `Suffix` | Words or an `i18n.Label` | Places text after the value. |
| [Prefix icon](#prefix_icon) | `PrefixIcon` | `schema.Icon` | Adds a leading icon. |
| [Suffix icon](#suffix_icon) | `SuffixIcon` | `schema.Icon` | Adds a trailing icon. |
| [Prefix icon color](#prefix_icon_color) | `PrefixIconColor` | `schema.Color` | Colors the leading icon. |
| [Suffix icon color](#suffix_icon_color) | `SuffixIconColor` | `schema.Color` | Colors the trailing icon. |
| [Save before display](#without_optimistic) | `WithoutOptimistic` | None | Shows the new value once the server saved it. |
| [Disabled cells](#disabled_with) | `DisabledFunc` | `func(*models.Product) bool` | Locks the input on matching rows. |
| [Sorting](#sortable) | `Sortable` | None | Orders by the stored value. |
| [Search](#searchable) | `Searchable` | None | Adds the text to the table's search. |

The [shared column setters](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn) set widths, labels and visibility.

## Kinds of input

### Email input [#email]

`Email` on the customers' email column asks for an email input. Put the email rule on the form's matching field, so the server checks the address.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/4]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Email)

### Keyboard mode [#input_mode]

On the optional phone column, `schema.InputModeTel` asks for a telephone keyboard. The form still decides which numbers it accepts. A decimal column asks for `schema.InputModeDecimal` unless you set another.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/5]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.InputMode)

### Number step [#step]

`Step(10)` on the stock column steps the count up or down by ten. A decimal takes a fraction, such as `0.5`. On a text column, `Step` fails the boot.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/6]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Step)

## Look

The texts around a value take words or a [catalog label](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Empty value text [#placeholder]

`Placeholder("No phone")` on the phone column shows **No phone** when the customer left no number. The hint submits no value.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Placeholder)

### Prefix

`Prefix("$")` places a dollar sign before a product's price. The `9rem` input submits the amount alone.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/7]{meta='title="admin/products.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Prefix)

### Suffix

The stock column's `Suffix` shows **units** after the count. The text stays out of the submitted number.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Suffix)

### Prefix icon [#prefix_icon]

`PrefixIcon` places a `schema.Icon` between the prefix and the value.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.PrefixIcon)

### Suffix icon [#suffix_icon]

On the customers' email column, `SuffixIcon` puts a mail icon after the address and before any suffix.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/customers.go#tables/text-input-column/8]{meta='title="admin/customers.go"'}

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.SuffixIcon)

### Prefix icon color [#prefix_icon_color]

`PrefixIconColor` gives the leading icon a panel color, and leaves the input's text as it is.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.PrefixIconColor)

### Suffix icon color [#suffix_icon_color]

`SuffixIconColor` colors the trailing icon. The email column above draws its envelope in `schema.ColorGray`.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.SuffixIconColor)

## Writing

### Save before display [#without_optimistic]

By default, the input shows the edit at once and restores the stored value when the write fails. `WithoutOptimistic` keeps the saved value on display until the server answers. Both check the form field's rules and the record's update ability.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.WithoutOptimistic)

### Disabled cells [#disabled_with]

An archived product keeps its last stock count on display, without an input. `DisabledFunc` takes a function over `*models.Product` that locks the cell of each record for which it holds.

::include[../../../go/examples/shop/docs/tables/text-input-column/admin/products.go#tables/text-input-column/9]{meta='title="admin/products.go"'}

The server runs the function over each row that the list reads and over the record that a write reaches, and answers a write of a locked cell with a `403`. A function over another model than the table's fails the boot. See [where cells stay read-only](editable-cells.md#where-cells-stay-read-only).

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.DisabledFunc)

## Sorting and search

### Sorting [#sortable]

`Sortable` lets staff [sort](sort.md) by the stock from the header or **Sort by**. The suffix plays no part in the order.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Sortable)

### Search [#searchable]

`Searchable` adds a text value, such as a phone number, to the [table's search](search.md). On a number such as the stock, a UUID or an IP address, it fails the boot.

[API reference](https://pkg.go.dev/halogenhq.dev/halogen/table#TextInputColumn.Searchable)

## Testing

With the stock cell on the registered products resource, the test sends `-3` through `halogentest.UpdateColumn` as an admin. It checks the error on `stock`, and reads the product again to find its count still at 12.

::include[../../../go/examples/shop/docs/tables/text-input-column/tests/products_test.go#tables/text-input-column/10]{meta='title="tests/products_test.go"'}

[Test tables](../testing/tables.md) covers an allowed value, a policy's denial and a stale version too.

## See also

- How-to: [Edit records in the table](editable-cells.md)
- Reference: [TextInput](../../forms/text-input.md)
- How-to: [Lay out a table on every screen](layout.md)
- Testing: [Test tables](../testing/tables.md)
