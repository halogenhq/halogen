---
title: TextEntry
description: Display text, badges, numbers, dates, lists and sanitized rich text from columns, relations, aggregates, computed values or another service.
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

`TextEntry` shows a read-only value: a model column's, a related record's, an aggregate of related records, a value computed from the record or one that another service holds.

## Usage

This `Infolist<Order>` builder sits in the order resource. The order number heads the page on a full row, and the status shows as a badge. The customer's name comes through `Order::customer`. The placement time shows how long ago it was, with the exact time in a tooltip, and the notes take up to four lines.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s number as a heading over its status badge, customer, total in dollars, how long ago it was placed and its notes."'}

**Binds to:** a scalar or list column of the model, a column of a related record, an aggregate of related records, the serializable result of `TextEntry::computed`, the values that `TextEntry::loaded` reads, and a [related value](../extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value) that a form field keeps in rows of its own, through `TextEntry::related::<R>`.

**Compiles only on:** the value types that each formatter takes.

- `time` and `time_style` take a `Timestamp`, `civil::DateTime` or `civil::Time` column, or an `Option` of one.
- The other date setters take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one.
- `numeric`, `money` and `locale` take a number.
- `separator`, `markdown`, `html` and the attachment setters take text.
- The names of codes take text or a list of it.
- The list setters take a list column, a computed list or a relationship.

The order number is a `String` even when it holds only digits.

<details>
<summary>Why the order number can't display a date and time</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/text_entry/usage_2.rs#infolists/text-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

