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
---

## Introduction

A text column shows a value from each record. For example, to show the order number, pass it to :rust[`TextColumn::new`]:go[`table.NewTextColumn`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/1]{meta='preview="A Number column with orders 10263, 10264 and 10265."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/1]{meta='title="admin/columns.go"'}

You may change how the value looks without changing what you store. For example, a status can appear as a badge and a total as an amount in dollars.

See [columns](columns.md) for headings, visibility and links. You may also show [related or calculated values](relationship-columns.md) and [summarize a column](grouping.md) in the table footer.

## Adding a second line

You may show another field below the value using :rust[`description`]:go[`Description`]. Here, the shipping country appears below the order number:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/9]{meta='preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

If a user can't see that field, Halogen leaves out the description.

Sometimes the second line depends on several fields. You may pass a function to :rust[`description_with`]:go[`DescriptionFunc`]. It runs on the server for each record, like every function you pass to a column. In this example, the destination appears only after the order has shipped:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/28]{meta='preview="Order 10263 with Shipped to United States below it and 10264 without a second line."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

## Adding text before or after a value

You may put a number sign before each order number using :rust[`prefix`]:go[`Prefix`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/10]{meta='preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

To put the unit after a quantity, use :rust[`suffix`]:go[`Suffix`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/11]{meta='preview="Aria Wireless Headphones with 25 units and Pulse Sport Earbuds with 64 units in the Stock column."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

## Showing a missing value

By default, an empty cell shows a dash. You may explain why a date is missing using :rust[`placeholder`]:go[`Placeholder`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/12]{meta='preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

A placeholder appears in muted text. If you want the column to format a fallback just like any other value, pass it to :rust[`default`]:go[`Default`] instead:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/13]{meta='preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

For example, a default of zero in a dollar column appears as **$0.00**. Neither method writes to the record.

## Showing badges and labels

To put a badge around a value, use the :rust[`badge`]:go[`Badge`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/24]{meta='preview="A Status column with active in a gray badge for both products."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

By default, badges are gray. You may choose a color for the whole column using :rust[`color`]:go[`Color`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/25]{meta='preview="A Country column with United States and United Kingdom in blue badges."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

If your team knows a value by another name, pass the stored value and its label to :rust[`labels`]:go[`Labels`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/27]{meta='preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

You may also give each value its own color using :rust[`colors`]:go[`Colors`]. In this example, each status supplies both its label and its color:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/26]{meta='preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

:::go
The `EnumLabels` and `EnumColors` methods read the `Label` and `Color` methods of each constant. For a single value, pass `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.
:::

A value without a color uses the column's color. To choose a color from the whole record, use :rust[`color_with`]:go[`ColorFunc`]. In this example, zero appears in red and quantities from one to nine appear in amber:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/30]{meta='preview="Three products with a stock of 0 in red, 7 in amber and 64 in the usual text color."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

## Adding an icon

You may put an icon before each value using :rust[`icon`]:go[`Icon`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/21]{meta='preview="A Shipping country column with a map pin before United States, United Kingdom and France."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

If the icon depends on the record, return it from :rust[`icon_with`]:go[`IconFunc`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/31]{meta='preview="A truck beside shipped, a package beside processing and a clock beside pending."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

To show the icon on its own, use an [icon column](icon-column.md).

## Formatting numbers and prices [#text-formatting]

The :rust[`numeric`]:go[`Numeric`] method groups the digits of a number and aligns it at the end of the cell. Pass the number of decimal places to show:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-13]{meta='preview="Two products with the whole numbers 25 and 64 aligned at the end of the Stock column."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-13]{meta='title="admin/products.go"'}

For money, pass a three-letter ISO 4217 currency code to :rust[`money`]:go[`Money`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-14]{meta='preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-14]{meta='title="admin/products.go"'}

By default, Halogen uses the currency's decimal places. To show prices in whole dollars, pass zero to :rust[`numeric`]:go[`Numeric`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-1]{meta='preview="A Price column showing $249 and $129 without cents."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-1]{meta='title="admin/products.go"'}

### Changing the unit [#divide_by]

The :rust[`divide_by`]:go[`DivideBy`] method divides the number before formatting it. If you store prices in cents, divide by 100. Here, the shop counts units by the dozen:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-15]{meta='preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-15]{meta='title="admin/products.go"'}

The divisor must be greater than zero. To shorten large numbers, use :rust[`compact`]:go[`Compact`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-17]{meta='preview="A Stock column with 12,000 and 25,000 shortened to 12K and 25K."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-17]{meta='title="admin/products.go"'}

### Choosing a locale

By default, numbers follow the panel's locale. You may pass a BCP 47 language tag to :rust[`locale`]:go[`Locale`] to use a different format. Here, the totals are in euros and use German punctuation:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-16]{meta='preview="Three orders with their totals in euros written the German way: 378,00 €, 129,00 € and 64,50 €."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-16]{meta='title="admin/orders.go"'}

Changing the currency or locale doesn't convert an amount between currencies.

## Formatting dates and times [#time]

To show the date a customer joined, use :rust[`date`]:go[`Date`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-2]{meta='preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-2]{meta='title="admin/customers.go"'}

If the time matters too, use :rust[`date_time`]:go[`DateTime`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-3]{meta='preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-3]{meta='title="admin/orders.go"'}

To show only the time, use :rust[`time`]:go[`Time`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-4]{meta='preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-4]{meta='title="admin/orders.go"'}

The field must hold the right kind of value. For example, an order number is a string, so you can't format it as a date and time:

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
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```
:::

Keep the number as text and use :rust[`Order::placed_at`]:go[`&o.PlacedAt`] for the date.

### Choosing how much detail to show

By default, dates use the medium style and times use the short style. To spell out the month, use :rust[`date_style`]:go[`DateStyle`] with the long style:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-6]{meta='preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-6]{meta='title="admin/orders.go"'}

To include seconds, use :rust[`time_style`]:go[`TimeStyle`] with the medium style:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-7]{meta='preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-7]{meta='title="admin/orders.go"'}

### Showing how long ago something happened

When your team checks a queue, the age of an order may matter more than the date. The :rust[`since`]:go[`Since`] method shows a relative time such as **3 days ago**:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-5]{meta='preview="A Placed at column that says how long ago each of three orders was placed."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-5]{meta='title="admin/orders.go"'}

### Showing another format on hover

You may show a second format when someone hovers over the cell or focuses it. For example, use :rust[`date_tooltip`]:go[`DateTooltip`] to pair a relative time with the date:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-8]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-8]{meta='title="admin/orders.go"'}

To include the exact time as well, use :rust[`date_time_tooltip`]:go[`DateTimeTooltip`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-9]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-9]{meta='title="admin/orders.go"'}

If the cell already shows the date, use :rust[`time_tooltip`]:go[`TimeTooltip`] to show the time on hover:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-10]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-10]{meta='title="admin/orders.go"'}

Or you may show the exact date and time in the cell and use :rust[`since_tooltip`]:go[`SinceTooltip`] for the relative time:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-11]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-11]{meta='title="admin/orders.go"'}

