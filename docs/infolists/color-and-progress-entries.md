---
title: Color & Progress Entries
description: Show a swatch beside each color, or a bar that fills as a number nears its target.
type: reference
related:
  - infolists/entries
  - tables/color-column
  - tables/progress-column
  - forms/color-picker
filament: ColorEntry
api:
  rust: halogen::entries::ProgressEntry
  go: halogenhq.dev/halogen/entries.ProgressEntry
---

## Introduction

A color entry shows a swatch beside a CSS color. A progress entry shows a number beside a bar. For example, a product's page may show the colors it comes in and how full its shelf is.

## Showing colors

Pass a field that holds one color or a list to :rust[`ColorEntry::new`]:go[`entries.NewColorEntry`]:php[`ColorEntry::make`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/color_entry.rs#infolists/icon-entry/color-entry-1]{meta='title="src/admin/resources/products.rs" preview="Three swatches, each beside its hex code."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/colors/admin/resource.go#infolists/icon-entry/color-entry-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Infolists/ColorAndProgressEntries/ProductResource.php#infolists/icon-entry/color-entry-1]{meta='title="app/Admin/ProductResource.php"'}

Each color is text such as `#1d4ed8`. The entry shows this code beside the swatch, so your team can tell similar shades apart.

:::rust
The compiler rejects a column that holds something else, such as a stock count:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/color_entry_usage_2.rs#infolists/icon-entry/color-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```
:::

:::php
The panel doesn't start if the column holds something else, such as a stock count.
:::

### Copying the colors

You may add a copy button using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]. It copies every color, separated by a comma and a space.

By default, the swatches stay on one line. You may let them continue on another using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/color_entry.rs#infolists/color-and-progress-entries/copyable]{meta='title="src/admin/resources/products.rs" preview="Three swatches and their codes beside a copy button."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/color_entry.go#infolists/color-and-progress-entries/copyable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/color-and-progress-entries/copyable]{meta='title="app/Admin/ProductResource.php"'}

:rust[Only a list can wrap. The compiler rejects `wrap` on a single color.]:go[Only a list can wrap. The panel fails to start if you use `Wrap` on a single color.]:php[On a single color, `wrap` changes nothing.]

## Showing progress

Suppose a shelf holds 100 units. Pass the stock to :rust[`ProgressEntry::new`]:go[`entries.NewProgressEntry`]:php[`ProgressEntry::make`] and the capacity to :rust[`max_value`]:go[`MaxValue`]:php[`maxValue`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-1]{meta='title="src/admin/resources/products.rs" preview="A quarter-full bar beside 25 of 100."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-1]{meta='title="app/Admin/ProductResource.php"'}

Every progress entry needs a maximum, and a fixed one must be greater than zero. If the value goes past either end, the bar stops there and the text keeps the actual number.

:::rust
The value has to be a number. For example, the compiler rejects a product's status:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/progress_entry_usage_2.rs#infolists/icon-entry/progress-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```
:::

### Using another field as the maximum

To compare two numbers of the same record, pass the second one to :rust[`max`]:go[`Max`]:php[`max`]. Here, the bar shows how much of the price goes to the supplier:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-3]{meta='title="src/admin/resources/products.rs" preview="A bar just under half full beside 118.5 of 249."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-3]{meta='title="app/Admin/ProductResource.php"'}

If the maximum is empty, zero or negative, the entry shows the number without a bar. The same happens if the user may not see the field that holds it.

### Calculating the maximum

If the maximum depends on the record in another way, use :rust[`max_with`]:go[`MaxFunc`]:php[`maxUsing`]. Here, the warehouse keeps a low and a high level for each product, and the function returns the high one:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-4]{meta='title="src/admin/resources/products.rs" preview="A bar a little under half full beside 25 of 60."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-4]{meta='title="app/Admin/ProductResource.php"'}

To show the number without a bar, return :rust[`None`]:go[`0`]:php[`null`].

:::warning
Everyone who sees the bar can read its maximum. If you calculate it from a private value, restrict the entry using :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].
:::

### Changing the bar's color

By default, the bar uses the primary color and turns to the success color when it's full. You may set the starting color using :rust[`color`]:go[`Color`]:php[`color`] and change it at certain percentages using :rust[`thresholds`]:go[`Thresholds`]:php[`thresholds`].

In this example, the bar starts red, turns amber at 20% and green at 50%:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-5]{meta='title="src/admin/resources/products.rs" preview="An amber bar, a quarter full, beside 25 of 100."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-5]{meta='title="app/Admin/ProductResource.php"'}

Halogen uses the highest threshold that the number reaches. :go[Each `table.ProgressThreshold` pairs a percentage with a color.]

Sometimes a full bar is bad news, such as a cost that reaches the price. In that case, use :rust[`lower_is_better`]:go[`LowerIsBetter`]:php[`lowerIsBetter`]. The bar shows a warning from 75% and the danger color from 100%:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/color-and-progress-entries/lower-is-better]{meta='title="src/admin/resources/products.rs" preview="An amber bar, four fifths full, beside 199 of 249."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/color-and-progress-entries/lower-is-better]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/color-and-progress-entries/lower-is-better]{meta='title="app/Admin/ProductResource.php"'}

### Measuring related records

You may measure how many related records there are using :rust[`ProgressEntry::count`]:go[`entries.NewCountProgressEntry`]:php[`ProgressEntry::count`]. Here, the shop thanks a customer for their tenth order:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-6]{meta='title="src/admin/resources/customers.rs" preview="A Loyalty bar beside 7 of 10."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-6]{meta='title="app/Admin/CustomerResource.php"'}

If the reward depends on what they spend, use :rust[`ProgressEntry::sum`]:go[`entries.NewSumProgressEntry`]:php[`ProgressEntry::sum`]. Pass the relationship and :rust[the field to add up]:go[a function that returns the field to add up]:php[the field to add up]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/progress_entry.rs#infolists/icon-entry/progress-entry-7]{meta='title="src/admin/resources/customers.rs" preview="A Spent bar beside 649 of 1,000."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/progress_entry.go#infolists/icon-entry/progress-entry-7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/color-and-progress-entries.php#infolists/icon-entry/progress-entry-7]{meta='title="app/Admin/CustomerResource.php"'}

:::go
The model needs a field for each result. Tag them `model:"count"` and `model:"sum=orders.total"`.
:::

Both only work in an infolist, because a form doesn't load related records. If the panel has a resource for the related records, Halogen only counts those the user may list.

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Colors | `ColorEntry::new` | `NewColorEntry` | `ColorEntry::make` | Show a swatch and the text of each color. |
| Copy | `copyable` | `Copyable` | `copyable` | Copy all the colors. |
| Wrapping | `wrap` | `Wrap` | `wrap` | Let the swatches take more than one line. |
| Progress | `ProgressEntry::new` | `NewProgressEntry` | `ProgressEntry::make` | Show a number beside a bar. |
| Maximum | `max_value`, `max`, `max_with` | `MaxValue`, `Max`, `MaxFunc` | `maxValue`, `max`, `maxUsing` | Use a fixed number, a field or a function. |
| Bar color | `color`, `thresholds` | `Color`, `Thresholds`, `ProgressThreshold` | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lower_is_better` | `LowerIsBetter` | `lowerIsBetter` | Warn at 75% and show danger at 100%. |
| Related records | `ProgressEntry::count`, `ProgressEntry::sum` | `NewCountProgressEntry`, `NewSumProgressEntry` | `ProgressEntry::count`, `ProgressEntry::sum` | Measure a count or a sum. |
