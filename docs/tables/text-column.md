---
title: TextColumn
description: Display typed values as text, badges, dates, numbers, money, lists, Markdown or HTML.
type: reference
related:
  - tables/column-basics
  - tables/relationship-columns
  - tables/search
  - tables/icon-column
  - testing/tables
prerequisites:
  - tables
filament: TextColumn
---

`TextColumn` displays a record value as text, with formatting options selected by the column's type.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A list of orders: numbers with their shipping country, status badges, totals in dollars, placed dates and notes cut short."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FontWeight, Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number)
                .label("Order")
                .prefix("#")
                .weight(FontWeight::SemiBold)
                .description(Order::shipping_country)
                .searchable(),
            TextColumn::new(Order::status)
                .badge()
                .labels(OrderStatus::options())
                .colors(OrderStatus::colors())
                .icon_using(|order: &Order| Some(order.status.icon())),
            TextColumn::new(Order::total).money("USD").sortable(),
            TextColumn::new(Order::placed_at)
                .label("Placed")
                .date_time()
                .since_tooltip()
                .sortable(),
            TextColumn::new(Order::notes).limit(60).placeholder("No notes"),
        ))
    }
}
# fn main() {}
```

The orders list formats its status, total and placement time while keeping the order number as text.

**Binds to:** any model column. Booleans display localized **Yes** or **No**. Unformatted values display their stored representation.

**Compiles only on:** the value types supported by each method. Date methods require dates or timestamps; numeric methods require numbers; list methods require lists; search, Markdown and HTML methods require text. Nullable forms are supported. The example below shows the compiler rejecting date formatting on a string.

<details>
<summary><code>date_time()</code> on a text column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::{Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((TextColumn::new(Order::number).date_time(),))
}
# fn main() {}
```

```text
error[E0277]: a date component can't show a column of type `String`
 --> src/admin/resources/orders.rs:6:51
  |
6 |     table.columns((TextColumn::new(Order::number).date_time(),))
  |                                                   ^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
  |
  = help: the trait `DateTime` is not implemented for `String`
  = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`sort_collation`](#sort_collation) | `Collation` | Sorts text by code point |
| [`searchable`](#searchable) | | Adds the column to the list's search (on text) |
| [`without_search_folding`](#without_search_folding) | | Matches case and accents exactly |
| [`searchable_individually`](#searchable_individually) | | Gives the column a search box of its own |
| [`without_global_search`](#without_global_search) | | Keeps the column out of the list's search |
| [`description`](#description) | a model column | Shows another column under the value |
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text before or after the value |
| [`placeholder`](#placeholder), [`default`](#default) | text, or a value of the column's type | What an empty cell shows |
| [`limit`](#limit), [`words`](#words) | `u32` | Cuts long text |
| [`wrap`](#wrap), [`line_clamp`](#line_clamp) | `u8` for `line_clamp` | Lets text run onto several lines |
| [`size`](#size), [`weight`](#weight), [`font_family`](#font_family) | `TextSize`, `FontWeight`, `FontFamily` | The text's look |
| [`icon`](#icon) | `Icon` | An icon before the value |
| [`copyable`](#copyable) | | A button that copies the value |
| [`tooltip`](#tooltip) | `impl Into<String>` | Text on hover or focus |
| [`badge`](#badge) | | Draws the value as a badge |
| [`color`](#color), [`colors`](#colors) | `Color`, or pairs of a value and a `Color` | Colors the value |
| [`labels`](#labels) | pairs of a value and a label | Shows a label in place of a value |
| [`date`](#date), [`date_time`](#date_time), [`time`](#time), [`since`](#since) | | Formats a moment |
| [`date_style`](#date_style), [`time_style`](#time_style) | `DateStyle` | How much of a date or time is written out |
| [`date_tooltip`](#date_tooltip), [`date_time_tooltip`](#date_time_tooltip), [`time_tooltip`](#time_tooltip), [`since_tooltip`](#since_tooltip) | | The moment in another form on hover |
| [`timezone`](#timezone) | IANA zone | Shows a timestamp in another zone |
| [`numeric`](#numeric) | `u8` decimals | Formats a number |
| [`money`](#money) | ISO 4217 code | Formats an amount of money |
| [`divide_by`](#divide_by) | `u32` | Divides before formatting, for cents |
| [`locale`](#locale) | BCP 47 tag | Formats in another locale |
| [`compact`](#compact) | | Shortens a number, as "1.2K" |
| [`list`](#list), [`bulleted`](#bulleted) | | A list's items one per line |
| [`limit_list`](#limit_list), [`expandable_limited_list`](#expandable_limited_list) | `u32` | Shows a list's first items |
| [`separator`](#separator) | `impl Into<String>` | Cuts text into a list's items |
| [`markdown`](#markdown), [`html`](#html) | | Renders text as Markdown or HTML |
| [`description_using`](#description_using) | `Fn(&M) -> Option<String>` | Each record's line under the value |
| [`tooltip_using`](#tooltip_using) | `Fn(&M) -> Option<String>` | Each record's tooltip |
| [`color_using`](#color_using) | `Fn(&M) -> Option<Color>` | Each record's color |
| [`icon_using`](#icon_using) | `Fn(&M) -> Option<Icon>` | Each record's icon |
| [`action`](#action) | an action type | Runs a record action from the cell |
| [`without_click`](#without_click) | | Leaves clicks on the cell alone |

The examples below belong in the resource's `table` method. `TextColumn` also accepts the shared [column options](column-basics.md). For relation, aggregate and computed constructors, see [Relationship and aggregate columns](relationship-columns.md).

## Finding records

### `sortable`

Enables header and menu sorting by the stored value. [Sort a table](sort.md) covers defaults, multiple levels and null placement.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### `sort_collation`

Selects character ordering with `Collation::Binary`. Use it for codes or paths whose case matters. Without it, text follows the database's normal text collation.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).sortable().sort_collation(Collation::Binary)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_collation)

### `searchable`

Includes a `String` or `Option<String>` column in global search. [Search a table](search.md) explains folding, modes and indexes.

```rust,standalone_crate {preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::name).searchable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

