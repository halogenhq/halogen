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

`TextEntry` displays a record value as text, a badge or formatted rich text.

## Usage

Show an order's summary in the resource's `infolist`:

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

**Binds to:** any model column, a computed value, or a column reached through a relation. Booleans display translated **Yes** or **No** labels. Timestamps display a date and time unless you select another format.

**Compiles only on:** compatible value types for typed formatting. Date options require `Timestamp`, `civil::Date` or `civil::DateTime`; numeric options require integers, floats or `Decimal`. Text rendering and splitting require text. List options accept lists and relationships. These constraints also accept optional values.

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

[Infolists](index.md#an-infolist-in-a-resource) shows the surrounding resource declaration.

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

`TextEntry` accepts the shared [entry options](entry-basics.md). Other value sources are [`TextEntry::relationship`](#textentryrelationship), [`TextEntry::state`](#textentrystate) and [aggregates](#aggregates).

## Text

### `prefix`

Place text before each value. Add an order-number prefix in the resource's `infolist`:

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

Place text after each value. Add a unit to the stock count in the product's `infolist`:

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

Truncate each text value after the specified number of characters. Cut text ends with an ellipsis and exposes its full value on hover.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### `words`

Truncate each value by word count, with an ellipsis and the complete text on hover. Word boundaries follow the browser's locale, including languages without spaces between words.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### `line_clamp`

Limit flowing text to the specified number of visible lines. Apply it to notes in the order's `infolist`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::notes).line_clamp(4)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.line_clamp)

### `without_wrap`

Keep text on one line and truncate it at the entry edge. Text wraps by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### `size`

Set `TextSize::ExtraSmall`, `Small`, `Medium` or `Large`; the default is `Small`. Typography types come from `halogen::table`. In the product's `infolist`, emphasize its name:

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

Choose a weight from `FontWeight::Thin` through `FontWeight::Black`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### `font_family`

Select `FontFamily::Sans`, `Serif` or `Mono`. Use monospace for a SKU in the product's `infolist`:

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

Place an icon before the value. In an order's `infolist`, identify its destination with a map pin:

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

Set the icon color. Without this option, the icon uses the muted text color.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### `icon_position`

Select `IconPosition::After` from `halogen::schema` to place the icon after the value. The default position is before it.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### `copyable`

Add a copy button named by the entry label, such as **Copy SKU**, and confirm the copy with a toast. It copies the underlying entry value before display formatting; lists copy as comma-separated items.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### `badge`

Display each value in a badge. Badges default to gray. In the order's `infolist`, give each status its enum label and color:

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

Choose the fallback color for values without a matching `colors` entry. Available colors are `Color::Primary`, `Success`, `Warning`, `Danger`, `Info` and `Gray`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### `colors`

Map values to colors with value-color pairs. An enum deriving `halogen::HasColor` supplies `OrderStatus::colors()`. Later mappings replace earlier ones for the same value.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### `labels`

Map values to display labels, or pass `OrderStatus::options()` from `halogen::HasOptions`. Unmapped values retain their stored representation. Later mappings replace earlier labels.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

Dates and times use the panel’s formatting locale. Timestamps use its time zone unless `timezone` overrides it. Calendar dates and wall times retain their stored date and clock time. Relative wall times are interpreted in the entry’s zone, or the panel’s zone by default. See [Time zones and formatting](../panels/time-zones.md).

### `date`

Display the calendar date, such as **Mar 4, 2026**, without a time.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### `date_time`

Display both date and time, such as **Mar 4, 2026, 2:30 PM**. In the order's `infolist`, format an optional shipment time:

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

Display the clock time without a date, such as **2:30 PM**.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### `since`

Display relative time, such as **3 days ago** or **in 2 hours**. Hovering over the time reveals its full date and time.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### `date_style`

Choose how much date detail to show with `DateStyle::Short`, `Medium`, `Long` or `Full`, imported from `halogen::table`. The default is `Medium`. Set a long date in the order's `infolist`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Placed at entry showing the first order’s date in long form, November 14, 2026 at 9:30 AM."}
# use app::*;
# use halogen::entries::*;
# use halogen::table::DateStyle;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::placed_at).date_time().date_style(DateStyle::Long)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_style)

### `time_style`

Choose time detail with `DateStyle::Short`, `Medium`, `Long` or `Full`. The default is `Short`; `Medium` includes seconds, while longer forms include zone information where applicable.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### `date_tooltip`

Display a date on hover and focus. An explicit shared `tooltip` takes precedence over date tooltip options.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### `date_time_tooltip`

Display both date and time on hover and focus. Pair it with relative time in the order's `infolist`:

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

Display the clock time on hover and focus, for example beside a date-only value.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### `since_tooltip`

Display relative time on hover and focus, for example beside an absolute date and time.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### `timezone`

Override the timestamp display zone with an IANA name. In the order's `infolist`, show shipment time at the warehouse:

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

An invalid zone panics while building the entry with `` `America/Chikago` isn't a time zone: `` followed by the lookup error. A calendar date or wall time rejects this option with:

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### `numeric`

Format a number with the specified decimal places in the panel’s formatting locale. For example, `numeric(2)` can display **1,234.50**.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### `money`

Format an amount using an ISO 4217 currency code and the panel’s formatting locale. Currency codes are converted to uppercase. The currency determines decimal places unless `numeric` overrides them. Format an order total in its `infolist`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Total entry showing the first order’s total as $378.00."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::total).money("USD")
# ,)) }
# fn main() {}
```

A code other than three ASCII letters panics while building the entry, for example: ``the currency of the `total` entry is an ISO 4217 code, such as "EUR", not "US$"``.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### `locale`

Override the numeric formatting locale with a BCP 47 tag such as `en-US` or `vi`. A malformed tag fails while building the entry.

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::entries::TextEntry;

use crate::models::Order;

TextEntry::new(Order::total).money("USD").locale("en-US")
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Lists

List columns, computed lists and relations to many display their values separated by commas. These options control their presentation in the browser.

### `list`

Display each item on its own line.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### `bulleted`

Display each item on its own line with a bullet.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### `limit_list`

Show the first specified number of items and a count of the remaining items. In the customer's `infolist`, cap the visible order numbers:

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

Let the user expand a list limited by `limit_list`. A button such as **Show 3 more** reveals the remaining items already sent to the browser, then offers to collapse them.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### `separator`

Split a text value at the given separator, trim surrounding whitespace and discard empty items. In the product's `infolist`, show comma-separated keywords as badges:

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

The server sanitizes rich text before sending it to the browser. The allow-list preserves content such as headings, lists, links and images while removing scripts, event attributes and unsafe URL schemes. [Content Security Policy](../production/csp.md) covers the panel’s browser policy.

### `markdown`

Render Markdown to HTML and sanitize the result with the [rich editor's](../forms/rich-editor.md) allow-list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### `html`

Sanitize stored HTML with the same allow-list. Private rich-editor attachments use signed image URLs. Rich-editor custom blocks are outside the allow-list. In the product's `infolist`, display its description:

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

Display a column from a related record, or a list of column values from a relation to many. Relationship lists accept the list formatting options. In the product's `infolist`, display its category name:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Category entry showing Headphones, the name of the headphones’ category."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::relationship(Product::category, Category::name).label("Category")
# ,)) }
# fn main() {}
```

Write the relation method as a path inside the resource's `infolist()`. The macro names the entry from the relation and column, such as `category__name`. Each relation loads in one query. If its model has a resource in the panel, that resource's [query scope](../resources/scoping.md) and `view_any` policy control the results. Denied relations show the placeholder. Without a registered related resource, those resource checks do not run.

Relationship entries cannot be form components. An infolist outside a resource, such as action modal content, cannot bind a relation and fails at boot with:

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## TextEntry::state

Compute a value from the record under an explicit entry name. Keep that name distinct from editable fields when the entry appears in a form. In the product's `infolist`, compute its margin and restrict it to admins:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::state("margin", |product: &Product| {
    product
        .cost
        .as_ref()
        .map(|cost| product.price.clone() - cost.clone())
})
.money("USD")
.placeholder("No cost set")
.visible_to(ProductPolicy::view_cost)
# ,)) }
# fn main() {}
```

The return type determines the available formatting methods. This closure returns `Option<Decimal>`, so it accepts `money`. The result is serialized to JSON. Relations are not loaded for the closure; use an [aggregate](#aggregates) for related-record calculations.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.state)

## Aggregates

`TextEntry::count`, `sum`, `avg` and `exists` calculate values over related records through subqueries in the query that loads the record. Declare them in the resource’s `infolist`:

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

Their constructors follow the [aggregate columns](../tables/relationship-columns.md) used in tables.

## Testing

Use `assert_infolist_entry_state` to compare the value sent to the View page. This reads stored, related or computed state before browser formatting: decimals serialize as strings, timestamps as RFC 3339, and rich text as sanitized HTML. [Test resource pages and writes](../testing/resources.md) covers resource assertions.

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
