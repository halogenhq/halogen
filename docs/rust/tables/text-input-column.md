---
title: TextInputColumn
description: Edit text, numbers, decimals and IP addresses from a single-line input in each table row.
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

In `ProductResource`, use `TextInput` for the stock field and `TextInputColumn` for the cell. The form rejects negative values. The table gives the input `8rem` and shows the same **units** suffix.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a stock input in each row, followed by units."'}

Press `Enter` or leave the input to save a change. `Escape` restores the loaded value. Clearing a nullable input writes `null`.

**Binds to:** supported text, numbers, decimals and IP addresses, including nullable forms.

**Compiles only on:** `TextInputValue` types. A numeric step requires a number. An email control requires text.

<details>
<summary><code>email()</code> on a number column</summary>

```text
error[E0277]: a text field can't edit a column of type `i32`
  --> src/admin/resources/products.rs:16:61
   |
16 |         table.columns((TextInputColumn::new(Product::stock).email(),))
   |                                                             ^^^^^ this column isn't text
   |
   = help: the trait `halogen::Text` is not implemented for `i32`
   = note: text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`
```

</details>

The Edit form must write the matching field. A stock input without that field fails boot.

```text
ProductResource's TextInputColumn `stock` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email input](#email) | `email` | None | Requests an email control. |
| [Keyboard mode](#input_mode) | `input_mode` | `InputMode` | Hints which keyboard to show. |
| [Number step](#step) | `step` | the column's number | Sets the increment for a number. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Shows a hint in an empty control. |
| [Prefix](#prefix) | `prefix` | `impl Into<Label>` | Places text before the value. |
| [Suffix](#suffix) | `suffix` | `impl Into<Label>` | Places text after the value. |
| [Prefix icon](#prefix_icon) | `prefix_icon` | `Icon` | Adds a leading icon. |
| [Suffix icon](#suffix_icon) | `suffix_icon` | `Icon` | Adds a trailing icon. |
| [Prefix icon color](#prefix_icon_color) | `prefix_icon_color` | `Color` | Colors the leading icon. |
| [Suffix icon color](#suffix_icon_color) | `suffix_icon_color` | `Color` | Colors the trailing icon. |
| [Save before display](#without_optimistic) | `without_optimistic` | None | Waits for confirmation after an edit. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Locks the input on matching rows. |
| [Sorting](#sortable) | `sortable` | None | Orders by the stored value. |
| [Search](#searchable) | `searchable` | None | Adds text to table search. |

See [Column basics](column-basics.md) for widths and labels.

## Kinds of input

### Email input [#email]

Add this entry to the customer table to request an email input. Put the email validation rule on the form's matching field so the server checks the address.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.email)

### Keyboard mode [#input_mode]

Import `halogen::schema::InputMode`. On the optional phone column, `InputMode::Tel` requests a telephone keyboard. The form still decides which numbers to accept.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/5]{meta='preview="A Phone column of inputs, one holding +1 415 555 0142 and the other empty with No phone as its placeholder."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.input_mode)

### Number step [#step]

Use `step` on the product stock column to increment or decrement by ten. Supply a step of the column's numeric type, including a decimal for a decimal amount.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/6]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.step)

## Look

The texts around a value take words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Empty value text [#placeholder]

`placeholder` shows **No phone** when the customer has no number. The hint supplies no value on submission.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.placeholder)

### Prefix

Use `prefix` to place a dollar sign before the product price. The `9rem` input submits the amount alone.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/7]{meta='preview="A Price column of inputs with a $ prefix, holding 249.00 and 129.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix)

### Suffix

The stock example uses `suffix` for **units**. The text stays outside the submitted number.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix)

### Prefix icon [#prefix_icon]

`prefix_icon` places an `Icon` between the prefix and the editable value.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon)

### Suffix icon [#suffix_icon]

Import `Color` and `Icon` from `halogen`. On the customer email column, `suffix_icon` puts a mail icon after the address and before any suffix.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/8]{meta='preview="An Email column of inputs holding both customers’ addresses, each ending in a gray mail icon."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon)

### Prefix icon color [#prefix_icon_color]

`prefix_icon_color` applies a panel color to the leading icon and leaves the input text unchanged.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.prefix_icon_color)

### Suffix icon color [#suffix_icon_color]

`suffix_icon_color` colors the trailing icon. The email example uses `Color::Gray` for the envelope.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.suffix_icon_color)

## Writing

### Save before display [#without_optimistic]

The input normally shows the pending edit and restores the stored value on failure. `without_optimistic()` keeps the saved value on display while the request runs. Both modes use the form field's rules and the record's update policy.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Keep the last stock count visible for archived products. Import `ProductStatus` and give `disabled_with` a closure over `&Product`.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_input_column.rs#tables/text-input-column/9]

Halogen checks the closure again inside the transaction. Writes to a disabled cell return `403`. See [read-only cells](editable-cells.md#where-cells-stay-read-only).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.disabled_with)

## Sorting and search

### Sorting [#sortable]

`sortable()` lets users [sort](sort.md) by stock using the header or **Sort by**. The suffix plays no part in the order.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.sortable)

### Search [#searchable]

`searchable()` adds a `String` or `Option<String>` value such as a phone number to the [table search](search.md). A numeric stock input doesn't satisfy that bound.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextInputColumn.html#method.searchable)

## Testing

With the stock cell on the registered `ProductResource`, send `-3` through `update_column` as an admin. The test checks the error on `stock` and fetches the product again to verify that the count remains 12.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/text_input_column.rs#tables/text-input-column/10]{meta='title="tests/products.rs"'}

Also [test](../testing/tables.md) an allowed value, a policy denial and a stale version.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
