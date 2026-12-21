---
title: TextColumn formatting
description: Format text-column values as dates, times, numbers, currencies, lists and sanitized rich text, each checked against its value's type at boot.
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

The function takes the product probe and returns the products table. Its single column shows `Price` in US dollars.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/1]{meta='title="admin/products.go"'}

**Binds to:** stored, related, aggregated or computed values, from `table.NewTextColumn`, `table.NewRelationshipTextColumn`, `table.NewComputedTextColumn`, `table.NewSumTextColumn` and the other constructors of [relationship columns](relationship-columns.md).

**Checked at boot:** the value's type for each format. A stored column's type is its field's. A relationship column's is its related column's, or a list of it for a relationship to several records. A computed column's is the type that its function returns.

- The date setters need a `time.Time` or a `date.Date`.
- `Time` also takes a string that holds a time of day, with `TimeStyle` beside it. Both refuse a `date.Date`.
- `Timezone` needs a `time.Time`.
- `Bulleted` and `ExpandableLimitedList` need a list.
- `Separator`, `Markdown`, `HTML` and `Words` need text.
- The names of codes need text or a list of it.

A pointer to any of those keeps its options. A computed column that returns `any` takes none of them. For `table.NewComputedTextColumn("contact", func(c *models.Customer) any { return c.Email }).Markdown()` as the first column of Shop's customers, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the contact column, whose type is interface {}, holds no text, which Markdown, HTML, Words and Separator show
```

Return the value's own type, `string` here. See the [rejected date example](text-column.md#usage).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Calendar date](#date) | `Date` | None | Shows the calendar day. |
| [Date and time](#date_time) | `DateTime` | None | Shows the date and the clock time. |
| [Clock time](#time) | `Time` | None | Shows a timestamp's time, or a time of day. |
| [Relative time](#since) | `Since` | None | Shows the time elapsed or remaining. |
| [Date detail](#date_style) | `DateStyle` | `schema.DateStyle` | Chooses the date's level of detail. |
| [Time detail](#time_style) | `TimeStyle` | `schema.DateStyle` | Chooses the clock's precision. |
| [Calendar date tooltip](#date_tooltip) | `DateTooltip` | None | Shows the calendar date on hover. |
| [Date and time tooltip](#date_time_tooltip) | `DateTimeTooltip` | None | Shows the full timestamp on hover. |
| [Clock time tooltip](#time_tooltip) | `TimeTooltip` | None | Shows the timestamp's time on hover. |
| [Relative time tooltip](#since_tooltip) | `SinceTooltip` | None | Shows the relative time on hover. |
| [Time zone](#timezone) | `Timezone` | IANA zone | Shows an instant in a chosen zone. |
| [Decimal places](#numeric) | `Numeric` | `int` decimals | Sets the digits after the decimal separator. |
| [Currency](#money) | `Money` | ISO 4217 code | Formats an amount in a currency. |
| [Value divisor](#divide_by) | `DivideBy` | `int64` | Divides the number before it shows. |
| [Formatting locale](#locale) | `Locale` | BCP 47 tag | Overrides the number's conventions. |
| [Compact notation](#compact) | `Compact` | None | Shortens large quantities. |
| [Names of codes](#country_name) | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | None | Shows the names of a standard's codes. |
| [Lines of values](#list) | `List` | None | Puts each item on a line. |
| [Bullet points](#bulleted) | `Bulleted` | None | Adds a bullet to each item. |
| [Visible item limit](#limit_list) | `LimitList` | `int` | Shows the first few items and a count. |
| [List expansion](#expandable_limited_list) | `ExpandableLimitedList` | None | Lets users show the rest. |
| [Text separator](#separator) | `Separator` | `string` | Splits text into items. |
| [Markdown](#markdown) | `Markdown` | None | Converts Markdown to sanitized HTML. |
| [HTML](#html) | `HTML` | None | Shows sanitized rich text. |

For labels, badges and text limits, see [TextColumn](text-column.md#text). The setters that every column shares are in the [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn).

## Dates and times

### Calendar date [#date]

On the customers table, `Date` shows the day a customer joined. A timestamp follows the request's time zone, which the panel's `Timezone` or `TimezoneFunc` chooses. The locale decides the date's format.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/customers.go#tables/text-formatting/2]{meta='title="admin/customers.go"'}

[`TextColumn.Date` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Date)

### Date and time [#date_time]

For the placement timestamp, `DateTime` shows the day and the time. A nullable field can take a [placeholder](text-column.md#placeholder) for a missing value.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/3]{meta='title="admin/orders.go"'}

[`TextColumn.DateTime` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTime)

### Clock time [#time]

`Time` shows a time without a date, and leaves out the seconds. When the day shows in a [group heading](grouping.md#group-by-day), show the clock alone on each order. The request's time zone decides a timestamp's time, and the locale the clock's notation.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/4]{meta='title="admin/orders.go"'}

On a string field that holds a time of day, `Time` shows that time. An order's `DeliverAfter` holds `HH:MM:SS`, as a [TimePicker](../../forms/date-time-picker.md#time-picker) writes it, and `HH:MM` reads too. A time of day has no date and no time zone, so every viewer sees the time that the field holds, in their own locale: `18:30:00` reads 6:30 PM in `en` and 18:30 in `vi`. Without `Time`, the cell shows the stored `18:30:00`.

The boot checks the field's type, not the text in it, so a value that isn't a time, such as `soon`, shows as it's stored. `Date`, `DateTime`, `Since`, `DateStyle` and the tooltips refuse a string.

A `date.Date` has no time of day, so the boot refuses `Time` on one. For `table.NewTextColumn(&c.Birthday).Time()` as the first column of Shop's customers, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the birthday column holds a date, which has no time of day that Time and TimeStyle show: show it with Date
```

