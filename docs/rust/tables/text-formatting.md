---
title: TextColumn formatting
description: Format typed text-column values as dates, times, numbers, currencies, lists and sanitized rich text.
type: reference
related:
  - tables/text-column
  - tables/column-basics
  - panels/time-zones
  - testing/tables
prerequisites:
  - tables
filament: TextColumn
---

Use [`TextColumn`](text-column.md) to display dates, amounts, lists and rich text in a format suited to each value.

## Usage

Import `Table` and `TextColumn` from `halogen::table` and `Product` from `crate::models`. This function takes and returns `Table<Product>`. Its single column displays `Product::price` in US dollars.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/1]{meta='title="src/admin/resources/products.rs" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

**Binds to:** stored, related, aggregated or computed column values.

**Compiles only on:** the value bound for each format. Dates require a temporal type, amounts require numbers and list layouts require lists. Separators and rich content take text. Nullable values keep the corresponding options. See the [rejected date example](text-column.md#usage).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Calendar date](#date) | `date` | None | Shows the calendar day. |
| [Date and time](#date_time) | `date_time` | None | Combines the date and clock time. |
| [Clock time](#time) | `time` | None | Shows the time alone. |
| [Relative time](#since) | `since` | None | Expresses elapsed or remaining time. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Chooses the date's level of detail. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Controls clock precision. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | None | Reveals the calendar date. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | None | Reveals the full timestamp. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | None | Reveals the time of day. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | None | Reveals the relative time. |
| [Time zone](#timezone) | `timezone` | IANA zone | Displays an instant in a chosen zone. |
| [Decimal places](#numeric) | `numeric` | `u8` decimals | Sets the digits after the decimal separator. |
| [Currency](#money) | `money` | ISO 4217 code | Formats an amount in a currency. |
| [Value divisor](#divide_by) | `divide_by` | `u32` | Scales numbers before formatting. |
| [Formatting locale](#locale) | `locale` | BCP 47 tag | Overrides numeric conventions. |
| [Compact notation](#compact) | `compact` | None | Abbreviates large quantities. |
| [Lines of values](#list) | `list` | None | Places each item on a line. |
| [Bullet points](#bulleted) | `bulleted` | None | Adds a bullet to each item. |
| [Visible item limit](#limit_list) | `limit_list` | `u32` | Shows the first few items and a count. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | None | Lets users reveal the rest. |
| [Text separator](#separator) | `separator` | `impl Into<String>` | Splits text into display items. |
| [Markdown](#markdown) | `markdown` | None | Converts Markdown to sanitized HTML. |
| [HTML](#html) | `html` | None | Displays sanitized rich text. |

For column placement, see [Column basics](column-basics.md). For labels, badges and text limits, see [TextColumn](text-column.md#text).

## Dates and times

### Calendar date [#date]

In the customer table's column tuple, use `TextColumn::date` to show the day a customer joined. Timestamps follow the request's time zone. The locale determines the date format.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/2]{meta='preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date)

### Date and time [#date_time]

For the placement timestamp, `date_time()` shows both the day and the time. On a nullable column you can supply a [placeholder](text-column.md#placeholder) for missing values.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/3]{meta='preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time)

### Clock time [#time]

If the day appears in a [group heading](grouping.md#group-by-day), show the clock alone on each order. The locale determines the clock notation.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/4]{meta='preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time)

### Relative time [#since]

`since()` describes the distance between placement and the time the page renders, such as **3 days ago**. The tooltip gives the absolute date and time.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/5]{meta='preview="A Placed at column giving each order’s placement as relative time, counted back from today."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since)

### Date detail [#date_style]

Import `DateStyle` from `halogen::table`. Choose `Short`, `Medium`, `Long` or `Full`. The date defaults to `Medium`. In English, `Long` spells out the placement month.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/6]{meta='preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_style)

### Time detail [#time_style]

`time_style` takes the same `DateStyle` type. The default `Short` omits seconds. Use `Medium` to include seconds in the order timestamp.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/7]{meta='preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

Keep relative placement time in the cell. On hover or keyboard focus, `date_tooltip()` shows the calendar date alone.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/8]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

Use `date_time_tooltip()` to specify both parts of the absolute timestamp alongside the relative value.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/9]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

When the cell shows the placement date, `time_tooltip()` lets users check the time without widening the column.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/10]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

Reverse the arrangement with `since_tooltip()`. The cell shows the exact placement date and time. The tooltip tells staff how long the order has been waiting since placement.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/11]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since_tooltip)

### Time zone [#timezone]

Pass an IANA zone to `timezone` to display shipment times in one location for all users. Orders without a shipment timestamp stay empty.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/12]{meta='preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."'}

An unknown zone fails at construction. Calendar dates and civil wall times have no instant to shift, so they also reject `timezone`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.timezone)

## Numbers

### Decimal places [#numeric]

For a stock count, `numeric(0)` displays whole units. The locale supplies the separators. Numeric columns align at the end by default.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/13]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.numeric)

### Currency [#money]

Use `money` with a three-letter ISO 4217 code. Halogen uppercases the code and rejects values other than three ASCII letters at construction. The currency sets the decimal places unless you override them with `numeric`.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/14]{meta='preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.money)

### Value divisor [#divide_by]

`divide_by` scales the value before formatting. This stock column divides the unit count by 12 and displays one decimal place. A stock of 25 reads **2.1 dozen**.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/15]{meta='preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."'}

Exports use the same divisor. A divisor of zero fails boot.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.divide_by)

### Formatting locale [#locale]

For totals denominated in euros, `money("EUR")` selects the currency and `locale("de-DE")` selects German separators and currency placement. Neither option converts the amount or translates the header.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/16]{meta='preview="A Total column in euros written the German way: 378,00 €, 129,00 € and 64,50 €."'}

Use a BCP 47 tag. A malformed tag fails during table construction.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.locale)

### Compact notation [#compact]

`compact()` uses the locale's short forms for large quantities. Omit it when staff need the exact stock count.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/17]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.compact)

## Lists

### Lines of values [#list]

A list normally separates items with commas. In the products table, `list()` puts each image path on its own line under **Files**. To show the photos themselves, use [ImageColumn](image-column.md).

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/18]{meta='preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.list)

### Bullet points [#bulleted]

Use `bulleted()` to mark the start of each path. Each item occupies a separate line.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/19]{meta='preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.bulleted)

### Visible item limit [#limit_list]

Use `limit_list(2)` for a two-item preview. A product with three paths shows the first two and a count of one more. The server sends the complete list.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/20]{meta='preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit_list)

### List expansion [#expandable_limited_list]

Add `expandable_limited_list()` to let users reveal and collapse the remaining paths. The control uses the values already on the page.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/21]{meta='preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.expandable_limited_list)

### Text separator [#separator]

`separator` splits stored text into items for display. Here each semicolon in the order notes starts another badge. Halogen trims the pieces and skips empty ones. The notes remain a single text value on the model.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/22]{meta='preview="A Notes column with 10263’s delivery note split at its semicolon into two gray badges, each cut at the column’s width, and dashes for the other orders."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.separator)

## Markdown and HTML

### Markdown

Use `markdown()` when order notes contain Markdown. The server converts them to HTML and applies the rich editor's allow-list, removing scripts and unsafe attributes. The notes cell shows up to two lines.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/23]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.markdown)

### HTML

For product descriptions from the rich editor, `html()` sanitizes the HTML on the server and `line_clamp(3)` limits its height. Rich content can contain links of its own, so the cell doesn't inherit row navigation.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/24]{meta='preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.html)

## Testing

The test imports `app::admin::resources::OrderResource` and checks that the signed-in user receives the total column. `assert_table_column_exists` checks the declaration.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/text_formatting.rs#tables/text-formatting/25]{meta='title="tests/tables.rs"'}

Use [table assertions](../testing/tables.md) for raw decimal strings and timestamps in the records. Check currency separators, time precision and list expansion in a browser.

## See also

- How-to: [Time zones and formatting](../panels/time-zones.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Explanation: [The schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test tables](../testing/tables.md)
