---
title: ProgressColumn
description: Display a number as a bar toward a maximum from another column, a fixed value or a closure, with colors by share.
type: reference
related:
  - tables/column-basics
  - tables/relationship-columns
  - infolists/icon-entry
  - widgets/stats
  - testing/tables
prerequisites:
  - tables
---

`ProgressColumn` displays a number as a bar that fills as the number nears a maximum, beside both as text.

## Usage

Put the stock beside the searchable product name, as a bar toward the 100 units that a shelf holds.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/1]{meta='title="src/admin/resources/products.rs" preview="A list of products with a sortable Stock column: 25 of 100 beside a quarter-full bar, and 64 of 100 beside a bar that is about two thirds full."'}

The text gives both numbers in the reader's locale, so the bar's color never carries the meaning alone. Assistive technology reads the bar by the column's label and that text.

| Record | Bar | Text |
|---|---|---|
| A value from zero to the maximum | Its share of the maximum | `25 of 100` |
| A value above the maximum | Full | `130 of 100` |
| A value below zero | Empty | `-5 of 100` |
| A maximum that is zero, negative or missing | None | `25` |
| No value | None | The [placeholder](#placeholder) |

**Binds to:** a numeric model column through `ProgressColumn::new`, or a relation's count or sum through [`ProgressColumn::count`](#progresscolumncount) and [`ProgressColumn::sum`](#progresscolumnsum).

**Compiles only on:** an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one, for the value and for the column that holds the maximum. `sortable` exists on a column of the model and on a count.

<details>
<summary>A status has no bar</summary>

::include[../../../rust/examples/shop/tests/compile_fail/tables/progress_column/usage_2.rs#tables/progress-column/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
  = help: the trait `halogen::Numeric` is not implemented for `ProductStatus`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

</details>

A column without a maximum panics as the panel boots:

```text
nothing says what fills the `stock` bar: set its maximum with `max`, `max_value` or `max_with`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Fixed maximum](#max_value) | `max_value` | A number of the column's type | Fills every bar at the same number. |
| [Maximum from a column](#max) | `max` | A numeric column | Fills each bar at the record's own number. |
| [Computed maximum](#max_with) | `max_with` | `Fn(&M) -> R`, a number or an `Option` of one | Computes each record's maximum. |
| [Color](#color) | `color` | `Color` | Colors the bar below its thresholds. |
| [Thresholds](#thresholds) | `thresholds` | `(u16, Color)` pairs | Colors the bar from a share up. |
| [Lower is better](#lower_is_better) | `lower_is_better` | Nothing | Warns as the bar fills. |
| [Placeholder](#placeholder) | `placeholder` | `impl Into<Label>` | Fills a cell without a value. |
| [Record descriptions](#description_with) | `description_with` | `Fn(&M) -> impl Into<Option<String>>` | Adds a line under a row's bar. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&M) -> impl Into<Option<String>>` | Gives a row's tooltip. |
| [Sorting](#sortable) | `sortable` | Nothing | Orders the list by the value. |
| [Related record count](#progresscolumncount) | `ProgressColumn::count` | A relation | Counts the related records. |
| [Sum over related records](#progresscolumnsum) | `ProgressColumn::sum` | A relation and its numeric column | Adds up the related records' values. |

`M` stands for the resource's model. For the label, visibility and width that every column shares, see [Column basics](column-basics.md).

## The maximum

A column takes one maximum, and the last one set wins.

### Fixed maximum [#max_value]

`max_value` fills every bar at the same number, as 100 fits a percentage. The list's schema carries it. It takes the column's number type, an `i32` for the stock and an `f64` for a `Decimal`. Zero or a negative number panics as the panel boots:

```text
the `stock` bar fills at a number above zero, not at 0
```

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.max_value)

### Maximum from a column [#max]

`max` reads the maximum from another column of the record, here how much of the price a product's cost takes. `ProductPolicy::view_cost` reserves the column for the admins.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/3]

Each row carries its maximum under `$maxValues`, by the name of the column that shows the bar. The maximum follows its own column's access: where the table holds that column and withholds it from the user, the rows leave the maximum out and the user sees the value alone.

[`max` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.max)

### Computed maximum [#max_with]

`max_with` runs a closure on the server for each row, here over the two stock levels that the warehouse keeps. `None` shows the value alone. Every user who sees the bar reads the result, so leave out of the closure a column that the table withholds from some of them.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/4]

Everyone who sees the column receives the closure's number, so return only what they may know.

[`max_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.max_with)

## Colors

A bar is drawn in the primary color, and in the success color once it is full.

### Color

`color` sets the color of every bar, full or not, below its [thresholds](#thresholds).

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.color)

### Thresholds

`thresholds` takes pairs of a share of the maximum, in percent, and the color from that share up. The highest share that the value reaches wins, and a share given twice keeps its last color. With `halogen::Color` imported, this stock is red below 20%, amber from there and green from half.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/5]{meta='preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."'}

A share above 100 colors the bar of a value that far above its maximum.

[`thresholds` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.thresholds)

### Lower is better [#lower_is_better]

`lower_is_better` suits a number that is worse the closer it comes to its maximum, such as a quota's use or a cost within its price. It adds two thresholds, the warning color from 75% and the danger color from 100%, which a later `thresholds` can replace.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/6]

[`lower_is_better` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.lower_is_better)

## The cell's text

### Placeholder

`placeholder` fills the cell of a record without a value, such as a product whose cost nobody has entered. It takes words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog) in the request's locale. Without one, the cell shows a muted dash, which assistive technology reads as **Empty**.

[`placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.placeholder)

### Record descriptions [#description_with]

`description_with` runs on the server for each row, and adds the text that it returns under the bar. This one marks the products with fewer than 30 units left. `None` adds nothing.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/7]{meta='preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."'}

[`description_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.description_with)

### Record tooltips [#tooltip_with]

`tooltip_with` takes a closure of the same shape, whose text shows on hover and focus of the cell.

[`tooltip_with` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.tooltip_with)

## Sorting

### Sorting [#sortable]

`sortable` orders the list by the value, whatever share of its maximum it is. A count sorts too, except in a table that [pages by cursor](pagination.md#page-by-cursor), whose boot refuses the sort. [Sort a table](sort.md) covers several levels.

[`sortable` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.sortable)

## Related record count [#progresscolumncount]

`ProgressColumn::count` shows how many records a relation relates to each record. In the customers' list, each order counts toward the tenth, which earns a discount. The relation names the column `orders_count`, and the list loads each page's counts with one more query.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/8]{meta='preview="Customers with a Loyalty column: 7 of 10 for Ethan Carter and 1 of 10 for Poppy Turner, each beside its bar."'}

[`count` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.count)

## Sum over related records [#progresscolumnsum]

`ProgressColumn::sum` adds up a numeric column of the related records, here what each customer has spent toward free shipping. A customer without orders shows **0 of 1,000**. A sum has no sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/progress_column.rs#tables/progress-column/9]

[`sum` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.ProgressColumn.html#method.sum)

## Testing

The colors and a fixed maximum belong to the schema. This [test](../testing/tables.md) checks what the row carries: the product's cost, and the price as its maximum under `$maxValues`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/progress_column.rs#tables/progress-column/10]{meta='title="tests/products.rs"'}

## See also

- Reference: [Column basics](column-basics.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Reference: [ProgressEntry](../../infolists/icon-entry.md#progress-entry)
- Reference: [A stat's target](../../widgets/stats.md#targets)
- Testing: [Test tables](../testing/tables.md)
