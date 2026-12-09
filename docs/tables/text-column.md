---
title: TextColumn
description: A table column that shows a value as text or a badge, formatted as a date, a number, money, a list, Markdown or HTML by the column's type.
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
preview: "A list of orders: numbers with their shipping country, status badges, totals in dollars, placed dates and notes cut short."
---

`TextColumn` is a table column that shows a record's value as text or as a badge, formatted by the value's type.

## Usage

The orders list shows each order's number, status, total and time as text, each in its own form:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

**Binds to:** a column of any type. A `bool` reads **Yes** or **No** in the viewer's language. A value without a formatting option shows as the record holds it.

**Compiles only on the right type.** Each formatting option exists only where the value suits it: the date options on a `Timestamp`, a `civil::Date` or a `civil::DateTime`, the number options on an integer, a float or a `Decimal`, the list options on a `Vec` or a `Json<Vec<_>>`, and the search and Markdown options on text, each also inside an `Option`. Anything else is a compile error that names the type:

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

`TextColumn` also takes every [column option](column-basics.md), such as `label`, `toggleable` and `visible_when`. Its other constructors, `relationship`, `count`, `exists`, `sum`, `avg` and `computed`, are on [Relationship and aggregate columns](relationship-columns.md).

## Finding records

### `sortable`

Lets users sort the list by the column. [Sort a table](sort.md) covers several levels, default orders and empty values. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### `sort_collation`

Sorts a text column by code point with `Collation::Binary`, capitals first, as codes and paths want. Text sorts alphabetically, capitals and small letters together, without it.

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

Adds the column to the list's search, which ignores case and accents. Only on a `String` or an `Option<String>`. [Search a table](search.md) covers the search modes and their indexes.

```rust,standalone_crate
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

Matches the column's text exactly, case and accents as typed, for codes such as a SKU.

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

Gives the column a search box of its own, as "Search Email", which keeps the records whose column contains each of its words. The URL carries it as `search_columns[email]=..`, and the column stays in the list's search too.

```rust,standalone_crate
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

Leaves a column with a box of its own out of the list's search, so it is searched only through that box.

```rust,standalone_crate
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

Shows another column of the record under the value, small and muted, as an order's shipping country under its number. On a phone's card it stays under the card's title.

```rust,standalone_crate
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

Writes text before the value, such as a `#` before an order's number.

```rust,standalone_crate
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

Writes text after the value, such as a unit.

```rust,standalone_crate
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

Fills an empty cell with muted text.

```rust,standalone_crate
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

Fills an empty cell with a value of the column's type, which the column formats and labels like any other value.

```rust,standalone_crate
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

Cuts long text after that many characters, and shows the whole text on hover.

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

Cuts long text after that many words, and shows the whole text on hover.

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

Lets the text run onto several lines rather than keeping it on one.

```rust,standalone_crate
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

Wraps the text, and cuts it after that many lines.

```rust,standalone_crate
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

Sets the text's size, from `TextSize::ExtraSmall` to `Large`. The table's own size is `Small`.

```rust,standalone_crate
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

Sets the text's weight, from `FontWeight::Thin` to `Black`.

```rust,standalone_crate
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

Picks one of the panel's three fonts, `FontFamily::Sans`, `Serif` or `Mono`, as for codes.

```rust,standalone_crate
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

Puts an icon before every value of the column. [`icon_using`](#icon_using) picks one per record.

```rust,standalone_crate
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

Adds a button that copies the value and confirms it with a toast, as a SKU the warehouse pastes into its own system.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).copyable()
# ,)) }
# fn main() {}
```

A column with a copy button never carries the row's link. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.copyable)

### `tooltip`

Turns the value into a button that explains every cell on hover or focus. [`tooltip_using`](#tooltip_using) gives each record its own.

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

Draws the value as a badge, gray until [`color`](#color) or [`colors`](#colors) colors it. On a list, every item is a badge.

```rust,standalone_crate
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

