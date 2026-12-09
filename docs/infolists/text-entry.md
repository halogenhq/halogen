---
title: TextEntry
description: An entry that shows a value as text or a badge, formatted as a date, a number, money, a list, Markdown or HTML.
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
preview: An order's number as a heading over its status badge, customer, total in dollars, how long ago it was placed and its notes.
---

`TextEntry` shows a value of the record as text or as a badge under its label, formatted by the value's type.

## Usage

An order’s View page shows its status, customer, total and placed time:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)).

**Binds to:** a column of any type, a value that a closure computes from the record, or a column of related records. A `bool` reads **Yes** or **No** in the viewer's language, and a timestamp without a format shows its date and time.

**Compiles only on the right type.** Each formatting option exists only where the value suits it: the date options on a `Timestamp`, a `civil::Date` or a `civil::DateTime`, the number options on an integer, a float or a `Decimal`, the list options on a list or a relationship, and `separator`, `markdown` and `html` on text, each also inside an `Option`. Anything else is a compile error that names the type:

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

| Method | Takes | Does |
|---|---|---|
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text before or after the value |
| [`limit`](#limit), [`words`](#words) | `u32` | Cuts long text, the rest on hover |
| [`line_clamp`](#line_clamp) | `u8` | Caps the text at a number of lines |
| [`without_wrap`](#without_wrap) | | Keeps the text on one line |
| [`size`](#size), [`weight`](#weight), [`font_family`](#font_family) | `TextSize`, `FontWeight`, `FontFamily` | The text's look |
| [`icon`](#icon) | `Icon` | An icon before the value |
| [`icon_color`](#icon_color), [`icon_position`](#icon_position) | `Color`, `IconPosition` | The icon's color and side |
| [`copyable`](#copyable) | | A button that copies the value |
| [`badge`](#badge) | | Draws the value as a badge |
| [`color`](#color), [`colors`](#colors) | `Color`, or pairs of a value and a `Color` | Colors the value |
| [`labels`](#labels) | pairs of a value and a label | Shows a label in place of a value |
| [`date`](#date), [`date_time`](#date_time), [`time`](#time), [`since`](#since) | | Formats a moment |
| [`date_style`](#date_style), [`time_style`](#time_style) | `DateStyle` | How much of a date or time is written out |
| [`date_tooltip`](#date_tooltip), [`date_time_tooltip`](#date_time_tooltip), [`time_tooltip`](#time_tooltip), [`since_tooltip`](#since_tooltip) | | The moment in another form on hover |
| [`timezone`](#timezone) | IANA zone | Shows a timestamp in another zone |
| [`numeric`](#numeric) | `u8` decimals | Formats a number |
| [`money`](#money) | ISO 4217 code | Formats an amount of money |
| [`locale`](#locale) | BCP 47 tag | Formats a number in another locale |
| [`list`](#list), [`bulleted`](#bulleted) | | A list's items one per line |
| [`limit_list`](#limit_list) | `u32` | Shows a list’s first items |
| [`expandable_limited_list`](#expandable_limited_list) | | Offers to show the remaining items |
| [`separator`](#separator) | `impl Into<String>` | Cuts text into a list's items |
| [`markdown`](#markdown), [`html`](#html) | | Renders text as Markdown or HTML |

`TextEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder`, `inline_label` and `visible_to`. Its other constructors are [`TextEntry::relationship`](#textentryrelationship), [`TextEntry::state`](#textentrystate) and the [aggregates](#aggregates).

## Text

### `prefix`

Writes text before the value, such as a `#` before an order's number.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Writes text after the value, such as a unit.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Cuts the text after a number of characters, with an ellipsis, and shows the whole text on hover.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.limit)

### `words`

Cuts the text after a number of words, with an ellipsis, and shows the whole text on hover. Words are what the viewer's locale counts as words, so text written without spaces between its words cuts too.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.words)

### `line_clamp`

Caps the text at a number of lines, when a lengthy note would push the rest of the page down.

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

Keeps the text on one line, cut at the entry's edge. Text wraps onto more lines by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.without_wrap)

### `size`

Sets the text's size: `TextSize::ExtraSmall`, `Small`, the default, `Medium` or `Large`, as for a headline. `TextSize`, `FontWeight` and `FontFamily` come from `halogen::table`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Sets the text's weight, from `FontWeight::Thin` to `FontWeight::Black`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.weight)

### `font_family`

Sets the text in one of the panel's three typefaces: `FontFamily::Sans`, `Serif` or `Mono`, which suits a SKU, a slug or a path.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Places an icon before the value, in the muted text's color.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Colors the icon, as `Color::Primary`, where it is muted otherwise.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_color)

### `icon_position`

Moves the icon after the value with `IconPosition::After`, from `halogen::schema`. It sits before the value by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.icon_position)

### `copyable`

Adds a button after the value that copies it to the clipboard and confirms with a toast. Screen readers announce the button by the entry's label, as **Copy SKU**. A list copies its items joined by commas.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.copyable)

## Badges and colors

### `badge`

Draws the value as a badge, gray unless `color` or `colors` gives it another color. Each item of a list becomes a badge of its own.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Colors every value that `colors` doesn't name, as text or as a badge: `Color::Primary`, `Success`, `Warning`, `Danger`, `Info` or `Gray`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.color)

### `colors`

Colors each value by pairs of a value and a `Color`. An enum that derives `halogen::HasColor` supplies these pairs with `OrderStatus::colors()`. Reuse them in forms, tables and infolists to keep the status colors consistent. A later pair for the same value replaces the earlier one.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.colors)

### `labels`

Shows a label in place of each value, by pairs of a value and a label, or `OrderStatus::options()` for an enum that derives `halogen::HasOptions`. A value without a label shows as the record holds it.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.labels)

## Dates and times

Dates and times use the viewer’s browser locale. A `Timestamp` uses the panel’s time zone ([Time zones and formatting](../panels/time-zones.md)). A `civil::Date` or `civil::DateTime` keeps its calendar date and wall time. With `since`, a wall time is interpreted in the entry’s time zone, or the panel’s when none is set.

### `date`

Shows the date without the time, as "Mar 4, 2026".

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date)

### `date_time`

Shows the date and the time, as "Mar 4, 2026, 2:30 PM".

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Shows the time without the date, as "2:30 PM".

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time)

### `since`

Shows how long ago the moment was, or how far ahead it is, as "3 days ago" or "in 2 hours", with the full date and time on hover.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since)

### `date_style`

Writes the date of `date` or `date_time` at another length: `DateStyle::Short` ("3/4/26"), `Medium`, the default ("Mar 4, 2026"), `Long` ("March 4, 2026") or `Full` ("Wednesday, March 4, 2026"). `DateStyle` comes from `halogen::table`.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Writes the time of `time` or `date_time` at another length: `DateStyle::Short`, the default ("2:30 PM"), `Medium` ("2:30:00 PM"), `Long` ("2:30:00 PM GMT+7") or `Full`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_style)

### `date_tooltip`

Shows the date on hover or focus of the value. A `tooltip` of the entry's own takes its place.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.date_tooltip)

### `date_time_tooltip`

Shows the date and the time on hover or focus, under a `since`.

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

Shows the time on hover or focus, under a `date`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.time_tooltip)

### `since_tooltip`

Shows how long ago the moment was on hover or focus, under a `date_time`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.since_tooltip)

### `timezone`

Shows a timestamp in another IANA zone than the panel's, as the warehouse's local time beside an order placed from abroad.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The panel fails to boot when the zone isn't in the IANA database, with `` `America/Chikago` isn't a time zone: `` and the reason. A `civil::Date` or `civil::DateTime` has no zone to shift, so on such a column the panel fails to boot with a message that names the entry:

```text
the `<entry>` entry holds a date or a wall time, which no time zone shifts, so it takes no `timezone`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.timezone)

## Numbers

### `numeric`

Shows a number in the panel's formatting locale with a number of decimal places, as "1,234.50" for `numeric(2)`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.numeric)

### `money`

Shows a number as an amount of a currency, by its ISO 4217 code, in the panel's formatting locale: `money("USD")` shows "$149.90". The amount has the currency's decimal places unless `numeric` sets others. The code is normalized to uppercase.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::total).money("USD")
# ,)) }
# fn main() {}
```

A code that isn't three ASCII letters fails the panel's boot with ``the currency of the `total` entry is an ISO 4217 code, such as "EUR", not "US$"``.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.money)

### `locale`

Formats the number in a BCP 47 locale of its own instead of the panel’s formatting locale.

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::entries::TextEntry;

use crate::models::Order;

TextEntry::new(Order::total).money("USD").locale("en-US")
```

The tag is a BCP 47 language tag, such as `"en-US"` or `"vi"`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.locale)

## Lists

A list column, a computed list or a relationship to many shows its items separated by commas. `limit_list` adds a count of the hidden items.

### `list`

Shows a list's items one per line.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.list)

### `bulleted`

Shows a list's items one per line, after a bullet.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.bulleted)

### `limit_list`

Shows a list's first items, followed by how many more there are.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

Adds a button under a list that `limit_list` cuts, **Show 3 more**, which brings in the rest and then offers to show fewer.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.expandable_limited_list)

### `separator`

Cuts a text into a list's items at each separator, without the spaces around them and without empty items, as the comma-separated keywords of a product. The list options then apply.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The server renders and cleans the text before the page receives it. It keeps headings, lists, links and images, and strips any `<script>`, event attribute or `javascript:` link that reached the database, so nothing in the text runs under the panel's [Content Security Policy](../production/csp.md).

### `markdown`

Renders the text as Markdown, then sanitizes the HTML with the [rich editor's](../forms/rich-editor.md) allow-list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.markdown)

### `html`

Sanitizes HTML with the rich editor's allow-list, as a product's description that a `RichEditor` wrote. Images that the editor stored on a private disk show by signed URLs. The rich editor's own blocks aren't on the allow-list, so they don't show.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Shows a column of the record that a relation relates, as the name of a product's category. Through a relation to many it lists the column of each related record, and the list options apply, as the order numbers of a customer above.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::relationship(Product::category, Category::name).label("Category")
# ,)) }
# fn main() {}
```

The relation is a relation method of the model, written as a path in the resource's `infolist()`, which names the entry after the relation and the column, as `category__name`. The View page loads each relation that its entries show in one query, through the related model's resource: a related record shows only when it is in that resource's [query scope](../resources/scoping.md), and only to a user whom its policy lets `view_any`. Anyone else sees the entry's placeholder. Without a related resource in the panel, the relation loads without that resource’s scope or policy check.

A relationship entry shows on the View page alone, so a form that holds one doesn't compile, and an infolist that isn't a resource's, such as an action's modal content, can't name its relation:

```text
an infolist can't name the relationship entry of `name`: write its relation as a path, as in `TextEntry::relationship(Post::user, User::name)`, in the `infolist()` of a `#[halogen::resource]`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.relationship)

## TextEntry::state

Shows what a closure computes from the record, under a name that also gives the default label. Name it apart from the form's fields. A product's margin is its price less its cost, which only the admins see:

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

The closure's return type is the entry's value type, so the formatting options follow it: `money` above compiles because the closure returns an `Option<Decimal>`. The value goes to the page as JSON. The closure reads the record alone: a relation it needs isn't loaded for it, so count related records with an [aggregate](#aggregates).

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.state)

## Aggregates

`TextEntry::count`, `sum`, `avg` and `exists` show a figure over a relation's records, worked out in the query that reads the record, as a subquery, rather than by loading the records:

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

These constructors mirror the [aggregate columns](../tables/relationship-columns.md) of a list. Declare them in the resource’s `infolist` so the resource macro can load their subqueries.

## Testing

`assert_infolist_entry_state` checks an entry's value on the View page, as the record's value of the column, a relationship's values, or what `state` computes:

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

A value is what the server sends, before the renderer formats it: a `Decimal` as `"249.00"`, a timestamp in RFC 3339, the HTML of `html()` already sanitized. [Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`TextColumn`](../tables/text-column.md), the same formatting on a list
- Guide: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
