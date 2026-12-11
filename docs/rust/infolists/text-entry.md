---
title: TextEntry
description: Display text, badges, numbers, dates, lists and sanitized rich text from columns, relations or computed values.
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
roadmap: [P33]
---

`TextEntry` displays stored, related or computed values as text, badges, numbers, dates, lists or rich text.

## Usage

Arrange an order’s summary in the resource’s infolist:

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

**Binds to:** model columns, computed values and columns reached through relations. Booleans use translated **Yes** or **No** labels. Timestamps display a date and time unless another format is selected.

**Compiles only on:** types compatible with the chosen formatter. Date options accept `Timestamp`, `civil::Date` and `civil::DateTime`; numeric options accept integers, floats and `Decimal`. Rich text and splitting require text. List options accept lists and relationships. Optional values retain these options.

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

[Infolists](index.md#an-infolist-in-a-resource) shows how to declare the surrounding resource.

## Options

| Method | Takes | Does |
|---|---|---|
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Adds text around each value |
| [`limit`](#limit), [`words`](#words) | `u32` | Truncates characters or words |
| [`line_clamp`](#line_clamp) | `u8` | Caps visible text lines |
| [`without_wrap`](#without_wrap) | — | Keeps text on one line |
| [`size`](#size), [`weight`](#weight), [`font_family`](#font_family) | `TextSize`, `FontWeight`, `FontFamily` | Sets typography |
| [`icon`](#icon) | `Icon` | Adds an icon |
| [`icon_color`](#icon_color), [`icon_position`](#icon_position) | `Color`, `IconPosition` | Styles and places the icon |
| [`copyable`](#copyable) | — | Adds a copy button |
| [`badge`](#badge) | — | Displays values as badges |
| [`color`](#color), [`colors`](#colors) | `Color`, or value and `Color` pairs | Colors values |
| [`labels`](#labels) | value and label pairs | Replaces stored values with labels |
| [`date`](#date), [`date_time`](#date_time), [`time`](#time), [`since`](#since) | — | Selects date or time formatting |
| [`date_style`](#date_style), [`time_style`](#time_style) | `DateStyle` | Sets date or time detail |
| [`date_tooltip`](#date_tooltip), [`date_time_tooltip`](#date_time_tooltip), [`time_tooltip`](#time_tooltip), [`since_tooltip`](#since_tooltip) | — | Selects a date tooltip format |
| [`timezone`](#timezone) | IANA zone | Overrides the timestamp display zone |
| [`numeric`](#numeric) | `u8` | Sets decimal places |
| [`money`](#money) | ISO 4217 code | Formats a currency amount |
| [`locale`](#locale) | BCP 47 tag | Overrides the numeric formatting locale |
| [`list`](#list), [`bulleted`](#bulleted) | — | Puts each list item on its own line |
| [`limit_list`](#limit_list) | `u32` | Limits visible list items |
| [`expandable_limited_list`](#expandable_limited_list) | — | Lets the user expand a limited list |
| [`separator`](#separator) | `impl Into<String>` | Splits text into items |
| [`markdown`](#markdown), [`html`](#html) | — | Renders sanitized rich text |

`TextEntry` accepts the shared [entry options](entry-basics.md). Other value sources are [`TextEntry::relationship`](#textentryrelationship), [`TextEntry::computed`](#textentrycomputed) and [aggregates](#aggregates).

## Text

### `prefix`

Place text before each value. Prefix the order number in its resource infolist:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Number entry showing the first order as #10263, with the # prefix before the stored number."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::number).prefix("#")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.prefix)

### `suffix`

Place text after each value. Label the product’s stock count with its unit:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock entry showing 25 units for the headphones, the unit suffix after the count."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::stock).numeric(0).suffix(" units")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix)

### `limit`

Keep the first specified number of characters, followed by an ellipsis. Hover reveals the full value. This product name is limited to ten characters:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### `words`

Keep the first specified number of words, followed by an ellipsis. Hover reveals the full text. Word boundaries follow the browser’s locale, including languages without spaces. Limit the product name to two words:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### `line_clamp`

Restrict flowing text to a number of visible lines. The delivery instructions occupy one line, with the remaining text clipped:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.line_clamp)

### `without_wrap`

Keep the value on one line and truncate it at the entry’s edge. Values wrap by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### `size`

Choose `TextSize::ExtraSmall`, `Small`, `Medium` or `Large` from `halogen::table`. The default is `Small`. Emphasize the product name with a larger size:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.size)

### `weight`

Choose `FontWeight::Thin` through `FontWeight::Black`. The [size sample](#size) combines a large name with `FontWeight::SemiBold`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### `font_family`

Choose `FontFamily::Sans`, `Serif` or `Mono`. A SKU can use monospace type:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.font_family)

### `icon`

Place an icon before the value. A map pin identifies the order’s destination:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon)

### `icon_color`

Set the icon’s color independently of the text. Icons use muted text color by default. This destination has a green map pin:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### `icon_position`

Move the icon after the value with `halogen::schema::IconPosition::After`. Icons precede values by default:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### `copyable`

Provide a copy button named after the entry, such as **Copy SKU**. Copying displays a toast and uses the underlying value before formatting. Lists copy as comma-separated items.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### `badge`

Put each value inside a badge; the default badge color is gray. Enum labels and colors give an order status its presentation:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.badge)

### `color`

Choose the fallback color for a value without a matching `colors` pair. The choices are `Color::Primary`, `Success`, `Warning`, `Danger`, `Info` and `Gray`. This product name uses success color:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### `colors`

Associate values with colors. An enum deriving `halogen::HasColor` supplies pairs through `OrderStatus::colors()`. For repeated values, the last color replaces earlier mappings.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### `labels`

Associate values with display text, or use `OrderStatus::options()` from `halogen::HasOptions`. Unmapped values display their stored representation. For a repeated value, the last label wins.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

The panel supplies the formatting locale and time zone. `timezone` overrides the zone for timestamps. Calendar dates and wall times keep their stored date and clock time; relative wall times are interpreted in the entry’s zone, or the panel’s zone when none is set. [Time zones and formatting](../panels/time-zones.md) covers those defaults.

### `date`

Display a calendar date without its clock time:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### `date_time`

Display both the calendar date and clock time. An optional shipment timestamp can include an empty-value placeholder:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Shipped at entry showing the first order’s shipment as Nov 15, 2026, 4:05 PM."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at).date_time().placeholder("Not shipped yet")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time)

### `time`

Display a clock time without its calendar date:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### `since`

Display a relative value such as **3 days ago** or **in 2 hours**. Hover reveals the full date and time.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### `date_style`

Choose date detail with `halogen::table::DateStyle::Short`, `Medium`, `Long` or `Full`. The default is `Medium`; the long style spells out the month:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_style)

### `time_style`

Choose clock detail with `DateStyle::Short`, `Medium`, `Long` or `Full`. The default is `Short`. `Medium` adds seconds; longer styles include zone information where applicable:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### `date_tooltip`

Show the calendar date on hover and focus. An explicit shared `tooltip` overrides date tooltip options.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### `date_time_tooltip`

Show the calendar date and clock time on hover and focus. This pairs with a relative value:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::placed_at).since().date_time_tooltip()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_time_tooltip)

### `time_tooltip`

Show the clock time on hover and focus, for example when the entry displays only a calendar date.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### `since_tooltip`

Show a relative time on hover and focus, for example alongside an absolute timestamp.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### `timezone`

Choose an IANA zone for timestamp display. This shipment uses the warehouse’s Chicago time:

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

An invalid zone panics when the entry is built with `` `America/Chikago` isn't a time zone: `` followed by the lookup error. Calendar dates and wall times reject this option:

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### `numeric`

Choose the decimal places used by the panel’s formatting locale. Format a product price with two places and no currency symbol:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### `money`

Format a value with an ISO 4217 currency code and the panel’s formatting locale. Codes are uppercased. The currency sets decimal places unless `numeric` overrides them:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::total).money("USD")
# ,)) }
# fn main() {}
```

A code that is not three ASCII letters panics while building the entry, for example: ``the currency of the `total` entry is an ISO 4217 code, such as "EUR", not "US$"``.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### `locale`

Override number formatting with a BCP 47 language tag, such as `en-US` or `vi`. A malformed tag fails when the entry is built:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::entries::TextEntry;

use crate::models::Order;

TextEntry::new(Order::total).money("USD").locale("en-US")
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Lists

List columns, computed lists and relations to many display comma-separated values by default. Choose a line layout, bullets or a visible-item limit with the following options.

### `list`

Give each item its own line. The customer’s two stored tags appear separately:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### `bulleted`

Give each item its own line and a bullet:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### `limit_list`

Limit the visible items and show how many remain. The customer’s orders can appear as five badges with an expansion button:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit_list)

### `expandable_limited_list`

Offer a button for items hidden by `limit_list`. **Show 3 more**, for example, reveals items already sent to the browser. The button then offers to collapse the list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### `separator`

Split text into items at the chosen separator. Surrounding whitespace is trimmed and empty items are discarded. The product’s keywords become four badges:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Keywords entry showing the headphones’ keywords as four badges: over-ear, noise cancelling, bluetooth and travel."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::keywords).separator(",").badge().placeholder("No keywords")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.separator)

## Markdown and HTML

Rich text is sanitized on the server before it reaches the browser. The allow-list preserves headings, lists, links and images while removing scripts, event attributes and unsafe URL schemes. [Content Security Policy](../deployment/csp.md) describes the browser policy.

### `markdown`

Convert Markdown to HTML, then sanitize it with the [rich editor’s](../forms/rich-editor.md) allow-list. Plain text, such as these delivery instructions, is valid Markdown too:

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

The server performs the conversion. Shop’s order notes contain no Markdown emphasis or list syntax.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### `html`

Sanitize stored HTML with the same allow-list. Private rich-editor attachments receive signed image URLs. Rich-editor custom blocks are excluded from the allow-list. The product description retains its paragraph and list formatting:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.html)

## TextEntry::relationship

Display a related record’s column, or a list of column values from a relation to many. Lists from relations accept list formatting options. The product’s category uses its related name:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::relationship(Product::category, Category::name).label("Category")
# ,)) }
# fn main() {}
```

Write the relation method as a path in the resource’s `infolist()`. The macro names the entry after the relation and column, for example `category__name`. Each relation loads in one query. If the related model has a panel resource, its [query scope](../resources/scoping.md) and `view_any` policy restrict results. Denied relations show the placeholder. Without that resource, those resource checks do not run.

Relationship entries cannot appear in forms. An infolist outside a resource, including action modal content, cannot bind the relation and fails at boot:

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## TextEntry::computed

Compute a value from a record and give the entry an explicit name. Use a name distinct from editable fields when placing the entry in a form. This product infolist computes the margin and restricts it to admins:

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

The return type selects the formatting methods. This `Option<Decimal>` result accepts `money` and serializes to JSON. The closure receives no loaded relations; use an [aggregate](#aggregates) for related-record calculations.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.state)

## Aggregates

Calculate related-record values with `TextEntry::count`, `sum`, `avg` and `exists`. Their subqueries run in the query that loads the record. Declare them in the resource’s infolist:

```rust,ignore {title="src/admin/resources/orders.rs"}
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
```

These constructors follow the table’s [aggregate columns](../tables/relationship-columns.md).

## Testing

Use `assert_infolist_entry_state` to compare the value sent to View, before browser formatting. Decimals are strings, timestamps use RFC 3339, and rich text is sanitized HTML. The assertion accepts stored, related and computed state. [Test resource pages and writes](../testing/resources.md) covers the resource helpers:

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

- Reference: [Entry basics](entry-basics.md)
- Reference: [`TextColumn`](../tables/text-column.md), the same formatting on a list
- Guide: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