### Choosing a time zone

By default, timestamps use the panel's [time zone](../panels/languages.md#time-zones), which is UTC unless you change it. If your team ships from one warehouse, you may prefer its local time for one column. Pass an IANA time zone name to :rust[`timezone`]:go[`Timezone`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-12]{meta='preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-12]{meta='title="admin/orders.go"'}

A calendar date or a clock time alone has no time zone to convert. Halogen rejects a time zone on either kind of field.

## Showing phone numbers

If your team enters phone numbers with a [phone input](../forms/phone-input.md), use :rust[`phone`]:go[`Phone`] to group the digits and to call the number with a click:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-phone]{meta='preview="A Phone column with +1 415 555 0142 and +44 20 7946 0018 as links."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-phone]{meta='title="admin/customers.go"'}

The :rust[`PhoneFormat::National`]:go[`PhoneFormatNational`] format leaves out the calling code, as in `(415) 555-0142`. A cell with a link, an action or a tooltip of its own keeps that in place of the call. Text that isn't a phone number stays as it is.

## Showing names in place of codes [#country_name]

If you store a two-letter country code such as `US`, use :rust[`country_name`]:go[`CountryName`] to show the country's name in the viewer's language:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-country-name]{meta='preview="A Country column with United States and United Kingdom for the stored codes US and GB."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-country-name]{meta='title="admin/customers.go"'}

For a currency code such as `USD`, :rust[`currency_name`]:go[`CurrencyName`] shows the currency's name and code:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-currency]{meta='preview="An order currency shown as US Dollar (USD)."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/codes.go#tables/text-column/text-formatting-currency]{meta='title="admin/codes.go"'}

You may also show the name of a language using :rust[`language_name`]:go[`LanguageName`] and a time zone with its UTC offset using :rust[`time_zone_name`]:go[`TimeZoneName`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-team]{meta='preview="Spanish and Vietnamese beside the time zones for Madrid and Ho Chi Minh City with their offsets."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/codes.go#tables/text-column/text-formatting-team]{meta='title="admin/codes.go"'}

If the browser doesn't recognize a code, the cell shows the stored value.

## Fitting long text

By default, text stays on one line. You may limit a note to its first 60 characters using :rust[`limit`]:go[`Limit`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/14]{meta='preview="A delivery note cut short after 60 characters and a shorter note shown in full."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

To stop at a word boundary, use :rust[`words`]:go[`Words`] instead. Hovering over shortened text shows the full value:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/15]{meta='preview="The first twelve words of a delivery note followed by an ellipsis."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

If your team needs to read the whole note, let it continue onto another line using :rust[`wrap`]:go[`Wrap`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/16]{meta='preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

To allow wrapping up to a certain number of lines, use :rust[`line_clamp`]:go[`LineClamp`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/17]{meta='preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

All three limits must be positive, and a cell may show up to 255 lines.

### Changing the size, weight and font

The table uses small text by default. To fit a product code into less space, you may change its :rust[`size`]:go[`Size`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/18]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

Use :rust[`weight`]:go[`Weight`] to draw attention to the product name:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/19]{meta='preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

If your team compares codes, a monospace font can help them spot a single different character. Choose one using :rust[`font_family`]:go[`FontFamily`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/20]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

## Showing a list

By default, the column separates items with commas. Use :rust[`list`]:go[`List`] to put each item on its own line:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-18]{meta='preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-18]{meta='title="admin/products.go"'}

To put a bullet before each item, use :rust[`bulleted`]:go[`Bulleted`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-19]{meta='preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-19]{meta='title="admin/products.go"'}

If you store the items in one string, pass the text between them to :rust[`separator`]:go[`Separator`]. Here, each part of a delivery note gets a badge:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-22]{meta='preview="A Notes column with Leave at the front desk and Ring the bell twice in two gray badges, and dashes for the other orders."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-22]{meta='title="admin/orders.go"'}

### Limiting the number of items

You may show just the first few items using :rust[`limit_list`]:go[`LimitList`]. Pass a positive number and Halogen counts how many items are left:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-20]{meta='preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-20]{meta='title="admin/products.go"'}

To let users reveal the remaining items and hide them again, use :rust[`expandable_limited_list`]:go[`ExpandableLimitedList`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-21]{meta='preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-21]{meta='title="admin/products.go"'}

## Showing formatted text

If your notes are written in Markdown, the :rust[`markdown`]:go[`Markdown`] method turns them into HTML on the server:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-23]{meta='preview="Delivery notes with front desk in bold and twice in italics."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-23]{meta='title="admin/orders.go"'}

If the field already holds HTML, use :rust[`html`]:go[`HTML`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-24]{meta='preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-24]{meta='title="admin/products.go"'}

In both cases, the server keeps only the HTML allowed by the rich editor before sending it to the browser.

## Searching and sorting text

You may include a name in the table's [search](searching.md) using :rust[`searchable`]:go[`Searchable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/5]{meta='preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

By default, the search [ignores case and accents](searching.md#accents-and-capital-letters). If they distinguish one product code from another, use :rust[`without_search_folding`]:go[`WithoutSearchFolding`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/6]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

To give a column a search box of its own, use :rust[`searchable_individually`]:go[`SearchableIndividually`]. The column still takes part in the table's search:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/7]{meta='preview="An Email column with both customers’ addresses under the list’s search box and a Search Email box of its own."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

If you want to search a phone number only from its own box, add :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/8]{meta='preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

### Sorting codes

By default, text sorts alphabetically, with upper and lower case together. To distinguish them when [sorting](columns.md#sorting-and-searching) a code, use :rust[`sort_collation`]:go[`SortCollation`] with binary collation:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/4]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

### Showing translated text

Use :rust[`translatable`]:go[`Translatable`] to show a [translated field](../forms/translatable-fields.md) in the content language your team selects above the table:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/translated]{meta='preview="A Summary column with a Spanish translation and an English fallback marked en."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/translated]{meta='title="admin/columns.go"'}

Configure the panel's content locales and a translation driver that handles the field. Halogen checks both when the panel registers. If the driver falls back to another language, the cell names that language.

If you enable sorting, Halogen sorts by the selected language. A search checks both the selected language and the fallback.

## Adding a tooltip

To explain what a total includes, you may give every cell the same :rust[`tooltip`]:go[`Tooltip`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/23]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

If the explanation varies by order, use :rust[`tooltip_with`]:go[`TooltipFunc`]. Here, an order without a note has no tooltip:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/29]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

## Copying a value

The :rust[`copyable`]:go[`Copyable`] method puts a copy button beside the value. For example, your team may need a product code to look up a shipment:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/22]{meta='preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

To let someone select the text without opening the record, use :rust[`without_click`]:go[`WithoutClick`]:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/33]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

## Running an action from a cell

The :rust[`action`]:go[`Action`] method lets a click on a cell run a [record action](../actions/index.md). Here, clicking the status lets a member of staff mark an order as shipped:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/32]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

The action must also be one of the resource's :rust[`record_actions`]:go[`RecordActions`]:

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/3]{meta='title="admin/order_pages.go"'}

If the action isn't available on a row, clicking the cell does what clicking the row usually does.

## Available methods

A text column also has the [methods that columns share](columns.md). See [relationship columns](relationship-columns.md) for the methods that read related records, calculate a value or load values for a page.

| Option | Rust | Go | Does |
|---|---|---|---|
| Value | `TextColumn::new` | `NewTextColumn` | Read a field from the record. |
| Second line | `description`, `description_with` | `Description`, `DescriptionFunc` | Show another field or a description for this row. |
| Affixes | `prefix`, `suffix` | `Prefix`, `Suffix` | Put text before or after a value. |
| Missing values | `placeholder`, `default` | `Placeholder`, `Default` | Show muted text or format a fallback. |
| Badge | `badge` | `Badge` | Put a badge around the value. |
| Labels | `labels` | `Labels`, `EnumLabels`, `ValueLabel` | Name the stored values. |
| Colors | `color`, `colors`, `color_with` | `Color`, `Colors`, `EnumColors`, `ValueColor`, `ColorFunc` | Use one color, a color per value or a function. |
| Icon | `icon`, `icon_with` | `Icon`, `IconFunc` | Show an icon before the text. |
| Numbers | `numeric`, `money` | `Numeric`, `Money` | Set decimal places or a currency. |
| Scale | `divide_by`, `compact` | `DivideBy`, `Compact` | Change units or shorten large numbers. |
| Locale | `locale` | `Locale` | Choose a number format by language tag. |
| Dates | `date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | Show a date, time, both or a relative time. |
| Detail | `date_style`, `time_style` | `DateStyle`, `TimeStyle` | Set the length of each part. |
| Time on hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | Show a second format on hover or focus. |
| Time zone | `timezone` | `Timezone` | Use a named zone for timestamps. |
| Phone numbers | `phone` | `Phone` | Group a phone number and link it to a call. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | Show names in place of codes. |
| Length | `limit`, `words` | `Limit`, `Words` | Cut after a number of characters or words. |
| Lines | `wrap`, `line_clamp` | `Wrap`, `LineClamp` | Wrap freely or up to a line count. |
| Type | `size`, `weight`, `font_family` | `Size`, `Weight`, `FontFamily` | Choose the size, weight and font. |
| Items | `list`, `bulleted`, `separator` | `List`, `Bulleted`, `Separator` | Put items on separate lines, add bullets or split text. |
| Long lists | `limit_list`, `expandable_limited_list` | `LimitList`, `ExpandableLimitedList` | Count the remaining items or let users reveal them. |
| Rich text | `markdown`, `html` | `Markdown`, `HTML` | Show sanitized Markdown or HTML. |
| Search | `without_search_folding`, `searchable_individually`, `without_global_search` | `WithoutSearchFolding`, `SearchableIndividually`, `WithoutGlobalSearch` | Keep case and accents or use a separate search box. |
| Order | `sort_collation` | `SortCollation` | Choose how the database compares text. |
| Translation | `translatable` | `Translatable` | Read a translation in the selected language. |
| Help | `tooltip`, `tooltip_with` | `Tooltip`, `TooltipFunc` | Explain a value on hover or focus. |
| Clipboard | `copyable` | `Copyable` | Add a copy button. |
| Click | `action`, `without_click` | `Action`, `WithoutClick` | Run an action or leave the click to the browser. |
