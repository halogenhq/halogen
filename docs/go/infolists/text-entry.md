---
title: TextEntry
description: Display text, badges, numbers, dates, lists and sanitized rich text from fields, relationships, aggregates, computed values or another service.
type: reference
related:
  - infolists/entry-basics
  - tables/text-column
  - resources/view-page
  - panels/languages
  - testing/resources
prerequisites:
  - infolists
filament: TextEntry
---

`entries.NewTextEntry` displays a read-only value from a model field, a calculation, a related record, an aggregate or another service.

## Usage

Pass `OrderInfolist` to the order resource's `Infolist` method. The order number takes a full row as a heading, the status shows as a badge and the customer's name comes through the `Customer` relationship. The placement time shows how long ago it was, with the exact time in a tooltip, and the notes take up to four lines.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/1]{meta='title="admin/orders.go"'}

**Binds to:** a field of the probe, including a pointer for a nullable column and a list such as a `db.JSON[[]string]`, a column of a relationship's records, an aggregate's field, the result of `entries.NewComputedTextEntry` and the values that `entries.NewLoadedTextEntry` reads.

**Checked at boot:** the field pointers, and the types that each formatter needs, whatever the entry reads.

- The date setters need a `time.Time` or a `date.Date`.
- `Time` also takes a string that holds a time of day, with `TimeStyle` beside it. Both refuse a `date.Date`.
- `Timezone` needs a `time.Time`.
- `Words`, `Separator`, `Markdown` and `HTML` need text.
- The names of codes need text or a list of it.
- `Bulleted` and `ExpandableLimitedList` need a list.

The type is the field's, the related column's, what a computed entry's function returns, or the value type of a loaded entry's map. The order number is a string even when it holds only digits.

The boot also refuses a count below 1 for `Limit`, `Words` and `LimitList`, a `LineClamp` outside 1 to 255, and an attachment setter without `HTML`.

<details>
<summary>A date on the order number</summary>

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/2]{meta='title="admin/orders.go"'}

