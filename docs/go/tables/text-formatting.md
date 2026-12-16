---
title: TextColumn formatting
description: Format text-column values as dates, times, numbers, currencies, lists and sanitized rich text, each checked against its field's type at boot.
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

The function takes the product probe and returns the products table. Its single column displays `Price` in US dollars.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/1]{meta='title="admin/products.go"'}

**Binds to:** stored, related, aggregated or computed values, from `table.NewTextColumn`, `table.NewRelationshipTextColumn`, `table.NewSumTextColumn` and the other constructors of [relationship columns](relationship-columns.md).

**Checked at boot:** the field's type for each format. Dates need a `time.Time` or a `date.Date`, and a time zone a `time.Time`. Bullets and list expansion need a list, and separators, Markdown and HTML need text. A pointer to any of those keeps its options. A computed column's value has no type for the boot to read, so the boot skips its type checks. See the [rejected date example](text-column.md#usage).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Calendar date](#date) | `Date` | None | Shows the calendar day. |
| [Date and time](#date_time) | `DateTime` | None | Combines the date and clock time. |
| [Clock time](#time) | `Time` | None | Shows the time alone. |
| [Relative time](#since) | `Since` | None | Expresses elapsed or remaining time. |
| [Date detail](#date_style) | `DateStyle` | `schema.DateStyle` | Chooses the date's level of detail. |
| [Time detail](#time_style) | `TimeStyle` | `schema.DateStyle` | Controls clock precision. |
| [Calendar date tooltip](#date_tooltip) | `DateTooltip` | None | Reveals the calendar date. |
| [Date and time tooltip](#date_time_tooltip) | `DateTimeTooltip` | None | Reveals the full timestamp. |
| [Clock time tooltip](#time_tooltip) | `TimeTooltip` | None | Reveals the time of day. |
| [Relative time tooltip](#since_tooltip) | `SinceTooltip` | None | Reveals the relative time. |
| [Time zone](#timezone) | `Timezone` | IANA zone | Displays an instant in a chosen zone. |
| [Decimal places](#numeric) | `Numeric` | `int` decimals | Sets the digits after the decimal separator. |
| [Currency](#money) | `Money` | ISO 4217 code | Formats an amount in a currency. |
| [Value divisor](#divide_by) | `DivideBy` | `int64` | Scales numbers before formatting. |
| [Formatting locale](#locale) | `Locale` | BCP 47 tag | Overrides numeric conventions. |
| [Compact notation](#compact) | `Compact` | None | Abbreviates large quantities. |
| [Lines of values](#list) | `List` | None | Places each item on a line. |
| [Bullet points](#bulleted) | `Bulleted` | None | Adds a bullet to each item. |
| [Visible item limit](#limit_list) | `LimitList` | `int` | Shows the first few items and a count. |
| [List expansion](#expandable_limited_list) | `ExpandableLimitedList` | None | Lets users reveal the rest. |
| [Text separator](#separator) | `Separator` | `string` | Splits text into display items. |
| [Markdown](#markdown) | `Markdown` | None | Converts Markdown to sanitized HTML. |
| [HTML](#html) | `HTML` | None | Displays sanitized rich text. |

For labels, badges and text limits, see [TextColumn](text-column.md#text). The setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn).

## Dates and times

### Calendar date [#date]

On the customers table, `Date` shows the day a customer joined. Timestamps follow the request's time zone, which the panel's `Timezone` or `TimezoneFunc` chooses. The locale determines the date format.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/customers.go#tables/text-formatting/2]{meta='title="admin/customers.go"'}

[`TextColumn.Date` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Date)

### Date and time [#date_time]

For the placement timestamp, `DateTime` shows both the day and the time. On a nullable field you can supply a [placeholder](text-column.md#placeholder) for missing values.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/3]{meta='title="admin/orders.go"'}

[`TextColumn.DateTime` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTime)

### Clock time [#time]

If the day appears in a [group heading](grouping.md#group-by-day), show the clock alone on each order. The locale determines the clock notation.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/4]{meta='title="admin/orders.go"'}

[`TextColumn.Time` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Time)

### Relative time [#since]

`Since` describes the distance between placement and the time the page renders, such as **3 days ago**. The tooltip gives the absolute date and time.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/5]{meta='title="admin/orders.go"'}

[`TextColumn.Since` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Since)

### Date detail [#date_style]

`DateStyle` takes `schema.DateStyleShort`, `schema.DateStyleMedium`, `schema.DateStyleLong` or `schema.DateStyleFull`. The date defaults to medium. In English, the long style spells out the placement month.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/6]{meta='title="admin/orders.go"'}

[`TextColumn.DateStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateStyle)

### Time detail [#time_style]

`TimeStyle` takes the same `schema.DateStyle`. The default short style omits seconds. Use `schema.DateStyleMedium` to include seconds in the order timestamp.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/7]{meta='title="admin/orders.go"'}

[`TextColumn.TimeStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TimeStyle)

### Calendar date tooltip [#date_tooltip]

Keep relative placement time in the cell. On hover or keyboard focus, `DateTooltip` shows the calendar date alone.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/8]{meta='title="admin/orders.go"'}

[`TextColumn.DateTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTooltip)

### Date and time tooltip [#date_time_tooltip]

Use `DateTimeTooltip` to show both parts of the absolute timestamp beside the relative value.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/9]{meta='title="admin/orders.go"'}

[`TextColumn.DateTimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTimeTooltip)

### Clock time tooltip [#time_tooltip]

When the cell shows the placement date, `TimeTooltip` lets users check the time without widening the column.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/10]{meta='title="admin/orders.go"'}

[`TextColumn.TimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TimeTooltip)

### Relative time tooltip [#since_tooltip]

Reverse the arrangement with `SinceTooltip`. The cell shows the exact placement date and time. The tooltip tells staff how long the order has been waiting since placement.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/11]{meta='title="admin/orders.go"'}

[`TextColumn.SinceTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SinceTooltip)

### Time zone [#timezone]

Pass an IANA zone to `Timezone` to display shipment times in one location for all users. Orders without a shipment timestamp stay empty.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/12]{meta='title="admin/orders.go"'}

An unknown zone stops the boot. A `date.Date` has no instant to shift, so it rejects `Timezone` too. For `table.NewTextColumn(&c.Birthday).Date().Timezone("Europe/Berlin")` on Shop's customers, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the birthday column holds a date, which no time zone shifts: drop Timezone
```

[`TextColumn.Timezone` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Timezone)

## Numbers

### Decimal places [#numeric]

For a stock count, `Numeric(0)` displays whole units. The locale supplies the separators. Numeric columns align at the end unless you set `Alignment`.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/13]{meta='title="admin/products.go"'}

[`TextColumn.Numeric` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Numeric)

### Currency [#money]

Use `Money` with a three-letter ISO 4217 code. Halogen uppercases the code, and a value other than three ASCII letters stops the boot. The currency sets the decimal places unless you override them with `Numeric`.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/14]{meta='title="admin/products.go"'}

[`TextColumn.Money` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Money)

### Value divisor [#divide_by]

`DivideBy` scales the value before formatting. This stock column divides the unit count by 12 and displays one decimal place. A stock of 25 reads **2.1 dozen**.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/15]{meta='title="admin/products.go"'}

Exports use the same divisor. A divisor of zero or below stops the boot.

[`TextColumn.DivideBy` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DivideBy)

### Formatting locale [#locale]

For totals denominated in euros, `Money("EUR")` selects the currency and `Locale("de-DE")` selects German separators and currency placement. Neither option converts the amount or translates the header.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/16]{meta='title="admin/orders.go"'}

Use a BCP 47 tag. A malformed tag stops the boot.

[`TextColumn.Locale` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Locale)

### Compact notation [#compact]

`Compact` uses the locale's short forms for large quantities. Omit it when staff need the exact stock count.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/17]{meta='title="admin/products.go"'}

[`TextColumn.Compact` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Compact)

## Lists

### Lines of values [#list]

A list normally separates items with commas. In the products table, `List` puts each image path on its own line under **Files**. To show the photos themselves, use [ImageColumn](image-column.md).

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/18]{meta='title="admin/products.go"'}

[`TextColumn.List` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.List)

### Bullet points [#bulleted]

Use `Bulleted` to mark the start of each path. Each item occupies a separate line.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/19]{meta='title="admin/products.go"'}

[`TextColumn.Bulleted` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Bulleted)

### Visible item limit [#limit_list]

Use `LimitList(2)` for a two-item preview. A product with three paths shows the first two and a count of one more. The server sends the complete list.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/20]{meta='title="admin/products.go"'}

[`TextColumn.LimitList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.LimitList)

### List expansion [#expandable_limited_list]

Add `ExpandableLimitedList` to let users reveal and collapse the remaining paths. The control uses the values already on the page.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/21]{meta='title="admin/products.go"'}

[`TextColumn.ExpandableLimitedList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ExpandableLimitedList)

### Text separator [#separator]

`Separator` splits stored text into items for display. Here each semicolon in the order notes starts another badge. Halogen trims the pieces and skips empty ones. The notes remain a single text value on the model.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/22]{meta='title="admin/orders.go"'}

[`TextColumn.Separator` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Separator)

## Markdown and HTML

### Markdown

Use `Markdown` when order notes contain Markdown. The server converts them to HTML and applies the rich editor's allow-list, removing scripts and unsafe attributes. The notes cell shows up to two lines.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/23]{meta='title="admin/orders.go"'}

[`TextColumn.Markdown` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Markdown)

### HTML

For product descriptions from the rich editor, `HTML` sanitizes the HTML on the server and `LineClamp(3)` limits its height. Rich content can contain links of its own, so the cell doesn't inherit row navigation.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/24]{meta='title="admin/products.go"'}

[`TextColumn.HTML` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.HTML)

## Testing

The test reads Shop's orders list as the signed-in user and checks that it receives the total column. `AssertTableColumnExists` checks the declaration.

::include[../../../go/examples/shop/docs/tables/text-formatting/tests/orders_test.go#tables/text-formatting/25]{meta='title="tests/orders_test.go"'}

Use [table assertions](../testing/tables.md) for raw decimal strings and timestamps in the records. Check currency separators, time precision and list expansion in a browser.

## See also

- How-to: [Time zones and formatting](../panels/time-zones.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Explanation: [The schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test tables](../testing/tables.md)