### `without_search_folding`

Preserves case and accents when matching this column, for identifiers such as SKUs.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).searchable().without_search_folding()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_search_folding)

### `searchable_individually`

Adds a separate input for this column. The URL records it as `search_columns[email]=..`. Global search still includes the column unless you opt out.

```rust,standalone_crate {preview="An Email column with both customers' addresses under the list's search box and a Search Email box of its own."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::email).searchable_individually()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable_individually)

### `without_global_search`

Excludes an individually searchable column from the global input. Its own input remains available.

```rust,standalone_crate {preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone)
    .searchable_individually()
    .without_global_search()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_global_search)

## Text

### `description`

Displays another model column beneath the value in smaller, muted text. On a mobile card, the description accompanies the title.

```rust,standalone_crate {preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).description(Order::shipping_country)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description)

### `prefix`

Adds display text before each value. The stored value stays unchanged.

```rust,standalone_crate {preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).prefix("#")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.prefix)

### `suffix`

Adds display text after each value, such as a unit.

```rust,standalone_crate {preview="A Stock column reading 25 units for the headphones and 64 units for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).suffix(" units")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.suffix)

### `placeholder`

Displays muted text when the cell has no value.

```rust,standalone_crate {preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().placeholder("Not shipped")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.placeholder)

### `default`

Supplies a display value for an empty cell. The column applies its labels and formatting to that value.

```rust,standalone_crate {preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).default(String::from("Not given"))
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.default)

### `limit`

Truncates text after the specified number of characters. Hovering reveals the full text.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).limit(60)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit)

### `words`

Truncates text by word count, using locale word segmentation. Hovering reveals the full text.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).words(12)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.words)

### `wrap`

Allows text to occupy multiple lines instead of keeping the cell on one line.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note wrapped over several lines, and dashes for the orders without notes."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).wrap()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap)

### `line_clamp`

Wraps text and limits its display to the specified number of lines.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).line_clamp(2)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.line_clamp)

### `size`

Chooses a `TextSize` between `ExtraSmall` and `Large`. The table defaults to `Small`.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).size(TextSize::ExtraSmall)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.size)

### `weight`

Chooses a `FontWeight` between `Thin` and `Black`.

```rust,standalone_crate {preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::name).weight(FontWeight::SemiBold)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.weight)

### `font_family`

Uses the panel's `Sans`, `Serif` or `Mono` font. Monospace suits identifiers whose characters need to line up.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).font_family(FontFamily::Mono)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.font_family)

### `icon`