With `InvalidDate` as the orders' infolist, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its infolist: the infolist's component 1: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Prefix](#prefix) | `Prefix` | `string` or an `i18n.Label` | Puts text before a value. |
| [Suffix](#suffix) | `Suffix` | `string` or an `i18n.Label` | Adds a unit or other trailing text. |
| [Visible value limit](#limit) | `Limit` | `int` | Shortens by character count. |
| [Word limit](#words) | `Words` | `int` | Stops at a word boundary. |
| [Line limit](#line_clamp) | `LineClamp` | `int` | Caps the displayed lines. |
| [Single line](#without_wrap) | `WithoutWrap` | None | Clips at the available width. |
| [Size](#size) | `Size` | `schema.TextSize` | Chooses the text size. |
| [Weight](#weight) | `Weight` | `schema.FontWeight` | Chooses the font weight. |
| [Font family](#font_family) | `FontFamily` | `schema.FontFamily` | Selects a theme font. |
| [Icon](#icon) | `Icon` | `schema.Icon` | Adds a symbol. |
| [Icon color](#icon_color) | `IconColor` | `schema.Color` | Sets the symbol's tone. |
| [Icon position](#icon_position) | `IconPosition` | `schema.IconPosition` | Places the symbol relative to the value. |
| [Clipboard copying](#copyable) | `Copyable` | None | Lets users copy the value. |
| [Badges](#badge) | `Badge` | None | Shows a badge for each item. |
| [Fallback color](#color) | `Color` | `schema.Color` | Chooses a default tone. |
| [Value colors](#colors) | `Colors` | `schema.ValueColor` pairs | Maps individual values to tones. |
| [Value labels](#labels) | `Labels` | `i18n.ValueLabel` pairs | Names stored values. |
| [Calendar date](#date) | `Date` | None | Shows the date alone. |
| [Date and time](#date_time) | `DateTime` | None | Includes both date and clock. |
| [Clock time](#time) | `Time` | None | Shows a timestamp's time, or a time of day. |
| [Relative time](#since) | `Since` | None | Describes elapsed or remaining time. |
| [Date detail](#date_style) | `DateStyle` | `schema.DateStyle` | Chooses calendar detail. |
| [Time detail](#time_style) | `TimeStyle` | `schema.DateStyle` | Chooses clock detail. |
| [Calendar date tooltip](#date_tooltip) | `DateTooltip` | None | Gives the date on hover or focus. |
| [Date and time tooltip](#date_time_tooltip) | `DateTimeTooltip` | None | Gives an absolute timestamp. |
| [Clock time tooltip](#time_tooltip) | `TimeTooltip` | None | Gives the timestamp's time. |
| [Relative time tooltip](#since_tooltip) | `SinceTooltip` | None | Shows elapsed or remaining time. |
| [Time zone](#timezone) | `Timezone` | an IANA zone | Displays a timestamp in a named zone. |
| [Decimal places](#numeric) | `Numeric` | `int` | Fixes the number of fractional digits. |
| [Currency](#money) | `Money` | an ISO 4217 code | Shows an amount in a currency. |
| [Formatting locale](#locale) | `Locale` | a BCP 47 tag | Chooses the number conventions. |
| [Names of codes](#country_name) | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | None | Shows the names of a standard's codes. |
| [Lines of values](#list) | `List` | None | Starts each item on a line. |
| [Bullet points](#bulleted) | `Bulleted` | None | Adds a bullet to each line. |
| [Visible item limit](#limit_list) | `LimitList` | `int` | Counts items beyond the visible subset. |
| [List expansion](#expandable_limited_list) | `ExpandableLimitedList` | None | Reveals or collapses remaining items. |
| [Text separator](#separator) | `Separator` | `string` | Splits a string into display items. |
| [Markdown](#markdown) | `Markdown` | None | Converts Markdown to safe HTML. |
| [HTML](#html) | `HTML` | None | Displays sanitized HTML. |
| [Attachments disk](#file_attachments_disk) | `FileAttachmentsDisk` | a disk's name | Resolves image paths in rich text. |
| [Attachments visibility](#file_attachments_visibility) | `FileAttachmentsVisibility` | `schema.FileVisibility` | Chooses public or signed image links. |

Use [entry options](entry-basics.md) for labels, grid position, access, links and actions.

## Text

Pass the entries to `entries.New`. Each formatter changes how the value looks and leaves the record's value as it is. A prefix and a suffix take words or a [catalog label](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Prefix

`Prefix` puts a number sign before an order number. The stored number stays the route key, without the sign.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/4]{meta='title="admin/orders.go"'}

[`TextEntry.Prefix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Prefix)

### Suffix

Put the leading space in `Suffix(" units")`, so the unit stands apart from the whole-number stock count.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/5]{meta='title="admin/products.go"'}

[`TextEntry.Suffix` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Suffix)

### Visible value limit [#limit]

`Limit(10)` cuts a product name after ten characters. Hover over the shortened name to read all of it. A count below 1 fails the boot with `the name entry's Limit needs at least 1 character, got 0`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/6]{meta='title="admin/products.go"'}

[`TextEntry.Limit` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Limit)

### Word limit [#words]

Use `Words` when a character limit would cut through a word. This entry shows the first two words and keeps the whole name in the tooltip. It takes text, and at least one word.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/7]{meta='title="admin/products.go"'}

[`TextEntry.Words` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Words)

### Line limit [#line_clamp]

`LineClamp` lets the text wrap up to a number of lines, from 1 to 255. These notes take one column and one visible line. The browser still receives all of the notes.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/8]{meta='title="admin/orders.go"'}

[`TextEntry.LineClamp` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.LineClamp)

### Single line [#without_wrap]

An entry wraps its text. `WithoutWrap()` keeps the value on one line and clips it at the entry's edge.

[`TextEntry.WithoutWrap` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.WithoutWrap)

### Size

The text is small unless `Size` sets another. `schema.TextSizeLG` suits a product name that heads the page.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/9]{meta='title="admin/products.go"'}

[`TextEntry.Size` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Size)

### Weight

`Weight` sets the emphasis apart from the size. The product name above uses `schema.FontWeightSemibold`.

[`TextEntry.Weight` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Weight)

### Font family [#font_family]

A monospaced SKU makes its characters easier to compare. The theme supplies the font, and `Copyable` adds a button that copies it.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/10]{meta='title="admin/products.go"'}

[`TextEntry.FontFamily` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.FontFamily)

### Icon

Pass an [icon](../../panels/branding.md#icons) to `Icon`. A map pin marks the shipping country. For an icon that your asset module provides, use `schema.CustomIcon`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/11]{meta='title="admin/orders.go"'}

[`TextEntry.Icon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Icon)

### Icon color [#icon_color]

The icon takes the muted text color. `IconColor(schema.ColorSuccess)` colors the pin and leaves the text as it is.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/12]{meta='title="admin/orders.go"'}

[`TextEntry.IconColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.IconColor)

### Icon position [#icon_position]

The icon comes before the value. `schema.IconPositionAfter` moves the pin after the country.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/13]{meta='title="admin/orders.go"'}

[`TextEntry.IconPosition` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.IconPosition)

### Clipboard copying [#copyable]

`Copyable()` puts a button beside the value, as on the [SKU](#font_family), which screen readers announce as **Copy** and the entry's label. It copies the stored value, a list's items separated by commas, and the panel confirms the copy.

[`TextEntry.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Copyable)

## Badges and colors

### Badges [#badge]

`Badge()` sets a status apart from the text around it, one badge for each item of a list. A badge is gray unless `Color` or `Colors` gives it a color. Here each status takes its words and its color from `models.OrderStatuses`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/14]{meta='title="admin/orders.go"'}

[`TextEntry.Badge` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Badge)

### Fallback color [#color]

`Color` covers the values that have no color of their own in `Colors`, and every value when there is no `Colors`. This entry shows every product name in `schema.ColorSuccess`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/15]{meta='title="admin/products.go"'}

[`TextEntry.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Color)

### Value colors [#colors]

Pass `table.ValueColor` pairs of a value and a `schema.Color` to `Colors`. A later pair replaces an earlier one for the same value. Build them from the same list as the table's, so the list and the View page share one palette.

[`TextEntry.Colors` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Colors)

### Value labels [#labels]

Pass `table.ValueLabel` pairs of a value and its words to `Labels`, or of a value and an `i18n.Label`, which each request reads in its own language. A value without a pair shows as stored, and a later pair replaces an earlier one. A value that isn't text, a number or a boolean fails the boot, in a label's pair or a color's.

[`TextEntry.Labels` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Labels)

## Dates and times

The request's locale writes dates and times. A timestamp shows in the viewer's [time zone](../../panels/languages.md#time-zones), which decides its day and its time. A `date.Date` and a time of day name no instant, so they show what the field holds in every zone. A timestamp without a date setter shows its date and time.

### Calendar date [#date]

`Date()` shows the day that the customer placed the order, without the time.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/16]{meta='title="admin/orders.go"'}

[`TextEntry.Date` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Date)

### Date and time [#date_time]

Use `DateTime()` when the exact time of the shipment matters. A placeholder covers an order whose `ShippedAt` is nil.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/17]{meta='title="admin/orders.go"'}

[`TextEntry.DateTime` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.DateTime)

### Clock time [#time]

`Time()` shows a time without a date, and leaves out the seconds. On a timestamp, it keeps the time of `PlacedAt` in the viewer's zone. The locale decides how to write the hour.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/18]{meta='title="admin/orders.go"'}

On a string field that holds a time of day, `Time()` shows that time. An order's `DeliverAfter` holds `HH:MM:SS`, as a [TimePicker](../../forms/date-time-picker.md#time-picker) writes it, and `HH:MM` reads too. A time of day has no date and no time zone, so every viewer reads the time that the field holds, in their own locale: `18:30:00` reads 6:30 PM in `en` and 18:30 in `vi`. Without `Time()`, the entry shows the stored `18:30:00`.

The boot checks the field's type, not the text in it, so a value that isn't a time, such as `soon`, shows as it's stored. `Date()`, `DateTime()`, `Since()`, `DateStyle` and the tooltips refuse a string.

A `date.Date` has no time of day, so the boot refuses `Time()` on one. For `entries.NewTextEntry(&c.Birthday).Time()` in the customer's infolist, it fails with:

```text
the birthday entry holds a date, which has no time of day that Time and TimeStyle show: show it with Date
```

[`TextEntry.Time` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Time)

### Relative time [#since]

`Since()` describes the distance from the moment the page renders, such as **3 days ago**. The date and time show on hover.

[`TextEntry.Since` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Since)

### Date detail [#date_style]

`DateStyle` sets the length of the date of `Date()` and `DateTime()`: `schema.DateStyleShort`, `DateStyleMedium`, `DateStyleLong` or `DateStyleFull`. It is medium unless set. This entry spells out the month.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/19]{meta='title="admin/orders.go"'}

[`TextEntry.DateStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.DateStyle)

### Time detail [#time_style]

`TimeStyle` sets the length of the time of `Time()` and `DateTime()`. It is short unless set, which leaves out seconds, and `schema.DateStyleMedium` shows them.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/20]{meta='title="admin/orders.go"'}

On a time of day, the medium style writes `18:30:15` as 6:30:15 PM. `DateStyleLong` and `DateStyleFull` write the same, since a time of day has no time zone to name. On a string, `TimeStyle` needs `Time()`, and on a `date.Date` the boot refuses it with the error of [`Time()`](#time).

[`TextEntry.TimeStyle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.TimeStyle)

### Calendar date tooltip [#date_tooltip]

`DateTooltip()` shows the date on hover or focus, and leaves the value as it is. An entry has one date tooltip, so a later tooltip setter replaces it.

[`TextEntry.DateTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.DateTooltip)

### Date and time tooltip [#date_time_tooltip]

`DateTimeTooltip()` beside a relative placement time lets the user check the exact date and time.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/21]{meta='title="admin/orders.go"'}

[`TextEntry.DateTimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.DateTimeTooltip)

### Clock time tooltip [#time_tooltip]

`TimeTooltip()` beside a calendar date gives the timestamp's time, when it matters less than the day.

[`TextEntry.TimeTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.TimeTooltip)

### Relative time tooltip [#since_tooltip]

`SinceTooltip()` beside an exact timestamp gives how long ago it was.

[`TextEntry.SinceTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.SinceTooltip)

### Time zone [#timezone]

`Timezone` takes an IANA zone, which shows a timestamp in that zone whatever the viewer's. This entry shows the shipment in the warehouse's time, `America/Chicago`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/22]{meta='title="admin/orders.go"'}

A zone outside the IANA database fails the boot. A `date.Date` describes no instant to shift, so the boot refuses a zone on one:

```text
the <entry> entry holds a date, which no time zone shifts: drop Timezone
```

Any other type but a `time.Time`, such as a string that holds a time of day, fails with:

```text
the <entry> entry, whose type is <type>, shows a time in a time zone, which only a time.Time column holds
```

[`TextEntry.Timezone` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Timezone)

## Numbers

### Decimal places [#numeric]

`Numeric` fixes the number of decimal places, with the formatting locale's separators. The price shows two.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/24]{meta='title="admin/products.go"'}

[`TextEntry.Numeric` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Numeric)

### Currency [#money]

Pass `Money` an ISO 4217 code, in either case. Anything other than three ASCII letters fails the boot. The currency sets the decimal places unless `Numeric` sets others.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/25]{meta='title="admin/orders.go"'}

[`TextEntry.Money` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Money)

### Formatting locale [#locale]

`Locale` takes a BCP 47 tag, which writes the number in place of the page's formatting locale. This entry writes the total as US English does. A malformed tag fails the boot. The entry's label still follows the panel's language.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/26]{meta='title="admin/orders.go"'}

[`TextEntry.Locale` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Locale)

## Names of codes [#country_name]

Over a column that holds the codes of a standard, these formatters show each code's name in the viewer's language. The codes are those that a [select of codes](../../forms/select.md#codes-of-a-standard) writes, and a value that the browser has no name for shows as it is. They need text or a list of it, and any other type stops the boot.

| Method | Reads | Shows in English |
|---|---|---|
| `CountryName` | An ISO 3166-1 country code, `US` | United States |
| `CurrencyName` | An ISO 4217 currency code, `USD` | US Dollar (USD) |
| `LanguageName` | A BCP 47 language tag, `es` | Spanish |
| `TimeZoneName` | An IANA time zone, `Asia/Tokyo` | Asia/Tokyo (GMT+9) |

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/country-name]{meta='title="admin/customers.go"'}

[`TextEntry.CountryName` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.CountryName)

## Lists

A stored or computed list and a relationship to several records show their items separated by commas. The list setters show them on lines, as bullets or as badges.

### Lines of values [#list]

`List()` gives each of the customer's tags a line of its own.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/27]{meta='title="admin/customers.go"'}

[`TextEntry.List` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.List)

### Bullet points [#bulleted]

`Bulleted()` on the same field starts each line with a bullet. A value that holds one item fails the boot, as a relationship to one record does.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/28]{meta='title="admin/customers.go"'}

[`TextEntry.Bulleted` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Bulleted)

### Visible item limit [#limit_list]

`LimitList` shows the first items and counts the rest, and takes at least one item. In the customer's infolist, the first five order numbers show as badges. The response still holds every number.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/29]{meta='title="admin/customers.go"'}

[`TextEntry.LimitList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.LimitList)

### List expansion [#expandable_limited_list]

`ExpandableLimitedList()` beside `LimitList` turns the count into a button, which shows the remaining badges and hides them again without another request.

[`TextEntry.ExpandableLimitedList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.ExpandableLimitedList)

### Text separator [#separator]

A product keeps its keywords in one string. `Separator` splits it at commas, trims each item and drops the empty ones. The entry shows the keywords as badges.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/30]{meta='title="admin/products.go"'}

[`TextEntry.Separator` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Separator)

## Markdown and HTML

The server sanitizes rich text before it sends the entry's state. The rich editor's allow-list keeps the formatting that the editor writes and drops anything that runs, so a `<script>` never reaches the page. [Content Security Policy](../deployment/csp.md) covers the browser's own rules.

### Markdown

`Markdown()` turns the notes into HTML before the sanitizer runs. The notes take the grid's full width.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/31]{meta='title="admin/orders.go"'}

[`TextEntry.Markdown` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Markdown)

### HTML

`HTML()` shows HTML that the record stores, such as a product's description, sanitized. This full-width entry shows **Not written yet** for a product without one.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/32]{meta='title="admin/products.go"'}

[`TextEntry.HTML` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.HTML)

### Attachments disk [#file_attachments_disk]

A [RichEditor](../../forms/rich-editor.md) stores the path of an attached image in the `data-id` of its `<img>`. Set `FileAttachmentsDisk` beside `HTML()` to the disk that the editor uses, and the entry puts each path's URL in the image's `src`. An image without a `data-id` keeps its `src`.

The `public` disk gives public URLs, and any other disk signed URLs that last 30 minutes. Use it on content that a rich editor saved, whose save keeps only the paths of the images that the record holds.

Markdown and plain text hold no editor's images, so an entry without `HTML()` fails the boot:

```text
the description entry's FileAttachmentsDisk and FileAttachmentsVisibility read the images of HTML, which it doesn't render: add HTML, or drop them
```

[`TextEntry.FileAttachmentsDisk` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.FileAttachmentsDisk)

### Attachments visibility [#file_attachments_visibility]

Pass `schema.FileVisibilityPublic` or `schema.FileVisibilityPrivate` to `FileAttachmentsVisibility`, as the editor's `FileAttachmentsVisibility` does. With a visibility and no disk, the entry reads the images from the default disk. It needs `HTML()` too.

[`TextEntry.FileAttachmentsVisibility` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.FileAttachmentsVisibility)

## Relationship values [#textentryrelationship]

`entries.NewRelationshipTextEntry` takes a pointer to a relationship's field of the probe and a column of the related model. The entry's name joins them with two underscores, `category__name`.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/33]{meta='title="admin/products.go"'}

Each relationship loads in a batch with the record. The related model's resource in the panel applies its scope and its `ViewAny`, and a user whom it denies sees the placeholder.

The boot checks that the pointer is a relationship's field and that the related model has the column. It checks the formatters against that column's type, or a list of it when the relationship's field is a slice. `Bulleted` on the category's name fails, and on the customer's orders it passes.

[`entries.NewRelationshipTextEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewRelationshipTextEntry)

## Computed values [#textentrycomputed]

`entries.NewComputedTextEntry` takes a name and a function of the request's context and the record. The name also gives the default label, so keep it apart from the form's fields. This entry subtracts the cost from the price when the product has a cost, and shows only to users who may see the cost.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/35]{meta='title="admin/products.go"'}

The function's return type stands in for a field's, so the boot checks the formatters against `*numeric.Decimal` here. A function that returns `any` takes no formatter that needs a type, such as `Date` or `Markdown`.

Read the record's own fields in the function. For what other records hold, use a relationship or an aggregate. A function over another model fails the boot.

[`entries.NewComputedTextEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewComputedTextEntry)

## Values from another service [#textentryloaded]

A computed entry reads only the record. For a value that another service holds, such as where the carrier has an order, use `entries.NewLoadedTextEntry`. It takes the same arguments as [`table.NewLoadedTextColumn`](../tables/relationship-columns.md#textcolumnloaded): a name, a function that gives the record's key, and a function that receives the request's context with a slice of keys and returns a map of their values. This entry calls `deliveries`, the function of the orders list's loaded column, so one function serves both.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/deliveries.go#infolists/text-entry/delivery]{meta='title="admin/orders.go"'}

The name, `delivery`, also gives the default label. The View page calls the function with the record's key alone and waits for its answer, and so does a read of the record through the [HTTP API](../integrations/http-api.md) or the [MCP server](../integrations/mcp-server.md). In a [lazy section](entry-basics.md#sectionlazy), the entry loads once its section shows. A user from whom the entry is hidden causes no call.

An order that the map leaves out shows the placeholder. An error from the function fails the request, so return an empty map when the page should show without the carrier's answer.

The map's value type stands in for a field's, so the boot checks the formatters against `string` here. A form never loads the value, so an entry outside an infolist fails the boot:

```text
the delivery entry loads its value from another service, which the View page reads with its record: put it in the resource's Infolist
```

[`entries.NewLoadedTextEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewLoadedTextEntry)

## Aggregates

Over the order's `Items`, these entries count the lines, sum their quantities, average their unit prices and check for any line. A line of three units adds one to the line count and three to the unit count.

::include[../../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/36]{meta='title="admin/orders.go"'}

| Constructor | Field | Result |
|---|---|---|
| `NewCountTextEntry` | `*int64`, `model:"count"` | How many records |
| `NewSumTextEntry` | `*int64` for an integer column, `*float64` for a float, or a pointer to the column's type, `model:"sum=items.quantity"` | The column's sum, 0 for no records |
| `NewAvgTextEntry` | `*float64`, `model:"avg=items.unit_price"` | The average, or the placeholder when no value counts |
| `NewExistsTextEntry` | `*bool`, `model:"exists=items"` | Whether any record matches |

The View page's query computes each aggregate with a subquery and loads no item. A [lazy section](entry-basics.md#sectionlazy) computes it with that section's query. The related model's resource in the panel applies its scope, which leaves out the records that it soft deletes, and a user whom its `ViewAny` denies sees the placeholder.

Laravel Go loads an aggregate into the model's field that its tag names, as [table aggregates](../tables/text-column.md) do. A missing field fails the boot, with the field to add. A sum of unit prices, which are decimals, asks for a `*numeric.Decimal`:

```text
Order has no field for the sum of its items: add ItemsSumUnitPrice *numeric.Decimal `json:"items_sum_unit_price,omitzero" model:"sum=items.unit_price"`
```

An aggregate entry belongs to the resource's infolist. A form's fails the boot:

```text
the items_count entry aggregates related records, which the View page loads with its record: put it in the resource's Infolist
```

[`entries.NewCountTextEntry` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#NewCountTextEntry)

## Testing

The [View test](../testing/resources.md) creates a product, opens it by its slug as an admin and checks the name's state, the value before any formatter. Read a related, aggregate or computed entry's state by its name too. Compare a decimal as a string and a timestamp in RFC 3339 form.

::include[../../../go/examples/shop/docs/infolists/text-entry/tests/products_test.go#infolists/text-entry/38]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
