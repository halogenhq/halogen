---
title: ToggleColumn
description: Edit a boolean record value through a table switch and the matching form field.
type: reference
related:
  - tables/editable-cells
  - tables/checkbox-column
  - forms/toggle
  - testing/tables
prerequisites:
  - tables
filament: ToggleColumn
---

`ToggleColumn` saves a boolean when a user changes the switch in a table row.

## Usage

Add `Toggle` to the product form and `ToggleColumn` to the list. Both bind to `Product::featured`. The form explains where featured products appear. The table gives the switch the label **On the home page**.

::include[../../../rust/examples/shop/docs/tables-columns/src/toggle_column.rs#tables/toggle-column/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with an On the home page column of toggles, the first one switched on."'}

**Binds to:** non-null `bool` values.

**Compiles only on:** a column satisfying `Boolean`. An optional shipment timestamp can't drive a switch.

<details>
<summary>A <code>ToggleColumn</code> on a column that isn't <code>bool</code></summary>

```text
error[E0277]: a boolean component can't show a column of type `std::option::Option<laravel::time::Timestamp>`
  --> src/admin/resources/orders.rs:16:24
   |
16 |         table.columns((ToggleColumn::new(Order::shipped_at),))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't `bool`
   |
   = help: the trait `halogen::Boolean` is not implemented for `std::option::Option<laravel::time::Timestamp>`
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

The matching field must participate in Edit writes. A missing or unwritable field fails boot.

```text
ProductResource's ToggleColumn `featured` writes through the form's field of its name, which the form must have and its edit page write
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [On icon](#on_icon) | `on_icon` | `Icon` | Marks the true state with an icon. |
| [Off icon](#off_icon) | `off_icon` | `Icon` | Marks the false state with an icon. |
| [On color](#on_color) | `on_color` | `Color` | Sets the color for true. |
| [Off color](#off_color) | `off_color` | `Color` | Sets the color for false. |
| [Save before display](#without_optimistic) | `without_optimistic` | None | Waits for the server before moving the switch. |
| [Disabled cells](#disabled_with) | `disabled_with` | `Fn(&Product) -> bool` | Locks the switch on matching rows. |
| [Sorting](#sortable) | `sortable` | None | Orders records by the flag. |

See [Column basics](column-basics.md) for labels and sizing.

## Look

### On icon [#on_icon]

Import `Color` and `Icon` from `halogen`. In the products column tuple, use `ToggleColumn::on_icon` to put a star on the switch when the product is featured.

::include[../../../rust/examples/shop/docs/tables-columns/src/toggle_column.rs#tables/toggle-column/4]{meta='preview="A Featured column of switches, the headphones’ on with an amber star and the earbuds’ off with a crossed-out eye."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_icon)

### Off icon [#off_icon]

`off_icon` changes the thumb when the flag is false. Here `Icon::EyeOff` marks products absent from the home page.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_icon)

### On color [#on_color]

The true state uses the panel's primary color by default. The example selects `Color::Warning` with `on_color`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.on_color)

### Off color [#off_color]

`off_color` sets the color for false, which defaults to gray. The switch can still accept changes while off.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.off_color)

## Writing

### Save before display [#without_optimistic]

By default the switch moves when the user changes it and moves back if the save fails. Use `without_optimistic()` on the featured column to wait for the server. Both modes check the form field and update policy.

::include[../../../rust/examples/shop/docs/tables-columns/src/toggle_column.rs#tables/toggle-column/5]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.without_optimistic)

### Disabled cells [#disabled_with]

Use `disabled_with` when staff should see the existing flag but leave it alone. With `ProductStatus` in scope, this closure locks the switch for archived products. Archiving a product doesn't clear its flag through this declaration.

::include[../../../rust/examples/shop/docs/tables-columns/src/toggle_column.rs#tables/toggle-column/6]

The server checks the record again before writing and returns `403` for a disabled switch. See [read-only cells](editable-cells.md#where-cells-stay-read-only).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.disabled_with)

## Sorting

### Sorting [#sortable]

`sortable()` adds the stored flag to the header and **Sort by** menu. Combine it with a name sort to [order products within each set](sort.md).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.ToggleColumn.html#method.sortable)

## Testing

With the editable switch on `ProductResource`, the admin request sets `featured` to true and follows the redirect. The test checks the **Product saved** notification and reads the flag back. Staff then try to clear it and should receive `403`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/toggle_column.rs#tables/toggle-column/7]{meta='title="tests/products.rs"'}

Use [Test tables](../testing/tables.md) to cover stale versions and failed writes too.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