Places the same icon before each value. Use [`icon_using`](#icon_using) to choose it from each record.

```rust,standalone_crate {preview="A Shipping country column with a map pin before United States, United Kingdom and France."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::Icon;

# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipping_country).icon(Icon::MapPin)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon)

### `copyable`

Adds a clipboard button and a confirmation toast. The cell does not carry the row link.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).copyable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.copyable)

### `tooltip`

Adds an explanation shown on hover or keyboard focus. Use [`tooltip_using`](#tooltip_using) for record-specific text. A tooltip cell does not carry the row link.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::total).money("USD").tooltip("Shipping included")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip)

## Badges and colors

### `badge`

Displays each value in a badge. A list gets one badge per item. Badges default to gray.

```rust,standalone_crate {preview="A Status column with active in a gray badge for both products."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::status).badge()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.badge)

### `color`

Sets a fallback color for values without a matching entry in [`colors`](#colors). The panel's [colors](../panels/colors.md) define the available tones.

```rust,standalone_crate {preview="A Country column with United States and United Kingdom in teal badges."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::Color;

# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::country).badge().color(Color::Info)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color)

### `colors`

Maps typed values to colors. Later entries for the same value replace earlier ones. An enum implementing `HasColor` supplies this map through `colors()`.

```rust,standalone_crate {preview="A Status column of badges with the statuses' labels and colors: Shipped in blue, Processing in teal and Pending in amber."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::{HasColor, HasOptions};

# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::status)
    .badge()
    .labels(OrderStatus::options())
    .colors(OrderStatus::colors())
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.colors)

### `labels`

Replaces matching stored values with labels and displays unmatched values directly. An enum implementing `HasOptions` supplies labels through `options()`.

```rust,standalone_crate {preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::featured).labels([(true, "Featured"), (false, "Not featured")])
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.labels)

## Dates and times

Date formatting uses the request's formatting locale and the [panel's time zone](../panels/time-zones.md). Calendar dates and wall times retain their stored day and time.

### `date`

Displays a date without a time, for example "Mar 4, 2026" in an English locale.

```rust,standalone_crate {preview="A Customer since column with each customer's join date, Nov 3, 2025 and Nov 18, 2025."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::created_at).label("Customer since").date()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date)

### `date_time`

Displays the date and time, for example "Mar 4, 2026, 2:30 PM".

```rust,standalone_crate {preview="A Placed at column with each order's date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time)

### `time`

Displays the time without its date, for example "2:30 PM".

```rust,standalone_crate {preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).time()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time)

### `since`

Displays relative time, such as "3 days ago" or "in 2 hours". The full date and time appear on hover.

```rust,standalone_crate {preview="A Placed at column giving each order's placement as relative time, counted back from today."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since)

### `date_style`

Selects the date's detail level: `Short`, `Medium`, `Long` or `Full`. The default is `Medium`.

```rust,standalone_crate {preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date().date_style(DateStyle::Long)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_style)

### `time_style`

Selects the time's detail level. The default `Short` omits seconds; `Medium` includes them.

```rust,standalone_crate {preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().time_style(DateStyle::Medium)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_style)

### `date_tooltip`

Shows the date in a tooltip while preserving the cell's main format.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since().date_tooltip()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_tooltip)

### `date_time_tooltip`

Shows both date and time in a tooltip.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since().date_time_tooltip()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time_tooltip)

### `time_tooltip`

Shows the time in a tooltip, for example beside a displayed date.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date().time_tooltip()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_tooltip)

### `since_tooltip`

Shows relative time in a tooltip beside the main value.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().since_tooltip()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since_tooltip)

### `timezone`

Overrides the request's time zone with an IANA zone for timestamp formatting. An unknown zone fails at boot. Applying a zone to `civil::Date` or `civil::DateTime` also fails because those values have no zone.

```rust,standalone_crate {preview="A Shipped at column with 10263's shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().timezone("Europe/Berlin")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.timezone)

## Numbers

Number formatting uses the request's formatting locale. Numeric columns align at the end of their cells unless you set another alignment.

### `numeric`

Formats a number with the specified decimal places. For example, `numeric(2)` can display "1,234.50" in an English locale.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.numeric)

### `money`