Colors the values that [`colors`](#colors) doesn't name. A `Color` is `Primary`, `Gray`, `Success`, `Warning`, `Danger` or `Info`, each following the panel's [colors](../panels/colors.md).

```rust,standalone_crate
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

Colors each value by pairs of a value, typed as the column's values, and its `Color`. When two pairs name one value, the later wins. An enum that derives `halogen::HasColor` gives its colors with `colors()`, so a status looks the same in the form, the list and the View page.

```rust,standalone_crate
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

Shows a label in place of each value it names, by pairs of a value and its label, and the value itself for the others. An enum that implements `halogen::HasOptions` gives its labels with `options()`.

```rust,standalone_crate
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

The date options format a moment in the request's formatting locale and the [panel's time zone](../panels/time-zones.md). Without one, a timestamp shows as it is stored.

### `date`

Shows the date without the time, as "Mar 4, 2026".

```rust,standalone_crate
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

Shows the date and the time, as "Mar 4, 2026, 2:30 PM".

```rust,standalone_crate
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

Shows the time without the date, as "2:30 PM".

```rust,standalone_crate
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

Shows how far the moment is from the present, before or after, as "3 days ago", with the date and time on hover.

```rust,standalone_crate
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

Sets how much of the date is written out, from `DateStyle::Short`, "3/4/26", to `Full`, "Wednesday, March 4, 2026". A date is `Medium` unless set.

```rust,standalone_crate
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

Sets how much of the time is written out. A time is `Short` unless set, and `Medium` adds the seconds.

```rust,standalone_crate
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

Shows the date on hover or focus, as under a [`since`](#since).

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

Shows the date and the time on hover or focus.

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

Shows the time on hover or focus, as beside a [`date`](#date).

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

Shows how long ago the moment was on hover or focus, as beside a [`date_time`](#date_time).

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

Shows a timestamp in an IANA zone rather than the request's formatting locale, for a moment that belongs to a place, such as the warehouse's local time.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().timezone("Europe/Berlin")
# ,)) }
# fn main() {}
```

A zone that the IANA database lacks stops the panel's boot. A `civil::Date` or `civil::DateTime` has no zone and reads the same for every viewer, so `timezone` on one stops the boot too. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.timezone)

## Numbers

A formatted number sits at the end of its cell, and reads alike in a form, a column and a widget, whatever the viewer's browser.

### `numeric`

Shows a number with that many decimals in the request's formatting locale, as "1,234.50".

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

Shows a number as an amount of an ISO 4217 currency, with the currency's decimals unless [`numeric`](#numeric) sets others, as "$1,234.50".

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::price).money("USD")
# ,)) }
# fn main() {}
```

A code that isn't three letters stops the panel's boot. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.money)

### `divide_by`

Divides the number before it shows, for amounts stored in cents. Exports divide it the same way. A division by 0 stops the panel's boot.

```rust,standalone_crate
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

Formats the number by a BCP 47 locale rather than the request's formatting locale, for figures that readers expect in one country's notation. A value that isn't a language tag stops the panel's boot.

```rust,standalone_crate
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

Shortens the number, as "1.2K" or "$12M", for figures that matter for their size rather than their digits.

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

A list's items show with commas between them, as badges with [`badge`](#badge).

### `list`

Gives each item its own line.

```rust,standalone_crate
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

Gives each item its own line, after a bullet.

```rust,standalone_crate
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

Shows that many items, then how many more there are.

```rust,standalone_crate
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

Adds a button under a [`limit_list`](#limit_list) that shows the other items and hides them again.

```rust,standalone_crate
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

Cuts a text column into items at each separator, for a column that keeps its items in one string. The items show with commas between them, or each as a badge with [`badge`](#badge). The list options above need a list column, so they don't compile after `separator`.

```rust,standalone_crate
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

Renders a text column as Markdown. The server turns it into HTML and cleans it with the [rich editor's](../forms/rich-editor.md) allow-list before any page receives it, so a `<script>` or an `onerror` in the text never reaches the browser. Emphasis, code and links remain.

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

Renders a text column as HTML, cleaned with the same allow-list, as a product's description from the rich editor.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::description).html().line_clamp(3)
# ,)) }
# fn main() {}
```

The search looks in the text the database holds. Rendered HTML may hold links of its own, so a Markdown or HTML column never carries the row's link. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.html)

## Per record

A fixed option looks the same in every cell. These four closures give each record's cell its own look. They run on the server, on the whole record, once for each row of the page, so they can read columns that the table doesn't show, and those columns never leave the server. Each returns an `Option`, and for `None` the cell keeps what the fixed options give it.

### `description_using`

Writes the line under the value from the record, where [`description`](#description) reads a fixed column.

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

Gives each value its own text on hover and focus.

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

Picks each value's `Color`, in place of [`color`](#color) and [`colors`](#colors).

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

Picks the `Icon` before each value, in place of [`icon`](#icon).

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

Turns the value into a button that runs one of the resource's [record actions](../actions/placing-actions.md) on its row, for a value that stands for one action, such as a pending status that a click ships. A row that doesn't offer the action, or on which it is disabled, shows the plain value. A screen reader names the button by the value and the action, as "Pending: Mark as shipped".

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

The action has to be among the resource's `record_actions`, or the panel refuses to boot. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.action)

### `without_click`

Takes the column's cells out of the row's click, so a user can select and copy their text.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).without_click()
# ,)) }
# fn main() {}
```

A column with `copyable`, `tooltip`, `action` or `without_click` never carries the row's link. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_click)

## Testing

`assert_table_column_exists(Order::total)` asserts that a user's list has the column, and the page's records carry each cell's value under the column's name, which `equals("records.data.0.total", "149.90")` reads. [Test tables](../testing/tables.md) covers the rest.

## See also

- Reference: [Column basics](column-basics.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Guide: [Search a table](search.md)
- Testing: [Test tables](../testing/tables.md)