```text
error[E0277]: a date component can't show a column of type `String`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Prefix](#prefix) | `prefix` | `impl Into<Label>` | Puts text before the value. |
| [Suffix](#suffix) | `suffix` | `impl Into<Label>` | Puts a unit or other text after the value. |
| [Visible value limit](#limit) | `limit` | `u32` | Cuts the text after a number of characters. |
| [Word limit](#words) | `words` | `u32` | Cuts the text after a number of words. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Caps the lines that the text wraps onto. |
| [Single line](#without_wrap) | `without_wrap` | Nothing | Keeps the text on one line. |
| [Size](#size) | `size` | `TextSize` | Sets the text size. |
| [Weight](#weight) | `weight` | `FontWeight` | Sets the font weight. |
| [Font family](#font_family) | `font_family` | `FontFamily` | Sets one of the theme's fonts. |
| [Icon](#icon) | `icon` | `Icon` | Adds an icon. |
| [Icon color](#icon_color) | `icon_color` | `Color` | Colors the icon. |
| [Icon position](#icon_position) | `icon_position` | `IconPosition` | Puts the icon before or after the value. |
| [Clipboard copying](#copyable) | `copyable` | Nothing | Adds a button that copies the value. |
| [Badges](#badge) | `badge` | Nothing | Shows each item as a badge. |
| [Fallback color](#color) | `color` | `Color` | Colors the values without a color of their own. |
| [Value colors](#colors) | `colors` | `(value, Color)` pairs | Colors each value. |
| [Value labels](#labels) | `labels` | `(value, label)` pairs | Shows a label for each stored value. |
| [Calendar date](#date) | `date` | Nothing | Shows the date alone. |
| [Date and time](#date_time) | `date_time` | Nothing | Shows the date and the time. |
| [Clock time](#time) | `time` | Nothing | Shows a timestamp's time, or a time of day. |
| [Relative time](#since) | `since` | Nothing | Shows how long ago, or how far ahead. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Sets the length of the date. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Sets the length of the time. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | Nothing | Gives the date on hover or focus. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | Nothing | Gives the date and time on hover or focus. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | Nothing | Gives the timestamp's time on hover or focus. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | Nothing | Gives how long ago on hover or focus. |
| [Time zone](#timezone) | `timezone` | An IANA zone | Shows a timestamp in a named zone. |
| [Decimal places](#numeric) | `numeric` | `u8` | Fixes the digits after the decimal separator. |
| [Currency](#money) | `money` | An ISO 4217 code | Shows the number as an amount. |
| [Formatting locale](#locale) | `locale` | A BCP 47 tag | Writes the number in another locale. |
| [Names of codes](#country_name) | `country_name`, `currency_name`, `language_name`, `time_zone_name` | Nothing | Shows the names of a standard's codes. |
| [Lines of values](#list) | `list` | Nothing | Starts each item on a line of its own. |
| [Bullet points](#bulleted) | `bulleted` | Nothing | Shows the items as bullet points. |
| [Visible item limit](#limit_list) | `limit_list` | `u32` | Shows the first items and counts the rest. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | Nothing | Lets the user show and hide the rest. |
| [Text separator](#separator) | `separator` | `impl Into<String>` | Splits text into items. |
| [Markdown](#markdown) | `markdown` | Nothing | Renders Markdown as sanitized HTML. |
| [HTML](#html) | `html` | Nothing | Renders sanitized HTML. |
| [Attachments disk](#file_attachments_disk) | `file_attachments_disk` | A disk's name | Shows the HTML's images from a disk. |
| [Attachments visibility](#file_attachments_visibility) | `file_attachments_visibility` | `FileVisibility` | Chooses public or signed image URLs. |

[Entry basics](entry-basics.md) covers the label, the placeholder, the grid, access, links and actions.

## Text

Pass the entries to `infolist.components` as a tuple. A formatter changes how the value shows, and the record's value stays as it is. A prefix and a suffix take words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Prefix

`prefix` puts a number sign before the order number. The stored number stays the route key, without the sign.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/4]{meta='title="src/admin/resources/orders.rs" preview="A Number entry showing the first order as #10263, with the # prefix before the stored number."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.prefix)

### Suffix

`suffix(" units")` follows the product's stock count, a whole number. The leading space sets the unit apart from the count.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Stock entry showing 25 units for the headphones, the unit suffix after the count."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix)

### Visible value limit [#limit]

`limit(10)` cuts the product's name after ten characters and adds an ellipsis. The whole name shows on hover. A limit of zero panics.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/6]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wirel followed by an ellipsis."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### Word limit [#words]

`words` cuts at a word's end, where a character limit would cut through a word. This entry shows the first two words, and the whole name on hover. A limit of zero panics.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/7]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless followed by an ellipsis."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### Line limit [#line_clamp]

`line_clamp` lets the text wrap onto a number of lines, one or more, and clips the rest. These notes take one column and one line. The browser still receives all of the notes.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Notes entry shows the first line of the delivery instructions and clips the rest."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.line_clamp)

### Single line [#without_wrap]

An entry wraps its text. `without_wrap()` keeps the value on one line and clips it at the entry's edge.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### Size

Text is small unless `size` sets another. `TextSize::Large` suits a product name that heads the page. Import `TextSize` and `FontWeight` from `halogen::table`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/9]{meta='title="src/admin/resources/products.rs" preview="A Name entry showing Aria Wireless Headphones in large, semibold type."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.size)

### Weight

`weight` sets the emphasis apart from the size. The product name above uses `FontWeight::SemiBold`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### Font family [#font_family]

`font_family` picks one of the theme's fonts, from `halogen::table::FontFamily`. A monospaced SKU makes its characters easier to compare, and `copyable` adds a button that copies it.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/10]{meta='title="src/admin/resources/products.rs" preview="An SKU entry showing AUD-1001 in a monospace font, with a copy button beside it."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.font_family)

### Icon

`icon` takes an [icon](../../panels/branding.md#icons) from `halogen::Icon`, here a map pin before the shipping country. `Icon::custom` names an icon that your asset module provides.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/11]{meta='title="src/admin/resources/orders.rs" preview="A Ships to entry with a map pin icon before United States, the first order’s destination."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon)

### Icon color [#icon_color]

The icon takes the muted text color. `icon_color(Color::Success)` colors the pin and leaves the text as it is.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/12]{meta='title="src/admin/resources/orders.rs" preview="A green map pin precedes United States in Shipping country."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### Icon position [#icon_position]

The icon comes before the value. `IconPosition::After`, from `halogen::schema`, moves the pin after the country.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/13]{meta='title="src/admin/resources/orders.rs" preview="A map pin follows United States in Shipping country."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### Clipboard copying [#copyable]

`copyable()` puts a button beside the value, as on the [SKU](#font_family), which screen readers announce as **Copy** and the entry's label. It copies the stored value, a list's items separated by commas, and the panel confirms the copy.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### Badges [#badge]

`badge()` sets a status apart from the text around it, one badge for each item of a list. A badge is gray unless `color` or `colors` gives it a color. Here `HasOptions` and `HasColor` give each order status its label and its color.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/14]{meta='title="src/admin/resources/orders.rs" preview="A Status entry showing the first order’s status as a Shipped badge in its status colour."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.badge)

### Fallback color [#color]

`color` colors the values that `colors` doesn't name, and every value when there is no `colors`. This `Infolist<Product>` shows each product name in `Color::Success`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/15]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless Headphones in green."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### Value colors [#colors]

`colors` takes pairs of a typed value and a `Color`. A later pair replaces an earlier one for the same value. `OrderStatus::colors()` gives the list's column and the View page one palette.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### Value labels [#labels]

`labels` takes pairs of a typed value and its label, or an enum's `options()`. A value without a pair shows as stored, and a later pair replaces an earlier one. A value that doesn't serialize to JSON panics, in a label's pair or a color's.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

The request's locale writes dates and times. A timestamp shows in the viewer's [time zone](../../panels/languages.md#time-zones), which decides its day and its time. A calendar date, a wall time and a time of day name no instant, so they show what the column holds in every zone. A timestamp or a wall time without a date setter shows its date and time.

### Calendar date [#date]

`date()` shows the day that the customer placed the order, without the time.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/16]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows Nov 14, 2026 without a clock time."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### Date and time [#date_time]

`date_time()` suits a moment whose time matters, such as the shipment's. A placeholder covers an order whose `shipped_at` is `None`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/17]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at entry showing the first order’s shipment as Nov 15, 2026, 4:05 PM."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time)

### Clock time [#time]

`time()` shows a time without a date, and leaves out the seconds. On a timestamp, it keeps the time of `Order::placed_at` in the viewer's zone. The locale decides how to write the hour.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/18]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30 AM without a calendar date."'}

On a `civil::Time` column, such as the `Order::deliver_after` that a [TimePicker](../../forms/date-time-picker.md#time-picker) fills, `time()` shows the time of day. It has no date and no time zone, so every viewer reads the time that the column holds, in their own locale: `18:30:00` reads 6:30 PM in `en` and 18:30 in `vi`. Without `time()`, the entry shows the stored `18:30:00`.

A `civil::Date` has no time of day, so `time()` doesn't compile on one, and the compiler's note points to [`date()`](#date).

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### Relative time [#since]

`since()` shows the distance from the moment the page renders, such as **3 days ago**. The date and time show on hover.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### Date detail [#date_style]

`date_style` sets the length of the date of `date()` and `date_time()`: `DateStyle::Short`, `Medium`, `Long` or `Full`, from `halogen::table`. It is `Medium` unless set. This entry spells out the month.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/19]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows November 14, 2026 with the month spelled out."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_style)

### Time detail [#time_style]

`time_style` sets the length of the time of `time()` and `date_time()`. It is `DateStyle::Short` unless set, which leaves out seconds, and `DateStyle::Medium` shows them.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/20]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30:00 AM, including seconds."'}

On a time of day, `Medium` writes `18:30:15` as 6:30:15 PM. `Long` and `Full` write the same, since a time of day has no time zone to name. `time_style` compiles on the columns that [`time()`](#time) takes, so a `civil::Date` column refuses it.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

`date_tooltip()` shows the date on hover or focus, and leaves the value as it is. An entry has one date tooltip, so a later tooltip setter replaces it.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

`date_time_tooltip()` beside a relative placement time lets the user check the exact date and time.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/21]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

`time_tooltip()` beside a calendar date gives the timestamp's time, when it matters less than the day.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

`since_tooltip()` beside an exact timestamp gives how long ago it was.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### Time zone [#timezone]

`timezone` takes an IANA zone, which shows a timestamp in that zone whatever the viewer's. This entry shows the shipment in the warehouse's time, `America/Chicago`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/22]{meta='title="src/admin/resources/orders.rs" preview="A Shipped, warehouse time entry showing Nov 15, 2026, 10:05 AM, the shipment in Chicago time."'}

A zone outside the IANA database panics. A calendar date and a wall time describe no instant to shift, so a zone on a `civil::Date` or `civil::DateTime` column panics too:

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

A `civil::Time` column doesn't compile with `timezone`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### Decimal places [#numeric]

`numeric` fixes the digits after the decimal separator, with the formatting locale's separators. The price shows two.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/24]{meta='title="src/admin/resources/products.rs" preview="Price shows 249.00 without a currency symbol."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### Currency [#money]

`money` takes an ISO 4217 code in either case, which it uppercases. Any other text than three ASCII letters panics. The currency sets the decimal places unless `numeric` sets others.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/25]{meta='title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### Formatting locale [#locale]

`locale` takes a BCP 47 tag, which writes the number in place of the page's formatting locale. This entry writes the total as US English does. A malformed tag, such as `en_US`, panics. The entry's label still follows the panel's language.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/26]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Names of codes [#country_name]

Over a column that holds the codes of a standard, these formatters show each code's name in the viewer's language. The codes are those that a [select of codes](../../forms/select.md#codes-of-a-standard) writes, and a value that the browser has no name for shows as it is. They need a column of text or a list of it, such as `Json<Vec<String>>`, or an `Option` of one.

| Method | Reads | Shows in English |
|---|---|---|
| `country_name` | An ISO 3166-1 country code, `US` | United States |
| `currency_name` | An ISO 4217 currency code, `USD` | US Dollar (USD) |
| `language_name` | A BCP 47 language tag, `es` | Spanish |
| `time_zone_name` | An IANA time zone, `Asia/Tokyo` | Asia/Tokyo (GMT+9) |

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/country-name]{meta='title="src/admin/resources/customers.rs" preview="A Country entry showing United States for the stored code US."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.country_name)

## Lists

A list column, a computed list and a relationship to many records show their items separated by commas. The list setters show them on lines, as bullets or as badges.

### Lines of values [#list]

`list()` gives each of the customer's tags a line of its own.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/27]{meta='title="src/admin/resources/customers.rs" preview="Tags lists wholesale and vip on separate lines."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### Bullet points [#bulleted]

`bulleted()` on the same column starts each line with a bullet.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/28]{meta='title="src/admin/resources/customers.rs" preview="Tags shows wholesale and vip as two bullet points."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### Visible item limit [#limit_list]

`limit_list` shows the first items and counts the rest, as in "and 2 more". In the customer resource's `infolist`, the first five order numbers show as badges. The page still receives every number. A limit of zero panics.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/29]{meta='title="src/admin/resources/customers.rs" preview="An Orders entry with five order-number badges from #10263 to #10087 and a Show 2 more button."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit_list)

### List expansion [#expandable_limited_list]

`expandable_limited_list()` beside `limit_list` turns the count into a **Show 2 more** button, which shows the rest and hides them again without another request.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### Text separator [#separator]

A product keeps its keywords in one string. `separator(",")` splits it at each comma, trims each item and drops the empty ones, and the list setters and `badge` then apply to the items.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/30]{meta='title="src/admin/resources/products.rs" preview="A Keywords entry showing the headphones’ keywords as four badges: over-ear, noise cancelling, bluetooth and travel."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.separator)

## Markdown and HTML

The server sanitizes rich text before it sends the entry's state. The rich editor's allow-list keeps the formatting that the editor writes and drops anything that runs, so a `<script>` never reaches the page. [Content Security Policy](../deployment/csp.md) covers the browser's own rules.

### Markdown

`markdown()` turns the notes into HTML before the sanitizer runs. The notes take the grid's full width.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/31]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### HTML

`html()` shows HTML that the record stores, such as a product's description, sanitized. This full-width entry shows **Not written yet** for a product without one.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/32]{meta='title="src/admin/resources/products.rs" preview="A Description entry showing the headphones’ formatted text: a paragraph with bold active noise cancelling and a two-item bullet list."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.html)

### Attachments disk [#file_attachments_disk]

A [RichEditor](../../forms/rich-editor.md) stores the path of an attached image in the `data-id` of its `<img>`. `file_attachments_disk`, beside `html()`, names the disk that the editor uses, and the View page puts each path's URL in the image's `src`. An image without a `data-id` keeps its `src`.

The `public` disk gives public URLs, and any other disk signed URLs that last 30 minutes. Markdown and plain text hold no editor's images, so an entry without `html()` fails the boot:

```text
the `description` entry's `file_attachments_disk` and `file_attachments_visibility` read the images of HTML, which it doesn't render: add `html()`, or drop them
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_disk)

