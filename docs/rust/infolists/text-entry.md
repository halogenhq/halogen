---
title: TextEntry
description: Display text, badges, numbers, dates, lists and sanitized rich text from columns, relations, aggregates or computed values.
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

`TextEntry` displays a stored, related, aggregated or computed value as read-only text.

## Usage

Show order facts on View with type-appropriate formatting and labels.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's number as a heading over its status badge, customer, total in dollars, how long ago it was placed and its notes."}
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{FontWeight, TextSize};
use halogen::{HasColor, HasOptions};

use crate::models::{Customer, Order, OrderStatus};

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::number)
            .hidden_label()
            .prefix("#")
            .size(TextSize::Large)
            .weight(FontWeight::SemiBold)
            .column_span_full(),
        TextEntry::new(Order::status)
            .badge()
            .labels(OrderStatus::options())
            .colors(OrderStatus::colors()),
        TextEntry::relationship(Order::customer, Customer::name).label("Customer"),
        TextEntry::new(Order::total).money("USD"),
        TextEntry::new(Order::placed_at)
            .label("Placed")
            .since()
            .date_time_tooltip(),
        TextEntry::new(Order::notes)
            .line_clamp(4)
            .placeholder("No notes")
            .column_span_full(),
    ))
}
# fn main() {}
```

**Binds to:** Stored scalar and list values, related values, aggregates of related records, or a serializable result from `computed`. Formatting requires the corresponding text, numeric, temporal or list trait.

**Compiles only on:** the option’s value trait. Date methods require temporal values, numbers require numeric values and rich text requires text.

<details>
<summary><code>date_time()</code> on a text column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((TextEntry::new(Order::number).date_time(),))
}
# fn main() {}
```

