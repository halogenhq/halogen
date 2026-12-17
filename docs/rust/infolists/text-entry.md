---
title: TextEntry
description: Display text, badges, numbers, dates, lists and sanitized rich text from columns, relations, aggregates, computed values or another service.
type: reference
related:
  - infolists/entry-basics
  - tables/text-column
  - resources/view-page
  - panels/time-zones
  - testing/resources
prerequisites:
  - infolists
filament: TextEntry
---

`TextEntry` displays a read-only value from a model column, a calculation, a related record, an aggregate or another service.

## Usage

Use this `Infolist<Order>` builder in the order resource. It gives the order number a full row, shows the status as a badge and reads the customer name through `Order::customer`. The placement time has an absolute tooltip and the notes take up to four lines.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s number as a heading over its status badge, customer, total in dollars, how long ago it was placed and its notes."'}

**Binds to:** scalar and list columns, related columns, aggregates, serializable results of `TextEntry::computed` and the values that `TextEntry::loaded` reads.

**Compiles only on:** the value types each formatter supports. Date methods require `DateTime`, number methods require `Numeric` and rich text requires `Text`. The order number is a string even when it contains only digits.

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
| [Prefix](#prefix) | `prefix` | `impl Into<Label>` | Puts text before a value. |
| [Suffix](#suffix) | `suffix` | `impl Into<Label>` | Adds a unit or other trailing text. |
| [Visible value limit](#limit) | `limit` | `u32` | Shortens by character count. |
| [Word limit](#words) | `words` | `u32` | Stops at a word boundary. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Caps the displayed lines. |
| [Single line](#without_wrap) | `without_wrap` | None | Clips at the available width. |
| [Size](#size) | `size` | `TextSize` | Chooses the text size. |
| [Weight](#weight) | `weight` | `FontWeight` | Chooses the font weight. |
| [Font family](#font_family) | `font_family` | `FontFamily` | Selects a theme font. |
| [Icon](#icon) | `icon` | `Icon` | Adds a symbol. |
| [Icon color](#icon_color) | `icon_color` | `Color` | Sets the symbol's tone. |
| [Icon position](#icon_position) | `icon_position` | `IconPosition` | Places the symbol relative to the value. |
| [Clipboard copying](#copyable) | `copyable` | None | Lets users copy the value. |
| [Badges](#badge) | `badge` | None | Shows a badge for each item. |
| [Fallback color](#color) | `color` | `Color` | Chooses a default tone. |
| [Value colors](#colors) | `colors` | pairs of a value and a `Color` | Maps individual values to tones. |
| [Value labels](#labels) | `labels` | pairs of a value and a label | Names stored values. |
| [Calendar date](#date) | `date` | None | Shows the date alone. |
| [Date and time](#date_time) | `date_time` | None | Includes both date and clock. |
| [Clock time](#time) | `time` | None | Shows the clock alone. |
| [Relative time](#since) | `since` | None | Describes elapsed or remaining time. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Chooses calendar detail. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Chooses clock detail. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | None | Gives the date on hover or focus. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | None | Gives an absolute timestamp. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | None | Gives the clock time. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | None | Shows elapsed or remaining time. |
| [Time zone](#timezone) | `timezone` | an IANA zone | Displays a timestamp in a named zone. |
| [Decimal places](#numeric) | `numeric` | `u8` | Fixes the number of fractional digits. |
| [Currency](#money) | `money` | an ISO 4217 code | Shows an amount in a currency. |
| [Formatting locale](#locale) | `locale` | a BCP 47 tag | Chooses the number conventions. |
| [Lines of values](#list) | `list` | None | Starts each item on a line. |
| [Bullet points](#bulleted) | `bulleted` | None | Adds a bullet to each line. |
| [Visible item limit](#limit_list) | `limit_list` | `u32` | Counts items beyond the visible subset. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | None | Reveals or collapses remaining items. |
| [Text separator](#separator) | `separator` | `impl Into<String>` | Splits a string into display items. |
| [Markdown](#markdown) | `markdown` | None | Converts Markdown to safe HTML. |
| [HTML](#html) | `html` | None | Displays sanitized HTML. |
| [Attachments disk](#file_attachments_disk) | `file_attachments_disk` | a disk's name | Resolves image paths in rich text. |
| [Attachments visibility](#file_attachments_visibility) | `file_attachments_visibility` | `FileVisibility` | Chooses public or signed image links. |

Use [entry options](entry-basics.md) for labels, grid position, access, links and actions.

## Text

Place individual entries in the tuple you pass to `infolist.components`. Each formatter changes the presentation while preserving the model value. A prefix and a suffix take words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Prefix

`TextEntry::prefix` puts a number sign before an order number. The stored number remains the route key without that sign.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/4]{meta='title="src/admin/resources/orders.rs" preview="A Number entry showing the first order as #10263, with the # prefix before the stored number."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.prefix)

### Suffix

Include the leading space in `suffix(" units")` to separate the unit from the whole-number stock count in the product infolist.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Stock entry showing 25 units for the headphones, the unit suffix after the count."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix)

### Visible value limit [#limit]

This product infolist uses `limit(10)` to cut a name after ten characters. Hover over the shortened name to read the full text.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/6]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wirel followed by an ellipsis."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### Word limit [#words]

Use `words` when a character limit would cut through a word. This version shows the first two words and keeps the full product name in the tooltip.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/7]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless followed by an ellipsis."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### Line limit [#line_clamp]

`line_clamp` lets text wrap up to a line count. This order infolist gives the notes one column and one visible line. The browser still receives the complete notes.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Notes entry shows the first line of the delivery instructions and clips the rest."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.line_clamp)

### Single line [#without_wrap]

Entries wrap by default. `without_wrap()` keeps the value on a single line and clips it at the edge of the entry.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### Size

Import `TextSize` and `FontWeight` from `halogen::table`. The default size is small. Use `TextSize::Large` for a product name that serves as a heading.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/9]{meta='title="src/admin/resources/products.rs" preview="A Name entry showing Aria Wireless Headphones in large, semibold type."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.size)

### Weight

`weight` controls emphasis independently of size. The product name above uses `FontWeight::SemiBold`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### Font family [#font_family]

Import `halogen::table::FontFamily`. A monospaced SKU makes individual characters easier to compare. The theme supplies the font and `copyable` adds a clipboard button.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/10]{meta='title="src/admin/resources/products.rs" preview="An SKU entry showing AUD-1001 in a monospace font, with a copy button beside it."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.font_family)

### Icon

Import `halogen::Icon` and add a map pin to the shipping country in the order infolist. For an icon provided by your asset module, use `Icon::custom`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/11]{meta='title="src/admin/resources/orders.rs" preview="A Ships to entry with a map pin icon before United States, the first order’s destination."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon)

### Icon color [#icon_color]

With `halogen::Color` in scope, use `icon_color` to set the pin to `Color::Success` independently of the text. The default icon uses the muted text color.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/12]{meta='title="src/admin/resources/orders.rs" preview="A green map pin precedes United States in Shipping country."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### Icon position [#icon_position]

The pin comes before the value by default. Import `halogen::schema::IconPosition` in the orders module. Use `IconPosition::After` to move the pin after the country.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/13]{meta='title="src/admin/resources/orders.rs" preview="A map pin follows United States in Shipping country."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### Clipboard copying [#copyable]

`copyable()` gives the reader a named button beside the value, as on the [SKU](#font_family). The panel confirms a successful copy.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### Badges [#badge]

Use `badge()` to distinguish a status from the surrounding text. Badges start gray. In the order infolist, `HasOptions` and `HasColor` supply the status labels and palette.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/14]{meta='title="src/admin/resources/orders.rs" preview="A Status entry showing the first order’s status as a Shipped badge in its status colour."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.badge)

### Fallback color [#color]

Set `color` to cover values without a matching color in the map. This `Infolist<Product>` uses `halogen::Color::Success` for every product name.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/15]{meta='title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless Headphones in green."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### Value colors [#colors]

Pass pairs of typed values and `Color` tokens to `colors`. A later pair replaces an earlier color for the same key. `OrderStatus::colors()` lets the list and View page share a palette.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### Value labels [#labels]

Pass value and label pairs to `labels` or reuse an enum's `options()`. Unmapped values display as stored. The last label for a key wins. A key that can't serialize to JSON fails boot for both mappings.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

The request's locale controls formatting. For timestamps, the viewer's [time zone](../panels/time-zones.md) also determines which day and time the entry shows.

### Calendar date [#date]

This order infolist uses `date()` to show the day the customer placed the order and omit the clock.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/16]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows Nov 14, 2026 without a clock time."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### Date and time [#date_time]

Use `date_time()` when the exact shipment time matters. In the order components, give an absent `shipped_at` a placeholder.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/17]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at entry showing the first order’s shipment as Nov 15, 2026, 4:05 PM."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time)

### Clock time [#time]

`time()` keeps only the clock portion of `Order::placed_at`. The locale determines how to write the hour.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/18]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30 AM without a calendar date."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### Relative time [#since]

`since()` describes the distance from the time the page renders, such as **3 days ago**. Hover for the absolute date and time.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### Date detail [#date_style]

Import `DateStyle` from `halogen::table`. Choose `Short`, `Medium`, `Long` or `Full`. The default date style is `Medium`. This order infolist requests a long date with the month spelled out.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/19]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows November 14, 2026 with the month spelled out."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_style)

### Time detail [#time_style]

`time_style` controls the clock in `time()` and `date_time()`. The default `Short` omits seconds. This version requests `DateStyle::Medium` to include them.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/20]{meta='title="src/admin/resources/orders.rs" preview="Placed at shows 9:30:00 AM, including seconds."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

Use `date_tooltip()` to show the calendar date on hover or focus without changing the main value.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

Pair `date_time_tooltip()` with a relative placement time so the user can check the exact date and time.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/21]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

Use `time_tooltip()` beside a calendar date when the time of day is secondary.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

Pair `since_tooltip()` with an absolute timestamp to show elapsed time on hover or focus.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### Time zone [#timezone]

Use an IANA zone to show a shipment in warehouse time. This order entry uses `America/Chicago` regardless of the viewer's zone.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/22]{meta='title="src/admin/resources/orders.rs" preview="A Shipped, warehouse time entry showing Nov 15, 2026, 10:05 AM, the shipment in Chicago time."'}

An unknown zone fails when you build the entry. Calendar dates and wall times describe no instant to shift, so the builder rejects a zone on those columns.

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### Decimal places [#numeric]

Use `numeric` for a fixed number of decimal places. This product infolist shows two fractional digits for the price and uses the formatting locale's separators.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/24]{meta='title="src/admin/resources/products.rs" preview="Price shows 249.00 without a currency symbol."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### Currency [#money]

Pass `money` an ISO 4217 code. The builder uppercases the code and rejects anything other than three ASCII letters. Currency conventions set the precision unless you specify `numeric` too.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/25]{meta='title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### Formatting locale [#locale]

This order infolist fixes the total's formatting to US English. `locale` takes a BCP 47 tag and fails at build time for malformed tags. The entry's label still follows the panel language.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/26]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Lists

A stored or computed list can use lines or bullets. A relationship to several records can use the same presentation.

### Lines of values [#list]

Customer tags normally appear separated by commas. This `Infolist<Customer>` uses `list()` to give each tag its own line.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/27]{meta='title="src/admin/resources/customers.rs" preview="Tags lists wholesale and vip on separate lines."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### Bullet points [#bulleted]

Use `bulleted()` on the same column for a marker at the start of each line.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/28]{meta='title="src/admin/resources/customers.rs" preview="Tags shows wholesale and vip as two bullet points."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### Visible item limit [#limit_list]

In the customer resource's `infolist`, show the first five order numbers as badges. `limit_list` counts the remaining items. The response still includes every number.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/29]{meta='title="src/admin/resources/customers.rs" preview="An Orders entry with five order-number badges from #10263 to #10087 and a Show 2 more button."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit_list)

### List expansion [#expandable_limited_list]

Add `expandable_limited_list()` alongside `limit_list` to let users reveal and collapse those remaining badges without another request.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### Text separator [#separator]

Use `separator` when the product stores keywords in one string. The renderer splits at commas, trims each item and drops empty items. The component below shows the keywords as badges.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/30]{meta='title="src/admin/resources/products.rs" preview="A Keywords entry showing the headphones’ keywords as four badges: over-ear, noise cancelling, bluetooth and travel."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.separator)

## Markdown and HTML

The server sanitizes rich text before sending the entry state. The rich editor's allow-list keeps supported formatting and removes executable markup. [Content Security Policy](../deployment/csp.md) covers the browser's rules.

### Markdown

This order infolist gives notes the full grid width. `markdown()` converts their text to HTML before sanitization.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/31]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### HTML

For a product description stored as HTML, use `html()` directly. This full-width entry shows **Not written yet** when there's no description.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/32]{meta='title="src/admin/resources/products.rs" preview="A Description entry showing the headphones’ formatted text: a paragraph with bold active noise cancelling and a two-item bullet list."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.html)

### Attachments disk [#file_attachments_disk]

A [RichEditor](../forms/rich-editor.md) stores an attached image's path in the `data-id` of its `<img>`. Set `file_attachments_disk` beside `html()` to the disk the editor uses. The View page resolves that path into `src`. Images without `data-id` keep their existing `src`.

The `public` disk produces public URLs. Other disks default to signed URLs lasting 30 minutes.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_disk)

### Attachments visibility [#file_attachments_visibility]

Pass `FileVisibility::Public` or `FileVisibility::Private` to `file_attachments_visibility` to match the editor's URL setting. With visibility alone, the entry reads from the application's default disk.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_visibility)

## Relationship values [#textentryrelationship]

In the product resource's `infolist`, write both the relation and column as paths. The resource macro uses them to name this entry `category__name`.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/33]{meta='title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."'}

Each relation loads in a batch. A registered related resource supplies its scope and `view_any` check. A denial shows the placeholder. A relation to many records supplies a list.

Keep relationship entries out of forms and unbound modal infolists. Without the relation path in the resource method, Halogen can't name the entry.

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## Computed values [#textentrycomputed]

Give `TextEntry::computed` a name distinct from form fields and a typed callback over the record. The return type determines the formatters. This product entry subtracts cost from price when a cost exists. It protects the margin with the same ability as the cost.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/35]{meta='title="src/admin/resources/products.rs"'}

Use stored attributes in the callback. For information held by other records, use a relationship or an aggregate.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.computed)

## Values from another service [#textentryloaded]

A computed entry reads only the record. For a value that another service holds, such as where the carrier has an order, use `TextEntry::loaded`. It takes the same arguments as [`TextColumn::loaded`](../tables/relationship-columns.md#textcolumnloaded): a name, a closure that gives the record's key, and an async function that receives a `Vec` of keys and returns a `HashMap` of their values. This entry calls `deliveries`, the function of the orders list's loaded column, so one function serves both.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/delivery]{meta='title="src/admin/resources/orders.rs"'}

The name, `delivery`, also gives the default label. The View page calls the function with the record's key alone and waits for its answer, and so does a read of the record through the [HTTP API](../integrations/http-api.md) or the [MCP server](../integrations/mcp-server.md). In a [lazy section](entry-basics.md#sectionlazy), the entry loads once its section shows. A user whom the entry is hidden from causes no call.

An order that the carrier doesn't know shows the placeholder. An error from the function fails the request, so return an empty map when the page should show without the carrier's answer.

The map's value type decides the formatters, as a computed entry's return type does. The key implements `Serialize` and `DeserializeOwned` too, as a `String` or an integer does. A form never loads the value, so a `Form<Order>` doesn't compile with a loaded entry.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.loaded)

## Aggregates

In `OrderResource::infolist`, use `Order::items` to count lines, sum quantities, average unit prices and check for any items. A line with three units contributes one to the line count and three to the unit count.

::include[../../../rust/examples/shop/docs/infolists/src/text_entry.rs#infolists/text-entry/36]{meta='title="src/admin/resources/orders.rs"'}

| Method | Result |
|---|---|
| `count` | `i64` record count |
| `sum` | The column's numeric type, zero for no records |
| `avg` | `Option<f64>`, with a placeholder when no value contributes |
| `exists` | `bool` indicating whether any record matches |

The View query calculates each aggregate with a subquery without loading every item. A [lazy section](entry-basics.md#sectionlazy) runs it with that section's query. A related resource that soft-deletes records excludes trashed rows.

As with [table aggregates](../tables/text-column.md), the macro derives names such as `items_count` and `items_sum_quantity`. Write the relation and any value column as paths inside the resource method. Forms can't load aggregates. An unbound declaration fails boot.

```text
an infolist can't name an aggregate entry of a relation: write its relation as a path, as in `TextEntry::count(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.count)

## Testing

The [View test](../testing/resources.md) creates a product, opens its slug as an admin and checks the name before formatting. Use the entry name for related, aggregate and computed state too. Compare decimals as strings and timestamps in RFC 3339 form.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/text_entry.rs#infolists/text-entry/38]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
