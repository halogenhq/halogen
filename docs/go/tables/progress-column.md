---
title: ProgressColumn
description: Display a number as a bar toward a maximum from another field, a fixed value or a function, with colors by share.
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

`table.ProgressColumn` displays a number as a bar that fills as the number nears a maximum, beside both as text.

## Usage

Put the stock beside the searchable product name, as a bar toward the 100 units that a shelf holds.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/products.go#tables/progress-column/1]{meta='title="admin/products.go"'}

The text gives both numbers in the reader's locale, so the bar's color never carries the meaning alone. Assistive technology reads the bar by the column's label and that text.

| Record | Bar | Text |
|---|---|---|
| A value from zero to the maximum | Its share of the maximum | `25 of 100` |
| A value above the maximum | Full | `130 of 100` |
| A value below zero | Empty | `-5 of 100` |
| A maximum that is zero, negative or missing | None | `25` |
| No value | None | The [placeholder](#placeholder) |

**Binds to:** a pointer to a field of the probe. `table.NewProgressColumn` takes a number, [`table.NewCountProgressColumn`](#progresscolumncount) and [`table.NewSumProgressColumn`](#progresscolumnsum) a relationship.

**Checked at boot:** a value or a maximum that isn't one of Go's number types, a `numeric.Decimal` or a pointer to one, a column without a maximum, a maximum of zero or less, and a record function over a model other than the table's.

<details>
<summary>A status has no bar</summary>

`laravel.New` returns, for Shop's products with `table.NewProgressColumn(&p.Status).MaxValue(100)`, whose field is a `models.ProductStatus`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's column 1: the status bar shows a number, which a models.ProductStatus isn't
```

</details>

For a column without a maximum, the problem reads:

```text
nothing says what fills the stock bar: set its maximum with Max, MaxValue or MaxFunc
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Fixed maximum](#max_value) | `MaxValue` | `float64` | Fills every bar at the same number. |
| [Maximum from a column](#max) | `Max` | A pointer to a number field | Fills each bar at the record's own number. |
| [Computed maximum](#max_with) | `MaxFunc` | `func(*M) float64` | Computes each record's maximum. |
| [Color](#color) | `Color` | `schema.Color` | Colors the bar below its thresholds. |
| [Thresholds](#thresholds) | `Thresholds` | `...schema.ProgressThreshold` | Colors the bar from a share up. |
| [Lower is better](#lower_is_better) | `LowerIsBetter` | Nothing | Warns as the bar fills. |
| [Placeholder](#placeholder) | `Placeholder` | Words or an `i18n.Label` | Fills a cell without a value. |
| [Record descriptions](#description_with) | `DescriptionFunc` | `func(context.Context, *M) string` | Adds a line under a row's bar. |
| [Record tooltips](#tooltip_with) | `TooltipFunc` | `func(context.Context, *M) string` | Gives a row's tooltip. |
| [Sorting](#sortable) | `Sortable` | Nothing | Orders the list by the value. |
| [Related record count](#progresscolumncount) | `table.NewCountProgressColumn` | A relationship field | Counts the related records. |
| [Sum over related records](#progresscolumnsum) | `table.NewSumProgressColumn` | A relationship field and a column's name | Adds up the related records' values. |

`M` stands for the resource's model. For the label, visibility and width that every column shares, see [Column basics](column-basics.md).

## The maximum

A column takes one maximum, and the last one set wins.

### Fixed maximum [#max_value]

`MaxValue` fills every bar at the same number, as 100 fits a percentage. The list's schema carries it. Zero or a negative number stops the boot:

```text
the stock bar fills at a number above zero, not at 0
```

[`ProgressColumn.MaxValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.MaxValue)

### Maximum from a column [#max]

`Max` reads the maximum from another field of the record, here how much of the price a product's cost takes. `policies.ViewProductCost` reserves the column for the admins.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/3]{meta='title="admin/products.go"'}

Each row carries its maximum under `$maxValues`, by the name of the column that shows the bar. The maximum follows its own column's access: where the table holds that column and withholds it from the user, the rows leave the maximum out and the user sees the value alone.

[`ProgressColumn.Max` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.Max)

### Computed maximum [#max_with]

`MaxFunc` runs a function on the server for each row, here over the two stock levels that the warehouse keeps. `0` shows the value alone. Every user who sees the bar reads the result, so leave out of the function a column that the table withholds from some of them.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/4]{meta='title="admin/products.go"'}

Everyone who sees the column receives the function's number, so return only what they may know.

[`ProgressColumn.MaxFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.MaxFunc)

## Colors

A bar is drawn in the primary color, and in the success color once it is full.

### Color

`Color` sets the color of every bar, full or not, below its [thresholds](#thresholds).

[`ProgressColumn.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.Color)

### Thresholds

`Thresholds` takes `table.ProgressThreshold` values, each a share of the maximum, in percent, and the color from that share up. The highest share that the value reaches wins, and a share given twice keeps its last color. This stock is red below 20%, amber from there and green from half.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/5]{meta='title="admin/products.go"'}

A share above 100 colors the bar of a value that far above its maximum.

[`ProgressColumn.Thresholds` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.Thresholds)

### Lower is better [#lower_is_better]

`LowerIsBetter` suits a number that is worse the closer it comes to its maximum, such as a quota's use or a cost within its price. It adds two thresholds, the warning color from 75% and the danger color from 100%, which a later `Thresholds` can replace.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/6]{meta='title="admin/products.go"'}

[`ProgressColumn.LowerIsBetter` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.LowerIsBetter)

## The cell's text

### Placeholder

`Placeholder` fills the cell of a record without a value, such as a product whose cost nobody has entered. It takes words or a [catalog's label](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. Without one, the cell shows a muted dash, which assistive technology reads as **Empty**.

[`ProgressColumn.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.Placeholder)

### Record descriptions [#description_with]

`DescriptionFunc` runs on the server for each row, and adds the text that it returns under the bar. This one marks the products with fewer than 30 units left. `""` adds nothing.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/7]{meta='title="admin/products.go"'}

[`ProgressColumn.DescriptionFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.DescriptionFunc)

### Record tooltips [#tooltip_with]

`TooltipFunc` takes a function of the same shape, whose text shows on hover and focus of the cell.

[`ProgressColumn.TooltipFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.TooltipFunc)

## Sorting

### Sorting [#sortable]

`Sortable` orders the list by the value, whatever share of its maximum it is. A count sorts too, except in a table that [pages by cursor](pagination.md#page-by-cursor), whose boot refuses the sort. A sum has no sort, so `Sortable` on one stops the boot. [Sort a table](sort.md) covers several levels.

[`ProgressColumn.Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#ProgressColumn.Sortable)

## Related record count [#progresscolumncount]

`table.NewCountProgressColumn` shows how many records a relationship relates to each record. In the customers' list, each order counts toward the tenth, which earns a discount. The column is named `orders_count`, after the model's field `OrdersCount *int64`, tagged `json:"orders_count,omitzero" model:"count"`, which Laravel Go loads with the page.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/8]{meta='title="admin/customers.go"'}

The panel fails to boot when the model has no such field, and its error names the field to add.

[`NewCountProgressColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewCountProgressColumn)

## Sum over related records [#progresscolumnsum]

`table.NewSumProgressColumn` adds up a column of the related records, here what each customer has spent toward free shipping. The model holds it in a field tagged `model:"sum=orders.total"`. A customer without orders shows **0 of 1,000**.

::include[../../../go/examples/shop/docs/tables/progress-column/admin/stock.go#tables/progress-column/9]{meta='title="admin/customers.go"'}

[`NewSumProgressColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSumProgressColumn)

## Testing

The colors and a fixed maximum belong to the schema. This [test](../testing/tables.md) checks what the row carries: the product's cost, and the price as its maximum under `$maxValues`.

::include[../../../go/examples/shop/docs/tables/progress-column/tests/products_test.go#tables/progress-column/10]{meta='title="tests/products_test.go"'}

`withCostColumn`, beside the test, serves Shop's panel with the table above as the products table. A test of your own products table leaves the option out.

## See also

- Reference: [Column basics](column-basics.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Reference: [ProgressEntry](../../infolists/icon-entry.md#progress-entry)
- Reference: [A stat's target](../../widgets/stats.md#targets)
- Testing: [Test tables](../testing/tables.md)