```text
error[E0277]: a date component can't show a column of type `String`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Prefix](#prefix) | `prefix` | `impl Into<String>` | Adds text around each value. |
| [Suffix](#suffix) | `suffix` | `impl Into<String>` | Adds text around each value. |
| [Visible value limit](#limit) | `limit` | `u32` | Truncates characters or words. |
| [Word limit](#words) | `words` | `u32` | Truncates characters or words. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Caps visible text lines. |
| [Single line](#without_wrap) | `without_wrap` | — | Keeps text on one line. |
| [Size](#size) | `size` | `TextSize`, `FontWeight`, `FontFamily` | Sets typography. |
| [Weight](#weight) | `weight` | `TextSize`, `FontWeight`, `FontFamily` | Sets typography. |
| [Font family](#font_family) | `font_family` | `TextSize`, `FontWeight`, `FontFamily` | Sets typography. |
| [Icon](#icon) | `icon` | `Icon` | Adds an icon. |
| [Icon color](#icon_color) | `icon_color` | `Color`, `IconPosition` | Styles and places the icon. |
| [Icon position](#icon_position) | `icon_position` | `Color`, `IconPosition` | Styles and places the icon. |
| [Clipboard copying](#copyable) | `copyable` | — | Adds a copy button. |
| [Badges](#badge) | `badge` | — | Displays values as badges. |
| [Fallback color](#color) | `color` | `Color`, or value and `Color` pairs | Colors values. |
| [Value colors](#colors) | `colors` | `Color`, or value and `Color` pairs | Colors values. |
| [Value labels](#labels) | `labels` | value and label pairs | Replaces stored values with labels. |
| [Calendar date](#date) | `date` | — | Selects date or time formatting. |
| [Date and time](#date_time) | `date_time` | — | Selects date or time formatting. |
| [Clock time](#time) | `time` | — | Selects date or time formatting. |
| [Relative time](#since) | `since` | — | Selects date or time formatting. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Sets date or time detail. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Sets date or time detail. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | — | Selects a date tooltip format. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | — | Selects a date tooltip format. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | — | Selects a date tooltip format. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | — | Selects a date tooltip format. |
| [Time zone](#timezone) | `timezone` | IANA zone | Overrides the timestamp display zone. |
| [Decimal places](#numeric) | `numeric` | `u8` | Sets decimal places. |
| [Currency](#money) | `money` | ISO 4217 code | Formats a currency amount. |
| [Formatting locale](#locale) | `locale` | BCP 47 tag | Overrides the numeric formatting locale. |
| [Lines of values](#list) | `list` | — | Puts each list item on its own line. |
| [Bullet points](#bulleted) | `bulleted` | — | Puts each list item on its own line. |
| [Visible item limit](#limit_list) | `limit_list` | `u32` | Limits visible list items. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | — | Lets the user expand a limited list. |
| [Text separator](#separator) | `separator` | `impl Into<String>` | Splits text into items. |
| [Markdown](#markdown) | `markdown` | — | Renders sanitized rich text. |
| [HTML](#html) | `html` | — | Renders sanitized rich text. |
| [Attachments disk](#file_attachments_disk) | `file_attachments_disk` | disk name | Shows the HTML's stored images by their URLs. |
| [Attachments visibility](#file_attachments_visibility) | `file_attachments_visibility` | `FileVisibility` | Chooses public or signed URLs for those images. |

Also use the shared [entry options](entry-basics.md).

## Text

### Prefix

Add text before the displayed value with `prefix`. The prefix communicates context, such as an order’s number sign, without changing stored data.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Number entry showing the first order as #10263, with the # prefix before the stored number."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::number).prefix("#")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.prefix)

### Suffix

Append a unit or other text with `suffix`. It belongs to the display and is absent from the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock entry showing 25 units for the headphones, the unit suffix after the count."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::stock).numeric(0).suffix(" units")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix)

### Visible value limit [#limit]

Set a character count with `limit` to abbreviate a long value. Its full text remains available on hover.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wirel followed by an ellipsis."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name).limit(10),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### Word limit [#words]

Use `words` to shorten text at a word boundary. The tooltip retains the complete text so the abbreviated display does not conceal its contents.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless followed by an ellipsis."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name).words(2),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### Line limit [#line_clamp]

Use `line_clamp` to wrap a long value and stop it after the chosen number of lines. The value sent by the server remains complete.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Notes entry shows the first line of the delivery instructions and clips the rest."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::notes).line_clamp(1).column_span(1),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.line_clamp)

### Single line [#without_wrap]

Call `without_wrap()` to keep text on one line, clipped by the entry’s available width. Entries otherwise wrap their text.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### Size

Set the text size with a `TextSize`, such as `Large`. The default uses the panel’s small text size.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Name entry showing Aria Wireless Headphones in large, semibold type."}
# use app::*;
# use halogen::entries::*;
# use halogen::table::{FontWeight, TextSize};
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::name).size(TextSize::Large).weight(FontWeight::SemiBold)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.size)

### Weight

Choose a `FontWeight`, such as `SemiBold`, to distinguish a record’s identifying value. Weight changes presentation without changing its label or data.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### Font family [#font_family]

Choose `FontFamily::Mono` for codes and paths or another of the panel’s font families. The panel’s theme supplies the actual font.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An SKU entry showing AUD-1001 in a monospace font, with a copy button beside it."}
# use app::*;
# use halogen::entries::*;
# use halogen::table::FontFamily;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::sku).label("SKU").font_family(FontFamily::Mono).copyable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.font_family)

### Icon

Supply an `Icon` before the text. Built-in icons use typed variants; icons supplied by your asset module use `Icon::custom`.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Ships to entry with a map pin icon before United States, the first order’s destination."}
# use app::*;
# use halogen::entries::*;
# use halogen::Icon;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipping_country).label("Ships to").icon(Icon::MapPin)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon)

### Icon color [#icon_color]

Choose the icon’s `Color` independently of the value’s color. The default icon color is muted text.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A green map pin precedes United States in Shipping country."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::{Color, Icon};
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::shipping_country)
            .icon(Icon::MapPin)
            .icon_color(Color::Success),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### Icon position [#icon_position]

Set `IconPosition::After` to put the icon after the value. The default puts it before the text.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A map pin follows United States in Shipping country."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::Icon;
# use halogen::schema::IconPosition;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::shipping_country)
            .icon(Icon::MapPin)
            .icon_position(IconPosition::After),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### Clipboard copying [#copyable]

Enable `copyable()` to add a clipboard button beside the value. The button has an accessible name and confirms a successful copy. The display remains read-only.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### Badges [#badge]

Use `badge()` for compact categorical values. Its default appearance is gray; fixed colors and value mappings can distinguish statuses.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Status entry showing the first order’s status as a Shipped badge in its status colour."}
# use app::*;
# use halogen::entries::*;
# use halogen::{HasColor, HasOptions};
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::status)
    .badge()
    .labels(OrderStatus::options())
    .colors(OrderStatus::colors())
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.badge)

### Fallback color [#color]

Set a fixed `Color` for values that have no more specific color mapping. Select a panel color rather than embedding a CSS class.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Name entry shows Aria Wireless Headphones in green."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::Color;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name).color(Color::Success),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### Value colors [#colors]

Provide `(value, Color)` pairs keyed by the column’s value type. A repeated key replaces its earlier mapping. Enums implementing `HasColor` can supply their shared mapping with `colors()`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### Value labels [#labels]

Provide `(value, label)` pairs to show readable names for stored values. Unmapped values retain their own representation. A later pair replaces an earlier pair with the same key.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

### Calendar date [#date]

Use `date()` to show only the calendar date. Formatting follows the request’s locale; timestamp dates also follow its time zone.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Placed at shows Nov 14, 2026 without a clock time."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::placed_at).date(),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### Date and time [#date_time]

Use `date_time()` to show an absolute date and clock time. Nullable values use the placeholder when absent. The value’s type must support date formatting.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Shipped at entry showing the first order’s shipment as Nov 15, 2026, 4:05 PM."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at).date_time().placeholder("Not shipped yet")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time)

### Clock time [#time]

Use `time()` to show the clock component without a calendar date. The formatting locale determines clock notation.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Placed at shows 9:30 AM without a calendar date."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::placed_at).time(),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### Relative time [#since]

Use `since()` for relative text, such as **3 days ago**. A tooltip supplies the absolute date and time. Relative text depends on the time at which the page is drawn.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### Date detail [#date_style]

Set `DateStyle::Short`, `Medium`, `Long` or `Full` to choose date detail. `Medium` is the default; `Long` spells out the month.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Placed at shows November 14, 2026 with the month spelled out."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::table::DateStyle;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::placed_at).date().date_style(DateStyle::Long),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_style)

### Time detail [#time_style]

Set the clock detail with a `DateStyle`. The default `Short` omits seconds; `Medium` includes them. This accompanies a time or combined date-time format.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Placed at shows 9:30:00 AM, including seconds."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::table::DateStyle;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::placed_at).time().time_style(DateStyle::Medium),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

Add `date_tooltip()` to show an absolute calendar date on hover or keyboard focus while retaining the main value’s format.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

Add `date_time_tooltip()` to show both absolute date and clock time on hover or focus. It complements a relative main value.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::placed_at).since().date_time_tooltip()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

Add `time_tooltip()` when the clock time matters as supporting detail, for example beside a displayed calendar date.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

Add `since_tooltip()` to put relative time in the tooltip beside an absolute main value.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### Time zone [#timezone]

Override timestamp display with an IANA zone such as `Europe/Berlin`. Unknown zones fail while building the declaration. Calendar dates and wall times reject `timezone`, because they do not represent an instant to shift. The calendar or wall-time rejection is ``the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone` ``.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Shipped, warehouse time entry showing Nov 15, 2026, 10:05 AM, the shipment in Chicago time."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at)
    .label("Shipped, warehouse time")
    .date_time()
    .timezone("America/Chicago")
