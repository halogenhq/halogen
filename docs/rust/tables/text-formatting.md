---
title: TextColumn formatting
description: Format typed text-column values as dates, times, numbers, currencies, the names of codes, lists and sanitized rich text.
type: reference
related:
  - tables/text-column
  - tables/column-basics
  - panels/languages
  - testing/tables
prerequisites:
  - tables
filament: TextColumn
---

Use [`TextColumn`](text-column.md) to show dates, times, amounts, the names of codes, lists and rich text in a format that suits each value.

## Usage

Import `Table` and `TextColumn` from `halogen::table` and `Product` from `crate::models`. The function takes and returns `Table<Product>`, and its single column shows `Product::price` in US dollars.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/1]{meta='title="src/admin/resources/products.rs" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

**Binds to:** stored, related, aggregated or computed column values.

**Compiles only on:** the value's type for each format.

- `time` and `time_style` need a `Timestamp`, `civil::DateTime` or `civil::Time`.
- The other date setters need a `Timestamp`, `civil::Date` or `civil::DateTime`.
- Amounts need a number, and separators and rich content need text.
- The names of codes need text or a list of it.
- The list layouts need a list, or a [relationship column](relationship-columns.md#textcolumnrelationship) whose relation may relate several records.

A nullable value keeps the options of its type. See the [rejected date example](text-column.md#usage).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Calendar date](#date) | `date` | None | Shows the calendar day. |
| [Date and time](#date_time) | `date_time` | None | Shows the date and the clock time. |
| [Clock time](#time) | `time` | None | Shows a timestamp's time, or a time of day. |
| [Relative time](#since) | `since` | None | Shows the time elapsed or remaining. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Chooses the date's level of detail. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Chooses the clock's precision. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | None | Shows the calendar date on hover. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | None | Shows the full timestamp on hover. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | None | Shows the timestamp's time on hover. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | None | Shows the relative time on hover. |
| [Time zone](#timezone) | `timezone` | IANA zone | Shows an instant in a chosen zone. |
| [Decimal places](#numeric) | `numeric` | `u8` decimals | Sets the digits after the decimal separator. |
| [Currency](#money) | `money` | ISO 4217 code | Formats an amount in a currency. |
| [Value divisor](#divide_by) | `divide_by` | `u32` | Divides the number before it shows. |
| [Formatting locale](#locale) | `locale` | BCP 47 tag | Overrides the number's conventions. |
| [Compact notation](#compact) | `compact` | None | Shortens large quantities. |
| [Names of codes](#country_name) | `country_name`, `currency_name`, `language_name`, `time_zone_name` | None | Shows the names of a standard's codes. |
| [Lines of values](#list) | `list` | None | Puts each item on a line. |
| [Bullet points](#bulleted) | `bulleted` | None | Adds a bullet to each item. |
| [Visible item limit](#limit_list) | `limit_list` | `u32` | Shows the first few items and a count. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | None | Lets users show the rest. |
| [Text separator](#separator) | `separator` | `impl Into<String>` | Splits text into items. |
| [Markdown](#markdown) | `markdown` | None | Converts Markdown to sanitized HTML. |
| [HTML](#html) | `html` | None | Shows sanitized rich text. |

For a column's place, see [Column basics](column-basics.md). For labels, badges and text limits, see [TextColumn](text-column.md#text).

## Dates and times

### Calendar date [#date]

In the customer table's column tuple, `TextColumn::date` shows the day a customer joined. A timestamp follows the request's time zone, and the locale decides the date's format.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/2]{meta='preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date)

### Date and time [#date_time]

For the placement timestamp, `date_time()` shows the day and the time. A nullable column can take a [placeholder](text-column.md#placeholder) for a missing value.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/3]{meta='preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time)

### Clock time [#time]

`time()` shows a time without a date, and leaves out the seconds. When the day shows in a [group heading](grouping.md#group-by-day), show the clock alone on each order. The request's time zone decides a timestamp's time, and the locale the clock's notation.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/4]{meta='preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."'}

On a `civil::Time` column, such as the `Order::deliver_after` that a [TimePicker](../../forms/date-time-picker.md#time-picker) fills, `time()` shows the time of day. It has no date and no time zone, so every viewer sees the time that the column holds, in their own locale: `18:30:00` reads 6:30 PM in `en` and 18:30 in `vi`. Without `time()`, the cell shows the stored `18:30:00`.

A `civil::Date` has no time of day, so `time()` doesn't compile on one, and the compiler's note points to [`date()`](#date).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time)

### Relative time [#since]

`since()` gives the distance between the placement and the moment the page renders, such as **3 days ago**. Its tooltip gives the date and the time.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/5]{meta='preview="A Placed at column giving each order’s placement as relative time, counted back from today."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since)

### Date detail [#date_style]

Import `DateStyle` from `halogen::table`, and choose `Short`, `Medium`, `Long` or `Full`. The date is `Medium` unless `date_style` sets another. In English, `Long` spells out the placement's month.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/6]{meta='preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_style)

### Time detail [#time_style]

`time_style` takes the same `DateStyle`, for the time of `time()` and `date_time()`. `Short`, the default, leaves out the seconds, and `Medium` adds them to the order's timestamp.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/7]{meta='preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."'}

On a time of day, `Medium` writes `18:30:15` as 6:30:15 PM. `Long` and `Full` write the same, since a time of day has no time zone to name. `time_style` compiles on the columns that [`time()`](#time) takes, so a `civil::Date` column refuses it.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

The cell keeps the relative placement time. On hover or keyboard focus, `date_tooltip()` shows the calendar date alone. A column has one date tooltip, so a later tooltip setter replaces it.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/8]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

`date_time_tooltip()` shows both parts of the timestamp beside the relative value.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/9]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

When the cell shows the placement's date, `time_tooltip()` lets staff check the timestamp's time without widening the column.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/10]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

`since_tooltip()` turns the arrangement around. The cell shows the placement's date and time, and the tooltip how long the order has waited.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/11]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since_tooltip)

### Time zone [#timezone]

Give `timezone` an IANA zone to show the shipment times in one place for every user. An order without a shipment time stays empty.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/12]{meta='preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."'}

An unknown zone panics as the table is built. A calendar date and a wall time have no instant to shift, so a zone on a `civil::Date` or `civil::DateTime` column panics too. A `civil::Time` column doesn't compile with `timezone`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.timezone)

## Numbers

### Decimal places [#numeric]

For a stock count, `numeric(0)` shows whole units, with the locale's separators. A numeric column aligns at the end unless `alignment` sets another place.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/13]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.numeric)

### Currency [#money]

`money` takes a three-letter ISO 4217 code, which Halogen uppercases. Any other value panics as the table is built. The currency sets the decimal places, unless `numeric` sets others.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/14]{meta='preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.money)

### Value divisor [#divide_by]

`divide_by` divides the value before it's formatted. This stock column divides the units by 12 and shows one decimal place, so a stock of 25 reads **2.1 dozen**.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/15]{meta='preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."'}

Exports divide by the same number. A divisor of 0 panics, so the panel fails to boot.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.divide_by)

### Formatting locale [#locale]

For totals in euros, `money("EUR")` picks the currency and `locale("de-DE")` the German separators and the currency's place. Neither converts the amount or translates the header.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/16]{meta='preview="A Total column in euros written the German way: 378,00 €, 129,00 € and 64,50 €."'}

`locale` takes a BCP 47 tag. A malformed tag panics as the table is built.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.locale)

### Compact notation [#compact]

`compact()` uses the locale's short forms for large quantities. Leave it out when staff need the exact stock count.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/17]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.compact)

## Names of codes [#country_name]

Over a column that holds the codes of a standard, these formatters show each code's name in the viewer's language. The codes are those that a [select of codes](../../forms/select.md#codes-of-a-standard) writes, and a value that the browser has no name for shows as it is. The column still sorts and searches by the code, as an export writes it. They need a column of text or a list of it, such as `Json<Vec<String>>`, or an `Option` of one.

| Method | Reads | Shows in English |
|---|---|---|
| `country_name` | An ISO 3166-1 country code, `US` | United States |
| `currency_name` | An ISO 4217 currency code, `USD` | US Dollar (USD) |
| `language_name` | A BCP 47 language tag, `es` | Spanish |
| `time_zone_name` | An IANA time zone, `Asia/Tokyo` | Asia/Tokyo (GMT+9) |

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/country-name]{meta='preview="A Country column with United States and United Kingdom for the stored codes US and GB."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.country_name)

## Lists

A list is a column that holds one, such as `Json<Vec<String>>`, a computed column that returns one, or a [relationship column](relationship-columns.md#textcolumnrelationship) over a relation to several records, as `TextColumn::relationship(Product::tags, Tag::name)`, which shows a value of each.

### Lines of values [#list]

A list separates its items with commas. In the products table, `list()` puts each image path on its own line under **Files**. To show the photos themselves, use [ImageColumn](image-column.md).

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/18]{meta='preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.list)

### Bullet points [#bulleted]

`bulleted()` puts a bullet before each path, one per line.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/19]{meta='preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.bulleted)

### Visible item limit [#limit_list]

`limit_list(2)` shows two items. A product with three paths shows the first two and a count of one more, and the server still sends the whole list. A limit of 0 panics, so the panel fails to boot.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/20]{meta='preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit_list)

### List expansion [#expandable_limited_list]

`expandable_limited_list()` lets users show and hide the other paths, from the values already on the page.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/21]{meta='preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.expandable_limited_list)

### Text separator [#separator]

`separator` splits stored text into items. Here each semicolon in the order's notes starts another badge. Halogen trims the pieces and skips the empty ones, and the notes stay one text on the model.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/22]{meta='preview="A Notes column with 10263’s delivery note split at its semicolon into two gray badges, each cut at the column’s width, and dashes for the other orders."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.separator)

## Markdown and HTML

### Markdown

`markdown()` suits order notes written in Markdown. The server converts them to HTML and applies the rich editor's allow-list, which removes scripts and unsafe attributes. The notes' cell shows two lines at most.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/23]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.markdown)

### HTML

For product descriptions from the rich editor, `html()` sanitizes the HTML on the server and `line_clamp(3)` limits its height. Rich content can hold links of its own, so a click in the cell doesn't open the row.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_formatting.rs#tables/text-formatting/24]{meta='preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.html)

## Testing

The test imports `app::admin::resources::OrderResource` and checks that the signed-in user receives the total column. `assert_table_column_exists` checks the declaration.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/text_formatting.rs#tables/text-formatting/25]{meta='title="tests/tables.rs"'}

Use [table assertions](../testing/tables.md) for the raw decimal strings and timestamps of the records. Check the currency's separators, the time's precision and a list's expansion in a browser.

## See also

- How-to: [Time zones and formatting](../../panels/languages.md#time-zones)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Explanation: [The schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test tables](../testing/tables.md)