Show it with [`Date`](#date).

[`TextColumn.Time` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Time)

### Relative time [#since]

`Since` gives the distance between the placement and the moment the page renders, such as **3 days ago**. Its tooltip gives the date and the time.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/5]{meta='title="admin/orders.go"'}

[`TextColumn.Since` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Since)

### Date detail [#date_style]

`DateStyle` takes `schema.DateStyleShort`, `schema.DateStyleMedium`, `schema.DateStyleLong` or `schema.DateStyleFull`. The date is medium unless `DateStyle` sets another. In English, the long style spells out the placement's month.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/6]{meta='title="admin/orders.go"'}

[`TextColumn.DateStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateStyle)

### Time detail [#time_style]

`TimeStyle` takes the same `schema.DateStyle`, for the time of `Time` and `DateTime`. The short style, the default, leaves out the seconds, and `schema.DateStyleMedium` adds them to the order's timestamp.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/7]{meta='title="admin/orders.go"'}

On a time of day, the medium style writes `18:30:15` as 6:30:15 PM. `schema.DateStyleLong` and `schema.DateStyleFull` write the same, since a time of day has no time zone to name. On a string, `TimeStyle` needs `Time`, and on a `date.Date` the boot refuses it with the error of [`Time`](#time).

[`TextColumn.TimeStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TimeStyle)

### Calendar date tooltip [#date_tooltip]

The cell keeps the relative placement time. On hover or keyboard focus, `DateTooltip` shows the calendar date alone. A column has one date tooltip, so a later tooltip setter replaces it.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/8]{meta='title="admin/orders.go"'}

[`TextColumn.DateTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTooltip)

### Date and time tooltip [#date_time_tooltip]

`DateTimeTooltip` shows both parts of the timestamp beside the relative value.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/9]{meta='title="admin/orders.go"'}

[`TextColumn.DateTimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DateTimeTooltip)

### Clock time tooltip [#time_tooltip]

When the cell shows the placement's date, `TimeTooltip` lets staff check the timestamp's time without widening the column.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/10]{meta='title="admin/orders.go"'}

[`TextColumn.TimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TimeTooltip)

### Relative time tooltip [#since_tooltip]

`SinceTooltip` turns the arrangement around. The cell shows the placement's date and time, and the tooltip how long the order has waited.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/11]{meta='title="admin/orders.go"'}

[`TextColumn.SinceTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SinceTooltip)

### Time zone [#timezone]

Give `Timezone` an IANA zone to show the shipment times in one place for every user. An order without a shipment time stays empty.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/12]{meta='title="admin/orders.go"'}