# ,)) }
# fn main() {}
```

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### Decimal places [#numeric]

Set the decimal-place count with `numeric`. The selected formatting locale supplies separators. Formatting changes the visible representation rather than the stored number.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Price shows 249.00 without a currency symbol."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::price).numeric(2),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### Currency [#money]

Pass a three-letter ISO 4217 currency code to `money`. Currency rules select decimal places unless `numeric` overrides them. Codes are uppercased; a value other than three ASCII letters fails while building the declaration.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::total).money("USD")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### Formatting locale [#locale]

Pass a BCP 47 language tag to `locale`, such as `de-DE`, to override number formatting. Malformed tags fail while building the declaration. This does not translate labels.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::total).money("USD").locale("en-US"),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Lists

### Lines of values [#list]

Use `list()` to display each list item on its own line. Without a list layout, items are comma-separated.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Tags lists wholesale and vip on separate lines."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((
        TextEntry::new(Customer::tags).list(),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### Bullet points [#bulleted]

Use `bulleted()` to place a bullet before each item on its own line. The underlying value remains a typed list.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Tags shows wholesale and vip as two bullet points."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((
        TextEntry::new(Customer::tags).bulleted(),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### Visible item limit [#limit_list]

Set `limit_list` to show an initial subset and the remaining-item count. The server still supplies the complete list.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="An Orders entry with five order-number badges from #10263 to #10087 and a Show 2 more button."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> { infolist.components((
TextEntry::relationship(Customer::orders, Order::number)
    .label("Orders")
    .badge()
    .prefix("#")
    .limit_list(5)
    .expandable_limited_list()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit_list)

### List expansion [#expandable_limited_list]

Call `expandable_limited_list()` beside `limit_list` to let users reveal and collapse the hidden items. Expanding uses values already sent to the page.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### Text separator [#separator]

Use `separator` to divide stored text into display items. Items are trimmed and empty items discarded. This does not change the model column’s type.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Keywords entry showing the headphones’ keywords as four badges: over-ear, noise cancelling, bluetooth and travel."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::keywords).separator(",").badge().placeholder("No keywords")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.separator)

## Markdown and HTML

Rich text is converted and sanitized on the server before it becomes entry state. The allow-list preserves supported formatting and removes executable markup. [Content Security Policy](../deployment/csp.md) describes the browser policy.

### Markdown

Use `markdown()` for stored Markdown text. The server converts it to HTML and applies the rich editor’s allow-list before sending it to the browser. Scripts and unsafe attributes are removed.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::new(Order::notes).markdown().column_span_full(),
    ))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### HTML

Use `html()` for stored rich-editor content. The server sanitizes it with the rich editor’s allow-list. Rich text can contain its own links, so table cells do not inherit the row link.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Description entry showing the headphones’ formatted text: a paragraph with bold active noise cancelling and a two-item bullet list."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::description)
    .html()
    .placeholder("Not written yet")
    .column_span_full()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.html)

### Attachments disk [#file_attachments_disk]

A [`RichEditor`](../forms/rich-editor.md) stores each attached image on its `file_attachments_disk` and keeps the image's path in the content, in the `data-id` of its `<img>`. Give the entry the same disk with `file_attachments_disk("local")` beside `html()`, and the View page puts each image's URL in its `src`: a public URL on the disk named `public`, and a signed URL that lasts 30 minutes on any other disk. An image without a `data-id` keeps the `src` it has.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_disk)

### Attachments visibility [#file_attachments_visibility]

Pass `FileVisibility::Public` or `FileVisibility::Private` to `file_attachments_visibility` when the images' URLs don't follow the disk's name, as the editor's setting of the same name does. Without `file_attachments_disk`, the entry reads the images from the default disk.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.file_attachments_visibility)

## Relationship values [#textentryrelationship]

Write the relation and related column as paths in the resource’s `infolist`. The macro names a value such as `category__name`; a relation to many supplies a list. Each relation loads in a batched query. A registered related resource contributes its scope and `view_any` policy; denial shows the placeholder. Relationship entries cannot appear in forms or unbound action-modal infolists.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::relationship(Product::category, Category::name).label("Category")
# ,)) }
# fn main() {}
```

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## Computed values [#textentrycomputed]

