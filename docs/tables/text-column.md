---
title: Text Column
description: Show text, badges, prices, dates and lists, with a description or an action for each row.
type: reference
related:
  - tables/columns
  - tables/relationship-columns
  - tables/searching
  - tables/grouping
filament: TextColumn
api:
  rust: halogen::table::TextColumn
  go: halogenhq.dev/halogen/table.TextColumn
  php: Halogen\Table\TextColumn
---

## Introduction

A text column shows a value from each record. For example, to show the order number, pass it to :rust[`TextColumn::new`]:go[`table.NewTextColumn`]:php[`TextColumn::make`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/1]{meta='title="src/admin/resources/orders.rs" preview="A Number column with orders 10263, 10264 and 10265."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/resource.go#tables/text-column/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/TextColumn/OrderResource.php#tables/text-column/1]{meta='title="app/Admin/OrderResource.php"'}

You may change how the value looks without changing what you store. For example, a status can appear as a badge and a total as an amount in dollars.

For headings, visibility and links, see [columns](columns.md). You may also show [related or calculated values](relationship-columns.md) and [summarize a column](summaries.md) below the table.

## Adding a second line

You may show another field below the value using :rust[`description`]:go[`Description`]:php[`description`]. Here, the shipping country appears below the order number:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/9]{meta='preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/9]{meta='title="app/Admin/OrderResource.php"'}

If a user can't see that field, Halogen leaves out the description.

Sometimes the second line depends on several fields. In that case, pass a function to :rust[`description_with`]:go[`DescriptionFunc`]:php[`descriptionUsing`]. It runs on the server for each record, like every function you pass to a column. In this example, the destination appears only after the order has shipped:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/28]{meta='preview="Order 10263 with Shipped to United States below it and 10264 without a second line."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/28]{meta='title="app/Admin/OrderResource.php"'}

## Adding text before or after a value

You may put a number sign before each order number using :rust[`prefix`]:go[`Prefix`]:php[`prefix`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/10]{meta='preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/10]{meta='title="app/Admin/OrderResource.php"'}

To put the unit after a quantity, use :rust[`suffix`]:go[`Suffix`]:php[`suffix`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/11]{meta='preview="Aria Wireless Headphones with 25 units and Pulse Sport Earbuds with 64 units in the Stock column."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/11]{meta='title="app/Admin/ProductResource.php"'}

## Showing a missing value

By default, an empty cell shows a dash. You may explain why a date is missing using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/12]{meta='preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/12]{meta='title="app/Admin/OrderResource.php"'}

A placeholder appears in muted text. If the column should format a fallback just like any other value, pass it to :rust[`default`]:go[`Default`]:php[`default`] instead:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/13]{meta='preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/13]{meta='title="app/Admin/CustomerResource.php"'}

For example, a default of zero in a dollar column appears as **$0.00**. Neither method writes to the record.

## Showing badges and labels

You may put a value in a badge using :rust[`badge`]:go[`Badge`]:php[`badge`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/24]{meta='preview="A Status column with active in a gray badge for both products."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/24]{meta='title="app/Admin/ProductResource.php"'}

By default, badges are gray. To choose one color for the whole column, use :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/25]{meta='preview="A Country column with United States and United Kingdom in blue badges."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/25]{meta='title="app/Admin/CustomerResource.php"'}

If your team knows a value by another name, pass the stored value and its label to :rust[`labels`]:go[`Labels`]:php[`labels`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/27]{meta='preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/27]{meta='title="app/Admin/ProductResource.php"'}

You may also give each value its own color using :rust[`colors`]:go[`Colors`]:php[`colors`]. In this example, each status supplies both its label and its color:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/26]{meta='preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/26]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The `enum_labels` and `enum_colors` methods read the label and the color of each variant, so your enum must derive `HasLabel`, `HasOptions` and `HasColor`. For a single value, pass a pair such as `(OrderStatus::Pending, Color::Warning)` to `colors`.
:::

:::go
The `EnumLabels` and `EnumColors` methods read the `Label` and `Color` methods of each constant. For a single value, pass `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.
:::

:::php
`TextColumn::enum` shows the label of the case that a column holds, if your model casts the column to an enum. The label is the case's name in words, unless your enum implements `HasLabel`. If it implements `HasColor` or `HasIcon`, the column uses its colors and icons too, without a call to `colors` or `icons`. To choose the labels yourself, use `TextColumn::make` with `labels`.
:::

A value without a color uses the column's color.

If the color depends on more than the value, return it from :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`], which receives the whole record. In this example, zero appears in red and quantities from one to nine appear in amber:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/30]{meta='preview="Three products with a stock of 0 in red, 7 in amber and 64 in the usual text color."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/30]{meta='title="app/Admin/ProductResource.php"'}

## Showing a person's avatar

If a column names a person, you may show their initials before the name using :rust[`avatar`]:go[`Avatar`]:php[`avatar`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/avatar]{meta='preview="A Name column with the initials EC before Ethan Carter and PT before Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/avatar]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/avatar]{meta='title="app/Admin/CustomerResource.php"'}

Halogen picks the avatar's color from the name, so a person has the same color everywhere in the panel. On a card, the avatar takes the place of the column's label.

## Adding an icon

You may put an icon before each value using :rust[`icon`]:go[`Icon`]:php[`icon`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/21]{meta='preview="A Shipping country column with a map pin before United States, United Kingdom and France."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/21]{meta='title="app/Admin/OrderResource.php"'}

To give each value an icon of its own, use :rust[`icons`]:go[`Icons`]:php[`icons`]. The icon goes inside the value's badge, or before the text when there is no badge:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/31]{meta='preview="A Status column of gray badges: a truck in Shipped, a package in Processing and a clock in Pending."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/31]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The `enum_icons` method reads the icon of each variant, so your enum must derive `HasIcon`. For a single value, pass a pair such as `(OrderStatus::Shipped, Icon::Truck)` to `icons`.
:::

:::go
The `EnumIcons` method reads the `Icon` method of each constant. For a single value, pass `table.ValueIcon(models.OrderStatusShipped, schema.IconTruck)` to `Icons`.
:::

:::php
Here, `OrderStatus::icons()` returns an icon for each value, as in `['shipped' => Icon::Truck]`. If the enum implements `HasIcon`, `TextColumn::enum` reads its icons and you don't need this method.
:::

A value without an icon shows the column's icon if it has one. In a list of badges, each badge has its own icon. A list shown as text has the column's icon only.

If the icon depends on the whole record, return it from :rust[`icon_with`]:go[`IconFunc`]:php[`iconUsing`]. In this example, a speech bubble marks an open order that has a note:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/icon-of-record]{meta='preview="A Number column with a speech bubble before 10263 and none before 10264."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/icon-of-record]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/icon-of-record]{meta='title="app/Admin/OrderResource.php"'}

To show the icon on its own, use an [icon column](icon-column.md).

## Formatting numbers and prices [#text-formatting]

You may group the digits of a number and align it at the end of the cell using :rust[`numeric`]:go[`Numeric`]:php[`numeric`]. Pass the number of decimal places to show:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-13]{meta='preview="Two products with the whole numbers 25 and 64 aligned at the end of the Stock column."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-13]{meta='title="app/Admin/ProductResource.php"'}

For money, pass a three-letter ISO 4217 currency code to :rust[`money`]:go[`Money`]:php[`money`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-14]{meta='preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-14]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-14]{meta='title="app/Admin/ProductResource.php"'}

If your records are in several currencies, pass a function to :rust[`money_with`]:go[`MoneyFunc`]:php[`moneyUsing`] and return the code for each one. If your model keeps the code in a column, return that column. Here, an order is charged in the currency of the country it ships to:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-money-with]{meta='preview="A Total column with each order in its own currency: $378.00, £129.00 and €64.50."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-money-with]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-money-with]{meta='title="app/Admin/OrderResource.php"'}

If the function returns :rust[`None`]:go[an empty string]:php[`null`], the amount uses the currency you passed to :rust[`money`]:go[`Money`]:php[`money`]. Without one, it shows as a plain number. An [export](../resources/exporting.md) writes the code after the amount, such as `129.00 GBP`.

A [summary](summaries.md#showing-a-sum-or-an-average) can't add up amounts in several currencies, so the column takes no sum, average or range. You may still count the records.

By default, Halogen uses the currency's decimal places. A price in yen or dong has none. To show prices in whole dollars, pass zero to :rust[`numeric`]:go[`Numeric`]:php[`numeric`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-1]{meta='preview="A Price column showing $249 and $129 without cents."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-1]{meta='title="app/Admin/ProductResource.php"'}

### Changing the unit [#divide_by]

You may divide the number before Halogen formats it using :rust[`divide_by`]:go[`DivideBy`]:php[`divideBy`]. Here, the shop counts units by the dozen:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-15]{meta='preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-15]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-15]{meta='title="app/Admin/ProductResource.php"'}

The divisor must be greater than zero.

Payment providers often send amounts in cents, or in the smallest unit of another currency. If your column stores them that way, add :rust[`minor_units`]:go[`MinorUnits`]:php[`minorUnits`] after the currency. Each amount is divided by its own currency's unit, so `500` is $5.00 in dollars and ¥500 in yen. Halogen takes the units from ISO 4217. An amount without a currency shows as it is stored. This replaces the divisor, so a column can't have both.

To shorten large numbers, use :rust[`compact`]:go[`Compact`]:php[`compact`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-17]{meta='preview="A Stock column with 12,000 and 25,000 shortened to 12K and 25K."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-17]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-17]{meta='title="app/Admin/ProductResource.php"'}

### Choosing a locale

By default, numbers follow the panel's locale. To use a different format, pass a BCP 47 language tag to :rust[`locale`]:go[`Locale`]:php[`locale`]. Here, the totals are in euros and use German punctuation:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-16]{meta='preview="Three orders with their totals in euros written the German way: 378,00 €, 129,00 € and 64,50 €."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-16]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-16]{meta='title="app/Admin/OrderResource.php"'}

A currency or a locale only changes how the number looks. Halogen doesn't convert the amount.

## Formatting dates and times [#time]

To show the date a customer joined, use :rust[`date`]:go[`Date`]:php[`date`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-2]{meta='preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-2]{meta='title="app/Admin/CustomerResource.php"'}

If the time matters too, use :rust[`date_time`]:go[`DateTime`]:php[`dateTime`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-3]{meta='preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-3]{meta='title="app/Admin/OrderResource.php"'}

To show only the time, use :rust[`time`]:go[`Time`]:php[`time`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-4]{meta='preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-4]{meta='title="app/Admin/OrderResource.php"'}

:rust[The field must hold the right kind of value. For example, an order number is a string, so you can't format it as a date and time:]:go[The field must hold the right kind of value. For example, an order number is a string, so you can't format it as a date and time:]:php[The column must hold the right kind of value. For example, an order number is a string, so the panel doesn't start if you format it as a date and time.]

::include[../../rust/examples/shop/tests/compile_fail/tables/text_column/usage_2.rs#tables/text-column/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/2]{meta='title="admin/columns.go"'}

:::rust
The compiler reports:

```text
error[E0277]: a date component can't show a column of type `String`
```
:::

:::go
When the panel registers, Halogen reports:

```text
laravel: the package *halogen.Panel[shop/models.User]: admin/columns.go:26: halogen: the admin panel's orders resource: its table: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```
:::

Keep the number as text and use :rust[`Order::placed_at`]:go[`&o.PlacedAt`]:php[`$order->placed_at`] for the date.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, pass the long style to :rust[`date_style`]:go[`DateStyle`]:php[`dateStyle`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-6]{meta='preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-6]{meta='title="app/Admin/OrderResource.php"'}

To include seconds, pass the medium style to :rust[`time_style`]:go[`TimeStyle`]:php[`timeStyle`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-7]{meta='preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-7]{meta='title="app/Admin/OrderResource.php"'}

### Showing how long ago something happened

When your team checks a queue, the age of an order may matter more than the date. To show a relative time such as **3 days ago**, use :rust[`since`]:go[`Since`]:php[`since`]. If the moment is more than 30 days away, the column shows its day, such as **Nov 11**, and adds the year if it isn't this one:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-5]{meta='preview="A Placed at column that tells when each of three orders was placed."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-5]{meta='title="app/Admin/OrderResource.php"'}

### Showing another format on hover

You may show a second format when someone hovers over the cell or focuses it. For example, use :rust[`date_tooltip`]:go[`DateTooltip`]:php[`dateTooltip` with `DateFormat::Date`] to pair a relative time with the date:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-8]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-8]{meta='title="app/Admin/OrderResource.php"'}

To include the exact time as well, :rust[use `date_time_tooltip`]:go[use `DateTimeTooltip`]:php[leave out the format]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-9]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-9]{meta='title="app/Admin/OrderResource.php"'}

If the cell already shows the date, use :rust[`time_tooltip`]:go[`TimeTooltip`]:php[`DateFormat::Time`] to show the time on hover:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-10]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-10]{meta='title="app/Admin/OrderResource.php"'}

Or show the exact date and time in the cell, and use :rust[`since_tooltip`]:go[`SinceTooltip`]:php[`DateFormat::Since`] for the relative time:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-11]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-11]{meta='title="app/Admin/OrderResource.php"'}

### Choosing a time zone

By default, timestamps use the panel's [time zone](../panels/languages.md#time-zones), which is :rust[UTC]:go[UTC]:php[your application's] unless you change it. If your team ships from one warehouse, you may prefer its local time for one column. Pass an IANA time zone name to :rust[`timezone`]:go[`Timezone`]:php[`timezone`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-12]{meta='preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-12]{meta='title="app/Admin/OrderResource.php"'}

A calendar date or a time of day has no time zone to convert, so Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use :rust[`phone`]:go[`Phone`]:php[`phone`] to group the digits and to call the number with a click:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-phone]{meta='preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-phone]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-phone]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`PhoneFormat::National`]:go[`PhoneFormatNational`]:php[`PhoneFormat::National`] format leaves out the calling code, as in `(415) 555-0142`. If the cell has a link, an action or a tooltip of its own, it keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes [#country_name]

If you store a two-letter country code such as `US`, you may show the country's name in the viewer's language using :rust[`country_name`]:go[`CountryName`]:php[`countryName`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-country-name]{meta='preview="A Country column with United States and United Kingdom for the stored codes US and GB."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-country-name]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-country-name]{meta='title="app/Admin/CustomerResource.php"'}

For a currency code such as `USD`, :rust[`currency_name`]:go[`CurrencyName`]:php[`currencyName`] shows the currency's name and code:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-currency]{meta='preview="An order currency shown as US Dollar (USD)."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/codes.go#tables/text-column/text-formatting-currency]{meta='title="admin/codes.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-currency]{meta='title="app/Admin/OrderResource.php"'}

You may also show the name of a language using :rust[`language_name`]:go[`LanguageName`]:php[`languageName`] and a time zone with its UTC offset using :rust[`time_zone_name`]:go[`TimeZoneName`]:php[`timeZoneName`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-team]{meta='preview="Spanish and Vietnamese beside the time zones for Madrid and Ho Chi Minh City with their offsets."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/codes.go#tables/text-column/text-formatting-team]{meta='title="admin/codes.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-team]{meta='title="app/Admin/UserResource.php"'}

If the browser doesn't recognize a code, the cell shows the stored value.

## Fitting long text

By default, text stays on one line. You may limit a note to its first 60 characters using :rust[`limit`]:go[`Limit`]:php[`limit`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/14]{meta='preview="A delivery note cut short after 60 characters and a shorter note shown in full."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/14]{meta='title="app/Admin/OrderResource.php"'}

To cut it at the end of a word, use :rust[`words`]:go[`Words`]:php[`words`] instead. In both cases, hovering over the text shows the full value:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/15]{meta='preview="The first twelve words of a delivery note followed by an ellipsis."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/15]{meta='title="app/Admin/OrderResource.php"'}

If your team needs to read the whole note, let it continue onto another line using :rust[`wrap`]:go[`Wrap`]:php[`wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/16]{meta='preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/16]{meta='title="app/Admin/OrderResource.php"'}

To allow only a certain number of lines, use :rust[`line_clamp`]:go[`LineClamp`]:php[`lineClamp`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/17]{meta='preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/17]{meta='title="app/Admin/OrderResource.php"'}

All three limits must be greater than zero, and a cell may show up to 255 lines.

### Changing the size, weight and font

By default, the table uses small text. To fit a product code into less space, you may change its :rust[`size`]:go[`Size`]:php[`size`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/18]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/18]{meta='title="app/Admin/ProductResource.php"'}

To draw attention to the product name, use :rust[`weight`]:go[`Weight`]:php[`weight`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/19]{meta='preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/19]{meta='title="app/Admin/ProductResource.php"'}

If your team compares codes, a monospace font can help them spot a single different character. You may choose one using :rust[`font_family`]:go[`FontFamily`]:php[`fontFamily`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/20]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/20]{meta='title="app/Admin/ProductResource.php"'}

## Showing a list

:rust[By default, the column separates items with commas. Use `list`]:go[By default, the column separates items with commas. Use `List`]:php[If the field holds a list, use the `list` method] to put each item on its own line:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-18]{meta='preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-18]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-18]{meta='title="app/Admin/ProductResource.php"'}

To put a bullet before each item, use :rust[`bulleted`]:go[`Bulleted`]:php[`bulleted`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-19]{meta='preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-19]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-19]{meta='title="app/Admin/ProductResource.php"'}

If you store the items in one string, pass the text between them to :rust[`separator`]:go[`Separator`]:php[`separator`]. Here, each part of a delivery note gets a badge:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-22]{meta='preview="A Notes column with Leave at the front desk and Ring the bell twice in two gray badges, and dashes for the other orders."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-22]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-22]{meta='title="app/Admin/OrderResource.php"'}

### Limiting the number of items

You may show the first few items and count the others using :rust[`limit_list`]:go[`LimitList`]:php[`limitList`]. The number must be greater than zero:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-20]{meta='preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-20]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-20]{meta='title="app/Admin/ProductResource.php"'}

To let users reveal the remaining items and hide them again, use :rust[`expandable_limited_list`]:go[`ExpandableLimitedList`]:php[`expandableLimitedList`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-21]{meta='preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-21]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-21]{meta='title="app/Admin/ProductResource.php"'}

## Showing formatted text

If your notes are written in Markdown, you may show them with their formatting using :rust[`markdown`]:go[`Markdown`]:php[`markdown`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-23]{meta='preview="Delivery notes with front desk in bold and twice in italics."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-23]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-23]{meta='title="app/Admin/OrderResource.php"'}

If the field already holds HTML, use :rust[`html`]:go[`HTML`]:php[`html`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-24]{meta='preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/text-formatting-24]{meta='title="app/Admin/ProductResource.php"'}

In both cases, the server removes any HTML that the [rich editor](../forms/rich-editor.md) doesn't allow before it sends the text.:php[ The column also leaves out the images that your team attached in the editor. To show them, use a [text entry](../infolists/text-entry.md#showing-images-from-a-disk).]

## Searching and sorting text

You may include a name in the table's [search](searching.md) using :rust[`searchable`]:go[`Searchable`]:php[`searchable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/5]{meta='preview="A Name column with Ethan Carter and Poppy Turner under a Search by Name box."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/5]{meta='title="app/Admin/CustomerResource.php"'}

By default, the search [ignores case and accents](searching.md#accents-and-capital-letters). If they distinguish one product code from another, use :rust[`without_search_folding`]:go[`WithoutSearchFolding`]:php[`withoutSearchFolding`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/6]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/6]{meta='title="app/Admin/ProductResource.php"'}

To give a column a search box of its own, use :rust[`searchable_individually`]:go[`SearchableIndividually`]:php[`searchableIndividually`]. The column still takes part in the table's search:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/7]{meta='preview="An Email column with both customers’ addresses under the list’s search box and a Search by Email box of its own."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/7]{meta='title="app/Admin/CustomerResource.php"'}

If you want to search a phone number only from its own box, add :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:php[`withoutListSearch`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/8]{meta='preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/8]{meta='title="app/Admin/CustomerResource.php"'}

### Sorting codes

By default, text sorts alphabetically, with upper and lower case together. To tell them apart when [sorting](columns.md#sorting-and-searching) a code, pass the binary collation to :rust[`sort_collation`]:go[`SortCollation`]:php[`sortCollation`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/4]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/4]{meta='title="app/Admin/ProductResource.php"'}

### Showing translated text

Your team chooses a content language above the table. To show a [translated field](../forms/translatable-fields.md) in that language, use :rust[`translatable`]:go[`Translatable`]:php[`translatable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/translated]{meta='preview="A Summary column with a Spanish translation and an English fallback marked en."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/translated]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/translated]{meta='title="app/Admin/ProductResource.php"'}

The panel needs its content locales and a translation driver that handles the field. Halogen checks both :rust[when the panel registers]:go[when the panel registers]:php[in the panel's test]. If the driver falls back to another language, the cell names that language.

If you enable sorting, Halogen sorts by the selected language. A search checks both the selected language and the fallback.

## Adding a tooltip

To explain what a total includes, you may give every cell the same :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/23]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/23]{meta='title="app/Admin/OrderResource.php"'}

If the explanation depends on the order, use :rust[`tooltip_with`]:go[`TooltipFunc`]:php[`tooltipUsing`]. Here, an order without a note has no tooltip:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/29]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/29]{meta='title="app/Admin/OrderResource.php"'}

## Copying a value

You may put a copy button beside the value using :rust[`copyable`]:go[`Copyable`]:php[`copyable`]. For example, your team may need a product code to look up a shipment:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/22]{meta='preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/22]{meta='title="app/Admin/ProductResource.php"'}

To let someone select the text without opening the record, use :rust[`without_click`]:go[`WithoutClick`]:php[`withoutClick`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/33]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/33]{meta='title="app/Admin/ProductResource.php"'}

## Running an action from a cell

You may run a [record action](../actions/index.md) when someone clicks a cell, using :rust[`action`]:go[`Action`]:php[`action`]. Here, a member of staff clicks the status to mark an order as shipped:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/32]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/32]{meta='title="app/Admin/OrderResource.php"'}

The action must also be one of the :rust[resource's `record_actions`:]:go[resource's `RecordActions`:]:php[table's `recordActions`, as above.]

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/3]{meta='title="admin/order_pages.go"'}

If the action isn't available on a row, clicking the cell does what clicking the row usually does.

## Available methods

A text column also has the [methods that columns share](columns.md). See [relationship columns](relationship-columns.md) for the methods that read related records, calculate a value or load values for a page.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `TextColumn::new` | `NewTextColumn` | `TextColumn::make`, `TextColumn::enum` | Read a field from the record. |
| Second line | `description`, `description_with` | `Description`, `DescriptionFunc` | `description`, `descriptionUsing` | Show another field or a description for this row. |
| Affixes | `prefix`, `suffix` | `Prefix`, `Suffix` | `prefix`, `suffix` | Put text before or after a value. |
| Missing values | `placeholder`, `default` | `Placeholder`, `Default` | `placeholder`, `default` | Show muted text or format a fallback. |
| Badge | `badge` | `Badge` | `badge` | Put a badge around the value. |
| Labels | `labels`, `enum_labels` | `Labels`, `EnumLabels`, `ValueLabel` | `labels` | Name the stored values. |
| Colors | `color`, `colors`, `enum_colors`, `color_with` | `Color`, `Colors`, `EnumColors`, `ValueColor`, `ColorFunc` | `color`, `colors`, `colorUsing` | Use one color, a color per value or a function. |
| Avatar | `avatar` | `Avatar` | `avatar` | Show a person's initials before the name. |
| Icon | `icon`, `icons`, `enum_icons`, `icon_with` | `Icon`, `Icons`, `EnumIcons`, `ValueIcon`, `IconFunc` | `icon`, `icons`, `iconUsing` | Use one icon, an icon per value or a function. |
| Numbers | `numeric`, `money`, `money_with` | `Numeric`, `Money`, `MoneyFunc` | `numeric`, `money`, `moneyUsing` | Set decimal places, one currency, or a currency for each record. |
| Scale | `divide_by`, `minor_units`, `compact` | `DivideBy`, `MinorUnits`, `Compact` | `divideBy`, `minorUnits`, `compact` | Change units, read amounts stored in cents or shorten large numbers. |
| Locale | `locale` | `Locale` | `locale` | Choose a number format by language tag. |
| Dates | `date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | `date`, `dateTime`, `time`, `since` | Show a date, time, both or a relative time. |
| Detail | `date_style`, `time_style` | `DateStyle`, `TimeStyle` | `dateStyle`, `timeStyle` | Set the length of each part. |
| Time on hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | `dateTooltip` | Show a second format on hover or focus. |
| Time zone | `timezone` | `Timezone` | `timezone` | Use a named zone for timestamps. |
| Phone numbers | `phone` | `Phone` | `phone` | Group a phone number and link it to a call. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | `countryName`, `currencyName`, `languageName`, `timeZoneName` | Show names in place of codes. |
| Length | `limit`, `words` | `Limit`, `Words` | `limit`, `words` | Cut after a number of characters or words. |
| Lines | `wrap`, `line_clamp` | `Wrap`, `LineClamp` | `wrap`, `lineClamp` | Wrap freely or up to a line count. |
| Type | `size`, `weight`, `font_family` | `Size`, `Weight`, `FontFamily` | `size`, `weight`, `fontFamily` | Choose the size, weight and font. |
| Items | `list`, `bulleted`, `separator` | `List`, `Bulleted`, `Separator` | `list`, `bulleted`, `separator` | Put items on separate lines, add bullets or split text. |
| Long lists | `limit_list`, `expandable_limited_list` | `LimitList`, `ExpandableLimitedList` | `limitList`, `expandableLimitedList` | Count the remaining items or let users reveal them. |
| Rich text | `markdown`, `html` | `Markdown`, `HTML` | `markdown`, `html` | Show sanitized Markdown or HTML. |
| Search | `without_search_folding`, `searchable_individually`, `without_global_search` | `WithoutSearchFolding`, `SearchableIndividually`, `WithoutGlobalSearch` | `withoutSearchFolding`, `searchableIndividually`, `withoutListSearch` | Keep case and accents or use a separate search box. |
| Order | `sort_collation` | `SortCollation` | `sortCollation` | Choose how the database compares text. |
| Translation | `translatable` | `Translatable` | `translatable` | Read a translation in the selected language. |
| Help | `tooltip`, `tooltip_with` | `Tooltip`, `TooltipFunc` | `tooltip`, `tooltipUsing` | Explain a value on hover or focus. |
| Clipboard | `copyable` | `Copyable` | `copyable` | Add a copy button. |
| Click | `action`, `without_click` | `Action`, `WithoutClick` | `action`, `withoutClick` | Run an action or leave the click to the browser. |
