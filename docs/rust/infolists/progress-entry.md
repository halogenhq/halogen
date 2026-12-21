---
title: ProgressEntry
description: Display a record's number as a bar toward a maximum from another column, a fixed value or a closure, with colors by share.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - widgets/stats
  - testing/resources
prerequisites:
  - infolists
---

`ProgressEntry` shows a record's number as a bar that fills as the number nears a maximum, beside both as text.

## Usage

Build an `Infolist<Product>` with the name and the stock, as a bar toward the 100 units that a shelf holds.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s name beside its Stock entry, a quarter-full bar with the text 25 of 100."'}

The text gives both numbers in the reader's locale, so the bar's color never carries the meaning alone. Assistive technology reads the bar by the entry's label and that text.

A value above the maximum fills the bar and one below zero leaves it empty, and the text keeps the value as it is, as `130 of 100`. A maximum that is zero, negative or missing shows the value alone. No value shows the entry's placeholder.

**Binds to:** a numeric model column through `ProgressEntry::new`, or on the View page a relation's count or sum through [`ProgressEntry::count`](#progressentrycount) and [`ProgressEntry::sum`](#progressentrysum).

**Compiles only on:** an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one, for the value and for the column that holds the maximum.

<details>
<summary>A status has no bar</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/progress_entry/usage_2.rs#infolists/progress-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
  = help: the trait `halogen::Numeric` is not implemented for `ProductStatus`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

</details>

An entry without a maximum panics as the panel boots:

```text
nothing says what fills the `stock` bar: set its maximum with `max`, `max_value` or `max_with`
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Fixed maximum](#max_value) | `max_value` | A number of the column's type | Fills the bar at the same number on every record. |
| [Maximum from a column](#max) | `max` | A numeric column | Fills the bar at the record's own number. |
| [Computed maximum](#max_with) | `max_with` | `Fn(&M) -> R`, a number or an `Option` of one | Computes the record's maximum. |
| [Color](#color) | `color` | `Color` | Colors the bar below its thresholds. |
| [Thresholds](#thresholds) | `thresholds` | `(u16, Color)` pairs | Colors the bar from a share up. |
| [Lower is better](#lower_is_better) | `lower_is_better` | Nothing | Warns as the bar fills. |
| [Related record count](#progressentrycount) | `ProgressEntry::count` | A relation | Counts the related records. |
| [Sum over related records](#progressentrysum) | `ProgressEntry::sum` | A relation and its numeric column | Adds up the related records' values. |

[Entry basics](entry-basics.md) covers the label, the placeholder and the placement that every entry shares. `M` stands for the model.

## The maximum

An entry takes one maximum, and the last one set wins.

### Fixed maximum [#max_value]

`max_value` fills the bar at the same number on every record, as 100 fits a percentage. Zero or a negative number panics as the panel boots.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.max_value)

### Maximum from a column [#max]

`max` reads the maximum from another column of the record, here how much of the price a product's cost takes. `ProductPolicy::view_cost` reserves the entry for the admins.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/3]

The maximum follows its own column's access. Where the infolist holds an entry of that column and withholds it from the user, or the form does so with its field, the page leaves the maximum out and the user sees the value alone.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.max)

### Computed maximum [#max_with]

`max_with` runs a closure over the record on the server, here over the two stock levels that the warehouse keeps. `None` shows the value alone. Every user who sees the bar reads the result, so leave out of the closure a column that the page withholds from some of them.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/4]

Everyone who sees the entry receives the closure's number, so return only what they may know.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.max_with)

## Colors

A bar is drawn in the primary color, and in the success color once it is full.

### Color

`color` sets the color of the bar, full or not, below its [thresholds](#thresholds).

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.color)

### Thresholds

`thresholds` takes pairs of a share of the maximum, in percent, and the color from that share up. The highest share that the value reaches wins. With `halogen::Color` imported, this stock is red below 20%, amber from there and green from half.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/5]{meta='preview="A Stock entry with an amber bar, a quarter full, and the text 25 of 100."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.thresholds)

### Lower is better [#lower_is_better]

`lower_is_better` suits a number that is worse the closer it comes to its maximum, such as a quota's use. It adds the warning color from 75% and the danger color from 100%.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.lower_is_better)

## Related records

A count and a sum belong to the View page's infolist. Their entries are named after the relation, and the page loads them with one more query.

### Related record count [#progressentrycount]

`ProgressEntry::count` shows how many records a relation relates to the record. In a customer's infolist, each order counts toward the tenth, which earns a discount.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/6]

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.count)

### Sum over related records [#progressentrysum]

`ProgressEntry::sum` adds up a numeric column of the related records, here what the customer has spent toward free shipping. A customer without orders shows **0 of 1,000**.

::include[../../../rust/examples/shop/docs/infolists/src/progress_entry.rs#infolists/progress-entry/7]

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ProgressEntry.html#method.sum)

## Testing

A [View page test](../testing/resources.md) creates a product and requests it by slug. `assert_infolist_entry_state` checks the stored value, which the bar and its text show.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/progress_entry.rs#infolists/progress-entry/8]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Reference: [ProgressColumn](../../tables/icon-column.md#progress-column)
- Testing: [Test resource pages and writes](../testing/resources.md)
