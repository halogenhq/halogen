---
title: TextEntry
description: Format a record’s text, dates, amounts and lists, or display a value from related records or another service.
type: reference
related:
  - infolists/entry-basics
  - tables/text-column
  - panels/languages
  - forms/translatable-fields
  - tables/relationship-columns
prerequisites:
  - infolists
filament: TextEntry
api:
  rust: halogen::entries::TextEntry
  go: halogenhq.dev/halogen/entries.TextEntry
---

`TextEntry` displays formatted text, badges or lists.

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s number as a heading over its status badge, customer, total in dollars, how long ago it was placed and its notes."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/1]{meta='title="admin/orders.go"'}

## Options

See [Entry basics](entry-basics.md) for shared options.

| Option | Rust | Go | Does |
|---|---|---|---|
| Affixes | `prefix`, `suffix` | `Prefix`, `Suffix` | Surrounds the value with text. |
| Length | `limit`, `words` | `Limit`, `Words` | Truncates by characters or words. |
| Lines | `line_clamp`, `without_wrap` | `LineClamp`, `WithoutWrap` | Caps lines or prevents wrapping. |
| Typography | `size`, `weight`, `font_family` | `Size`, `Weight`, `FontFamily` | Styles text. |
| Copy | `copyable` | `Copyable` | Adds a clipboard button. |
| Icon | `icon`, `icon_color`, `icon_position` | `Icon`, `IconColor`, `IconPosition` | Places a colored icon on either side. |
| Badge | `badge` | `Badge` | Displays each value as a badge. |
| Mapping | `labels`, `colors`, `color` | `Labels`, `Colors`, `Color` | Assigns labels, colors and a fallback color. |
| Dates | `date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | Shows dates, timestamps, clock or relative times. |
| Detail | `date_style`, `time_style` | `DateStyle`, `TimeStyle` | Changes date length and time precision. |
| Hover and focus | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | Adds another time format. |
| Zone | `timezone` | `Timezone` | Converts timestamps to an IANA zone. |
| Numbers | `numeric`, `money`, `locale` | `Numeric`, `Money`, `Locale` | Sets decimal places, ISO 4217 currency and BCP 47 locale. |
| Codes | `country_name`, `currency_name`, `language_name`, `time_zone_name` | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | Shows localized names. Unknown codes stay unchanged. |
| Lists | `list`, `bulleted`, `separator` | `List`, `Bulleted`, `Separator` | Stacks items, adds bullets or splits text. |
| More items | `limit_list`, `expandable_limited_list` | `LimitList`, `ExpandableLimitedList` | Counts or reveals hidden items. |
| Rich text | `markdown`, `html` | `Markdown`, `HTML` | Renders sanitized HTML. |
| Images | `file_attachments_disk`, `file_attachments_visibility` | `FileAttachmentsDisk`, `FileAttachmentsVisibility` | Resolves HTML attachments to public or signed URLs. |
| Translation | `translatable` | `Translatable` | Reads the [content locale](../forms/translatable-fields.md). |

## Fit text to the page

All length limits start at one.

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/4]{meta='title="src/admin/resources/orders.rs" preview="A Number entry showing the first order as #10263, with the # prefix before the stored number."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Stock entry showing 25 units for the headphones, the unit suffix after the count."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/6]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wirel followed by an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/7]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless followed by an ellipsis."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Notes entry shows the first line of the delivery instructions and clips the rest."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/8]{meta='title="admin/orders.go"'}

### Emphasize names and codes

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/9]{meta='title="src/admin/resources/products.rs" preview="A Name entry showing Aria Wireless Headphones in large, semibold type."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/9]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/10]{meta='title="src/admin/resources/products.rs" preview="An SKU entry showing AUD-1001 in a monospace font, with a copy button beside it."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/10]{meta='title="admin/products.go"'}

### Mark a destination or status

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/11]{meta='title="src/admin/resources/orders.rs" preview="A Ships to entry with a map pin icon before United States, the first order’s destination."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/12]{meta='title="src/admin/resources/orders.rs" preview="A green map pin precedes United States in Shipping country."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/12]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/13]{meta='title="src/admin/resources/orders.rs" preview="A map pin follows United States in Shipping country."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/13]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/14]{meta='title="src/admin/resources/orders.rs" preview="A Status entry showing the first order’s status as a Shipped badge in its status colour."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/14]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/15]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless Headphones in green."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/15]{meta='title="admin/products.go"'}

## Format dates and times

<details>
<summary>Why order numbers reject date formatting</summary>

::include[../../rust/examples/shop/tests/compile_fail/infolists/text_entry/usage_2.rs#infolists/text-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/2]{meta='title="admin/orders.go"'}

:::rust
```text
error[E0277]: a date component can't show a column of type `String`
```
:::

:::go
```text
the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```
:::

</details>

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/16]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows Nov 14, 2026 without a clock time."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/16]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/17]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at entry showing the first order’s shipment as Nov 15, 2026, 4:05 PM."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/17]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/18]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30 AM without a calendar date."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/18]{meta='title="admin/orders.go"'}

### Choose precision and zone

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/19]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows November 14, 2026 with the month spelled out."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/19]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/20]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30:00 AM, including seconds."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/20]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/21]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/21]{meta='title="admin/orders.go"'}

Only timestamps shift between [time zones](../panels/languages.md#time-zones). Use :rust[`time` on `civil::Time`]:go[`Time` on a clock string] for a time of day.

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/22]{meta='title="src/admin/resources/orders.rs" preview="A Shipped, warehouse time entry showing Nov 15, 2026, 10:05 AM, the shipment in Chicago time."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/22]{meta='title="admin/orders.go"'}

## Format amounts and codes

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/24]{meta='title="src/admin/resources/products.rs" preview="Price shows 249.00 without a currency symbol."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/24]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/25]{meta='title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/25]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/26]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/26]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/country-name]{meta='title="src/admin/resources/customers.rs" preview="A Country entry showing United States for the stored code US."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/country-name]{meta='title="admin/customers.go"'}

## Split and shorten lists

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/27]{meta='title="src/admin/resources/customers.rs" preview="Tags lists wholesale and vip on separate lines."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/27]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/28]{meta='title="src/admin/resources/customers.rs" preview="Tags shows wholesale and vip as two bullet points."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/28]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/29]{meta='title="src/admin/resources/customers.rs" preview="An Orders entry with five order-number badges from #10263 to #10087 and a Show 2 more button."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/customers.go#infolists/text-entry/29]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/30]{meta='title="src/admin/resources/products.rs" preview="Four badges show over-ear, noise cancelling, bluetooth and travel."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/30]{meta='title="admin/products.go"'}

## Show rich text

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/31]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/31]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/32]{meta='title="src/admin/resources/products.rs" preview="The description emphasizes active noise cancelling in bold above a two-item list."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/32]{meta='title="admin/products.go"'}

Attachment options require HTML. Match the [editor’s disk](../forms/rich-editor.md). Except on `public`, signed URLs last 30 minutes by default.

## Read related records

:rust[Write relation paths in the resource’s `infolist`.]:go[Pass the relationship pointer and column name.] For separately stored plugin values, use :rust[`TextEntry::related`]:go[`entries.NewRelatedTextEntry`].

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/33]{meta='title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/33]{meta='title="admin/products.go"'}

### Peek at the record [#peek]

Open the related record’s infolist in a card beside its value. The card follows the rules of a [column’s peek](../tables/column-basics.md#peek), and :rust[`peek_with`]:go[`PeekFunc`] chooses its entries.

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/peek]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/peek]{meta='title="admin/orders.go"'}

### Summarize related records

With no values, the sum is zero and the average is empty. :go[Tag the result fields `model:"count"`, `model:"sum=items.quantity"`, `model:"avg=items.unit_price"` and `model:"exists=items"`.]

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/36]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/orders.go#infolists/text-entry/36]{meta='title="admin/orders.go"'}

## Calculate a margin

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/35]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/products.go#infolists/text-entry/35]{meta='title="admin/products.go"'}

## Load a delivery status

Reuse the [table’s loader](../tables/relationship-columns.md#textcolumnloaded) with one key. Missing keys yield empty values.

::include[../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/delivery]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/text-entry/admin/deliveries.go#infolists/text-entry/delivery]{meta='title="admin/orders.go"'}
