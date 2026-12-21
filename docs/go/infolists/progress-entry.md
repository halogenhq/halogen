---
title: ProgressEntry
description: Display a record's number as a bar toward a maximum from another field, a fixed value or a function, with colors by share.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - widgets/stats
  - testing/resources
prerequisites:
  - infolists
---

`entries.ProgressEntry` shows a record's number as a bar that fills as the number nears a maximum, beside both as text.

## Usage

Show a product's name and its stock, as a bar toward the 100 units that a shelf holds. `Resource.Infolist` takes the function, as [Add a View page](../../resources/pages.md#view-page) shows.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/1]{meta='title="admin/products.go"'}

The text gives both numbers in the reader's locale, so the bar's color never carries the meaning alone. Assistive technology reads the bar by the entry's label and that text.

A value above the maximum fills the bar and one below zero leaves it empty, and the text keeps the value as it is, as `130 of 100`. A maximum that is zero, negative or missing shows the value alone. No value shows the entry's placeholder.

**Binds to:** a pointer to a field of the probe. `entries.NewProgressEntry` takes a number, and on the View page [`entries.NewCountProgressEntry`](#progressentrycount) and [`entries.NewSumProgressEntry`](#progressentrysum) take a relationship.

**Checked at boot:** a value or a maximum that isn't one of Go's number types, a `numeric.Decimal` or a pointer to one, an entry without a maximum, a maximum of zero or less, and a function over a model other than the infolist's.

<details>
<summary>A status has no bar</summary>

`laravel.New` returns, for Shop's products with `entries.NewProgressEntry(&p.Status).MaxValue(100)`, whose field is a `models.ProductStatus`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the status bar shows a number, which a models.ProductStatus isn't
```

</details>

For an entry without a maximum, the problem reads:

```text
nothing says what fills the stock bar: set its maximum with Max, MaxValue or MaxFunc
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Fixed maximum](#max_value) | `MaxValue` | `float64` | Fills the bar at the same number on every record. |
| [Maximum from a column](#max) | `Max` | A pointer to a number field | Fills the bar at the record's own number. |
| [Computed maximum](#max_with) | `MaxFunc` | `func(*M) float64` | Computes the record's maximum. |
| [Color](#color) | `Color` | `schema.Color` | Colors the bar below its thresholds. |
| [Thresholds](#thresholds) | `Thresholds` | `...schema.ProgressThreshold` | Colors the bar from a share up. |
| [Lower is better](#lower_is_better) | `LowerIsBetter` | Nothing | Warns as the bar fills. |
| [Related record count](#progressentrycount) | `entries.NewCountProgressEntry` | A relationship field | Counts the related records. |
| [Sum over related records](#progressentrysum) | `entries.NewSumProgressEntry` | A relationship field and a column's name | Adds up the related records' values. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the placement that every entry shares. `M` stands for the model.

## The maximum

An entry takes one maximum, and the last one set wins.

### Fixed maximum [#max_value]

`MaxValue` fills the bar at the same number on every record, as 100 fits a percentage. Zero or a negative number stops the boot.

[`ProgressEntry.MaxValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.MaxValue)

### Maximum from a column [#max]

`Max` reads the maximum from another field of the record, here how much of the price a product's cost takes. `policies.ViewProductCost` reserves the entry for the admins.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/3]{meta='title="admin/products.go"'}

The maximum follows its own column's access. Where the infolist holds an entry of that column and withholds it from the user, or the form does so with its field, the page leaves the maximum out and the user sees the value alone.

[`ProgressEntry.Max` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.Max)

### Computed maximum [#max_with]

`MaxFunc` runs a function over the record on the server, here over the two stock levels that the warehouse keeps. `0` shows the value alone. Every user who sees the bar reads the result, so leave out of the function a column that the page withholds from some of them.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/4]{meta='title="admin/products.go"'}

Everyone who sees the entry receives the function's number, so return only what they may know.

[`ProgressEntry.MaxFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.MaxFunc)

## Colors

A bar is drawn in the primary color, and in the success color once it is full.

### Color

`Color` sets the color of the bar, full or not, below its [thresholds](#thresholds).

[`ProgressEntry.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.Color)

### Thresholds

`Thresholds` takes `table.ProgressThreshold` values, each a share of the maximum, in percent, and the color from that share up. The highest share that the value reaches wins. This stock is red below 20%, amber from there and green from half.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/5]{meta='title="admin/products.go"'}

[`ProgressEntry.Thresholds` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.Thresholds)

### Lower is better [#lower_is_better]

`LowerIsBetter` suits a number that is worse the closer it comes to its maximum, such as a quota's use. It adds the warning color from 75% and the danger color from 100%.

[`ProgressEntry.LowerIsBetter` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#ProgressEntry.LowerIsBetter)

## Related records

A count and a sum belong to the View page's infolist. The model holds each in the field that Laravel Go loads it into, which names the entry. The panel fails to boot when the model has no such field, and its error names the field to add.

### Related record count [#progressentrycount]

`entries.NewCountProgressEntry` shows how many records a relationship relates to the record, from the model's `OrdersCount *int64`, tagged `json:"orders_count,omitzero" model:"count"`. In a customer's infolist, each order counts toward the tenth, which earns a discount.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/6]{meta='title="admin/customers.go"'}

[`NewCountProgressEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewCountProgressEntry)

### Sum over related records [#progressentrysum]

`entries.NewSumProgressEntry` adds up a column of the related records, here what the customer has spent toward free shipping, from a field tagged `model:"sum=orders.total"`. A customer without orders shows **0 of 1,000**.

::include[../../../go/examples/shop/docs/infolists/progress-entry/admin/products.go#infolists/progress-entry/7]{meta='title="admin/customers.go"'}

[`NewSumProgressEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewSumProgressEntry)

## Testing

Check the stored value, which the bar and its text show, with `AssertInfolistEntryState`:

::include[../../../go/examples/shop/docs/infolists/progress-entry/tests/products_test.go#infolists/progress-entry/8]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Reference: [ProgressColumn](../../tables/icon-column.md#progress-column)
- Testing: [Test resource pages and writes](../testing/resources.md)