An unknown zone stops the boot. A `date.Date` has no instant to shift, so it refuses `Timezone` too. For `table.NewTextColumn(&c.Birthday).Date().Timezone("Europe/Berlin")` on Shop's customers, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the table's column 1: the birthday column holds a date, which no time zone shifts: drop Timezone
```

Any other type but a `time.Time`, such as a string that holds a time of day, fails with `shows a time in a time zone, which only a time.Time column holds`.

[`TextColumn.Timezone` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Timezone)

## Numbers

### Decimal places [#numeric]

For a stock count, `Numeric(0)` shows whole units, with the locale's separators. A numeric column aligns at the end unless `Alignment` sets another place.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/13]{meta='title="admin/products.go"'}

[`TextColumn.Numeric` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Numeric)

### Currency [#money]

`Money` takes a three-letter ISO 4217 code, which Halogen uppercases. Any other value stops the boot. The currency sets the decimal places, unless `Numeric` sets others.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/14]{meta='title="admin/products.go"'}

[`TextColumn.Money` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Money)

### Value divisor [#divide_by]

`DivideBy` divides the value before it's formatted. This stock column divides the units by 12 and shows one decimal place, so a stock of 25 reads **2.1 dozen**.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/15]{meta='title="admin/products.go"'}

Exports divide by the same number. A divisor of 0 or below stops the boot.

[`TextColumn.DivideBy` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DivideBy)

### Formatting locale [#locale]

For totals in euros, `Money("EUR")` picks the currency and `Locale("de-DE")` the German separators and the currency's place. Neither converts the amount or translates the header.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/16]{meta='title="admin/orders.go"'}

`Locale` takes a BCP 47 tag. A malformed tag stops the boot.

[`TextColumn.Locale` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Locale)

### Compact notation [#compact]

`Compact` uses the locale's short forms for large quantities. Leave it out when staff need the exact stock count.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/17]{meta='title="admin/products.go"'}

[`TextColumn.Compact` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Compact)

## Names of codes [#country_name]

Over a column that holds the codes of a standard, these formatters show each code's name in the viewer's language. The codes are those that a [select of codes](../../forms/select.md#codes-of-a-standard) writes, and a value that the browser has no name for shows as it is. The column still sorts and searches by the code, as an export writes it. They need text or a list of it, and any other type stops the boot.

| Method | Reads | Shows in English |
|---|---|---|
| `CountryName` | An ISO 3166-1 country code, `US` | United States |
| `CurrencyName` | An ISO 4217 currency code, `USD` | US Dollar (USD) |
| `LanguageName` | A BCP 47 language tag, `es` | Spanish |
| `TimeZoneName` | An IANA time zone, `Asia/Tokyo` | Asia/Tokyo (GMT+9) |

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/customers.go#tables/text-formatting/country-name]{meta='title="admin/customers.go"'}

[`TextColumn.CountryName` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.CountryName)

## Lists

A list is a field that holds one, such as `[]string` or `db.JSON[[]string]`, a computed column that returns one, or a [relationship column](relationship-columns.md#textcolumnrelationship) over a relationship to several records, which shows a value of each.

### Lines of values [#list]

A list separates its items with commas. In the products table, `List` puts each image path on its own line under **Files**. To show the photos themselves, use [ImageColumn](image-column.md).

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/18]{meta='title="admin/products.go"'}

[`TextColumn.List` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.List)

### Bullet points [#bulleted]

`Bulleted` puts a bullet before each path, one per line.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/19]{meta='title="admin/products.go"'}

[`TextColumn.Bulleted` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Bulleted)

### Visible item limit [#limit_list]

`LimitList(2)` shows two items. A product with three paths shows the first two and a count of one more, and the server still sends the whole list. A limit below 1 stops the boot.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/20]{meta='title="admin/products.go"'}

[`TextColumn.LimitList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.LimitList)

### List expansion [#expandable_limited_list]

`ExpandableLimitedList` lets users show and hide the other paths, from the values already on the page.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/21]{meta='title="admin/products.go"'}

[`TextColumn.ExpandableLimitedList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ExpandableLimitedList)

### Text separator [#separator]

`Separator` splits stored text into items. Here each semicolon in the order's notes starts another badge. Halogen trims the pieces and skips the empty ones, and the notes stay one text on the model.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/22]{meta='title="admin/orders.go"'}

[`TextColumn.Separator` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Separator)

## Markdown and HTML

### Markdown

`Markdown` suits order notes written in Markdown. The server converts them to HTML and applies the rich editor's allow-list, which removes scripts and unsafe attributes. The notes' cell shows two lines at most.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/orders.go#tables/text-formatting/23]{meta='title="admin/orders.go"'}

[`TextColumn.Markdown` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Markdown)

### HTML

For product descriptions from the rich editor, `HTML` sanitizes the HTML on the server and `LineClamp(3)` limits its height. Rich content can hold links of its own, so a click in the cell doesn't open the row.

::include[../../../go/examples/shop/docs/tables/text-formatting/admin/products.go#tables/text-formatting/24]{meta='title="admin/products.go"'}

[`TextColumn.HTML` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.HTML)

## Testing

The test reads Shop's orders list as the signed-in user and checks that it receives the total column. `AssertTableColumnExists` checks the declaration.

::include[../../../go/examples/shop/docs/tables/text-formatting/tests/orders_test.go#tables/text-formatting/25]{meta='title="tests/orders_test.go"'}

Use [table assertions](../testing/tables.md) for the raw decimal strings and timestamps of the records. Check the currency's separators, the time's precision and a list's expansion in a browser.

## See also

- How-to: [Time zones and formatting](../../panels/languages.md#time-zones)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Explanation: [The schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test tables](../testing/tables.md)