### Attachments visibility [#file_attachments_visibility]

`file_attachments_visibility` takes `FileVisibility::Public` or `FileVisibility::Private`, as the editor's URL setting does. With a visibility and no disk, the entry reads the images from the application's default disk. It needs `html()` too.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_visibility)

## Relationship values [#textentryrelationship]

`TextEntry::relationship` takes a relation of the model and a column of the related model. Write both as paths in the resource's `infolist`, where the resource macro reads them and names the entry `category__name`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/33]{meta='title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."'}

The View page loads each relation with the record, in one query. A registered resource of the related model applies its [scope](../../users-and-access/authorization.md#scoping) and its `view_any`, and a user whom it denies sees the placeholder. A relation to many records gives a list of the column's values.

A relationship entry shows on the View page alone, so a `Form` doesn't compile with one. Outside the `infolist()` of a `#[halogen::resource]`, such as in an action's modal, Halogen can't name the entry and panics:

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## Computed values [#textentrycomputed]

`TextEntry::computed` takes a name and a function of the record, whose result serializes. The name also gives the default label, so keep it apart from the form's fields. The result's type decides the formatters. This entry subtracts the product's cost from its price when it has a cost, and shows only to users who may see the cost.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/35]{meta='title="src/admin/resources/products.rs"'}

The function reads the record's own attributes and runs no query. For what other records hold, use a relationship or an aggregate.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.computed)

## Values from another service [#textentryloaded]

A computed entry reads only the record. For a value that another service holds, such as where the carrier has an order, use `TextEntry::loaded`. It takes the same arguments as [`TextColumn::loaded`](../tables/relationship-columns.md#textcolumnloaded): a name, a closure that gives the record's key, and an async function that receives a `Vec` of keys and returns a `HashMap` of their values. This entry calls `deliveries`, the function of the orders list's loaded column, so one function serves both.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/delivery]{meta='title="src/admin/resources/orders.rs"'}

The name, `delivery`, also gives the default label. The View page calls the function with the record's key alone and waits for its answer, and so does a read of the record through the [HTTP API](../integrations/http-api.md) or the [MCP server](../integrations/mcp-server.md). In a [lazy section](entry-basics.md#sectionlazy), the entry loads once its section shows. A user from whom the entry is hidden causes no call.

An order that the map leaves out shows the placeholder. An error from the function fails the request, so return an empty map when the page should show without the carrier's answer.

The map's value type decides the formatters, as a computed entry's result does. The key implements `Serialize` and `DeserializeOwned`, as a `String` or an integer does. A form never loads the value, so a `Form<Order>` doesn't compile with a loaded entry.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.loaded)

## Aggregates

`TextEntry::count`, `sum`, `avg` and `exists` take a relation of the model, and `sum` and `avg` a numeric column of the related model too. In `OrderResource::infolist`, these entries count the order's lines, sum their quantities, average their unit prices and check for any line. A line of three units adds one to the line count and three to the unit count.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/36]{meta='title="src/admin/resources/orders.rs"'}

| Method | Result |
|---|---|
| `count` | An `i64`, how many related records |
| `sum` | The column's numeric type, `0` for no records |
| `avg` | An `Option<f64>`, the placeholder when no value counts |
| `exists` | A `bool`, whether any related record exists |

The View page's query computes each aggregate with a subquery and loads no related record. A [lazy section](entry-basics.md#sectionlazy) computes it with that section's query. A registered resource of the related model applies its scope, which leaves out the records that it soft deletes, and a user whom its `view_any` denies sees the placeholder.

As with [table aggregates](../tables/text-column.md), the macro names the entries after the relation and the column, such as `items_count` and `items_sum_quantity`. Write the relation and the column as paths in the resource's `infolist`. A `Form` doesn't compile with an aggregate entry, and one outside the resource's `infolist()` panics:

```text
an infolist can't name an aggregate entry of a relation: write its relation as a path, as in `TextEntry::count(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.count)

## Testing

The [View test](../testing/resources.md) creates a product, opens it by its slug as an admin and checks the name's state, the value before any formatter. A column names its entry. `EntryName::relationship(Product::category, Category::name)` names a relationship entry, and `EntryName::computed("margin")` a computed one. Compare a decimal as a string and a timestamp in RFC 3339 form.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/text_entry.rs#infolists/text-entry/38]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