Formats an amount using an ISO 4217 currency code. Currency defaults determine decimal places unless [`numeric`](#numeric) overrides them. Codes must contain three letters or the panel fails to boot.

```rust,standalone_crate {preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::price).money("USD")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.money)

### `divide_by`

Divides before display, such as converting cents to currency units. Exports apply the same division. A zero divisor fails at boot.

```rust,standalone_crate {preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(1).divide_by(12).suffix(" dozen")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.divide_by)

### `locale`

Overrides the request's number-formatting locale with a BCP 47 language tag. Invalid tags fail at boot.

```rust,standalone_crate {preview="A Total column in euros written the German way: 378,00 €, 129,00 € and 64,50 €."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::total).money("EUR").locale("de-DE")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.locale)

### `compact`

Uses abbreviated numeric notation, such as "1.2K" or "$12M", according to the selected locale.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).compact()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.compact)

## Lists

Lists display comma-separated items by default. With [`badge`](#badge), each item occupies its own badge.

### `list`

Places each list item on a separate line.

```rust,standalone_crate {preview="A Files column listing each product's photo paths one per line, three for the headphones and one for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").list()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.list)

### `bulleted`

Places each item on a separate line with a bullet.

```rust,standalone_crate {preview="A Files column listing each product's photo paths as bullet points, three for the headphones and one for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").bulleted()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.bulleted)

### `limit_list`

Displays the first items up to the limit, then reports how many remain.

```rust,standalone_crate {preview="A Files column with the headphones' first two photo paths followed by and 1 more, and the earbuds' single path."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").list().limit_list(2)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit_list)

### `expandable_limited_list`

Adds a control to expand and collapse items hidden by [`limit_list`](#limit_list).

```rust,standalone_crate {preview="An Images column with the headphones' first two photo paths and a Show 1 more link, and the earbuds' single path."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images)
    .list()
    .limit_list(2)
    .expandable_limited_list()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.expandable_limited_list)

### `separator`

Splits a text value at the specified separator, trims items and omits empty items. Items display with commas or badges. This remains a text column, so methods requiring a typed list do not compile on it.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note split at its semicolon into two gray badges, each cut at the column's width, and dashes for the other orders."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).separator(";").badge()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.separator)

## Markdown and HTML

### `markdown`

Converts text to HTML on the server and sanitizes it with the [rich editor](../forms/rich-editor.md) allow-list. Formatting and permitted links remain; script elements and event handlers are removed.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).markdown().line_clamp(2)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.markdown)

### `html`

Sanitizes stored HTML on the server before sending it to the page. Search matches the database text. HTML and Markdown cells do not carry the row link because their content can contain links.

```rust,standalone_crate {preview="A Description column with each product's formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::description).html().line_clamp(3)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.html)

## Per record

These closures run on the server once per returned record. They can read model attributes absent from the table without sending those attributes as separate values. A `None` result retains the corresponding fixed option.

### `description_using`

Computes the text beneath the value from the record. It replaces a fixed [`description`](#description) when it returns text.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).description_using(|order: &Order| {
    order.shipped_at.map(|_| format!("Shipped to {}", order.shipping_country))
})
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description_using)

### `tooltip_using`

Computes hover and focus text for each record.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).tooltip_using(|order: &Order| order.notes.clone())
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip_using)

### `color_using`

Overrides [`color`](#color) and [`colors`](#colors) when the closure returns a color.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::Color;

# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).color_using(|product: &Product| {
    match product.stock {
        0 => Some(Color::Danger),
        1..10 => Some(Color::Warning),
        _ => None,
    }
})
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color_using)

### `icon_using`

Overrides the fixed [`icon`](#icon) when the closure returns an icon.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::{HasIcon, Icon};

# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::status).icon_using(|order: &Order| Some(order.status.icon()))
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon_using)

## Clicks

### `action`

Runs a [record action](../actions/placing-actions.md) from the cell. The action must be declared in `record_actions`, or boot fails. Rows without an enabled action display the ordinary value. The accessible button name combines the value and action, such as "Pending: Mark as shipped".

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use crate::admin::actions::MarkAsShipped;

# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::status).badge().action::<MarkAsShipped>()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.action)

### `without_click`

Prevents the cell from carrying the row link, allowing text selection without opening the record. Interactive cells with `copyable`, `tooltip` or `action` also stay outside that link.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).without_click()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_click)

## Testing

Use `assert_table_column_exists(Order::total)` to check that a user receives the column. The records prop exposes values by column name; `equals("records.data.0.total", "149.90")` checks one. [Test tables](../testing/tables.md) describes the response assertions.

```rust,no_run,test_harness {title="tests/tables.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_exposes_its_declared_values(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_table_column_exists(Order::total);
    Ok(())
}
```

## See also

- Reference: [Column basics](column-basics.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Guide: [Search a table](search.md)
- Testing: [Test tables](../testing/tables.md)