Give `TextEntry::computed` a name and a typed closure over the record. Its return type selects available formatting methods. Choose a name distinct from form fields. The closure receives stored attributes rather than loaded relations; use a relationship or aggregate for related data.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::computed("margin", |product: &Product| {
    product
        .cost
        .as_ref()
        .map(|cost| product.price.clone() - cost.clone())
})
.money("USD")
.placeholder("No cost set")
.visible_for(ProductPolicy::view_cost)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.computed)

## Aggregates

Use `TextEntry::count`, `sum`, `avg` and `exists` for values computed from a relation's records without loading them. Write the relation, and the related column that `sum` and `avg` take, as paths in the resource's `infolist`. The macro names each value as a [table's aggregate column](../tables/text-column.md) is, such as `items_count` or `items_sum_quantity`. The query that finds the View page's record computes it as a subquery, or the lazy section's query does when the entry sits in a [lazy section](entry-basics.md). Related records in the trash stay out of the value when the panel's resource of the related model soft-deletes them.

`count` gives an `i64`, `exists` a `bool`, `sum` the column's number type, 0 when there are no records, and `avg` an `Option<f64>`, which shows the placeholder when no record has a value. Numeric formatting follows that type. Aggregate entries show on the View page, so a form holds none.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};

use crate::models::{Order, OrderItem};

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((
        TextEntry::count(Order::items).label("Order lines"),
        TextEntry::sum(Order::items, OrderItem::quantity).label("Units"),
        TextEntry::avg(Order::items, OrderItem::unit_price)
            .label("Average line price")
            .money("USD"),
        TextEntry::exists(Order::items).label("Has items"),
    ))
}
# fn main() {}
```

An infolist built outside a resource's `infolist` has no name for the value, and the panel fails to boot:

```text
an infolist can't name an aggregate entry of a relation: write its relation as a path, as in `TextEntry::count(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.count)

## Testing

Use `assert_infolist_entry_state` to compare the serialized value before browser formatting. Decimals are strings and timestamps use RFC 3339. Related, aggregate and computed states use their declared names. [Test resource pages and writes](../testing/resources.md) covers the View assertions.

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_name(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() { name: "Aria Wireless Headphones" }).await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_infolist_entry_state("name", "Aria Wireless Headphones");
    Ok(())
}
```

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
