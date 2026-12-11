---
title: TextColumn formatting
description: Format typed text-column values as dates, times, numbers, currencies, lists and sanitized rich text.
type: reference
related:
  - tables/text-column
  - tables/column-basics
  - panels/time-zones
  - testing/tables
prerequisites:
  - tables
filament: TextColumn
---

TextColumn formatting turns typed stored values into readable dates, amounts, lists and rich content.

## Usage

Keep amounts numeric and choose their visible currency in the table declaration.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."}
# use app::*;
use halogen::table::{Table, TextColumn};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table.columns((TextColumn::new(Product::price).money("USD"),))
}
# fn main() {}
```

**Binds to:** the value supplied by a stored, relationship, aggregate or computed TextColumn constructor.

**Compiles only on:** temporal types for date/time methods, numeric types for amounts, list types for list methods, and text for separators and rich text. Nullable equivalents retain the same formatting capabilities. The [TextColumn reference](text-column.md#usage) includes a rejected temporal declaration.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Calendar date](#date) | `date` | — | Use `date()` to show only the calendar date. |
| [Date and time](#date_time) | `date_time` | — | Use `date_time()` to show an absolute date and clock time. |
| [Clock time](#time) | `time` | — | Use `time()` to show the clock component without a calendar date. |
| [Relative time](#since) | `since` | — | Use `since()` for relative text, such as **3 days ago**. |
| [Date detail](#date_style) | `date_style` | `DateStyle` | Set `DateStyle::Short`, `Medium`, `Long` or `Full` to choose date detail. |
| [Time detail](#time_style) | `time_style` | `DateStyle` | Set the clock detail with a `DateStyle`. |
| [Calendar date tooltip](#date_tooltip) | `date_tooltip` | — | Add `date_tooltip()` to show an absolute calendar date on hover or keyboard focus while retaining the main value’s format. |
| [Date and time tooltip](#date_time_tooltip) | `date_time_tooltip` | — | Add `date_time_tooltip()` to show both absolute date and clock time on hover or focus. |
| [Clock time tooltip](#time_tooltip) | `time_tooltip` | — | Add `time_tooltip()` when the clock time matters as supporting detail, for example beside a displayed calendar date. |
| [Relative time tooltip](#since_tooltip) | `since_tooltip` | — | Add `since_tooltip()` to put relative time in the tooltip beside an absolute main value. |
| [Time zone](#timezone) | `timezone` | IANA zone | Override timestamp display with an IANA zone such as `Europe/Berlin`. |
| [Decimal places](#numeric) | `numeric` | `u8` decimals | Set the decimal-place count with `numeric`. |
| [Currency](#money) | `money` | ISO 4217 code | Pass a three-letter ISO 4217 currency code to `money`. |
| [Value divisor](#divide_by) | `divide_by` | `u32` | Divide the value before number formatting with `divide_by`. |
| [Formatting locale](#locale) | `locale` | BCP 47 tag | Pass a BCP 47 language tag to `locale`, such as `de-DE`, to override number formatting. |
| [Compact notation](#compact) | `compact` | — | Use `compact()` to abbreviate large numbers according to the formatting locale, for example **1.2K**. |
| [Lines of values](#list) | `list` | — | Use `list()` to display each list item on its own line. |
| [Bullet points](#bulleted) | `bulleted` | — | Use `bulleted()` to place a bullet before each item on its own line. |
| [Visible item limit](#limit_list) | `limit_list` | u32 | Set `limit_list` to show an initial subset and the remaining-item count. |
| [List expansion](#expandable_limited_list) | `expandable_limited_list` | — | Call `expandable_limited_list()` beside `limit_list` to let users reveal and collapse the hidden items. |
| [Text separator](#separator) | `separator` | impl Into<String> | Use `separator` to divide stored text into display items. |
| [Markdown](#markdown) | `markdown` | — | Use `markdown()` for stored Markdown text. |
| [HTML](#html) | `html` | — | Use `html()` for stored rich-editor content. |

Also use the shared [column options](column-basics.md) and TextColumn’s [text and badge options](text-column.md).

## Dates and times

### Calendar date [#date]

Use `date()` to show only the calendar date. Formatting follows the request’s locale; timestamp dates also follow its time zone.

```rust,standalone_crate {preview="A Customer since column with each customer's join date, Nov 3, 2025 and Nov 18, 2025."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::created_at).label("Customer since").date()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date)

### Date and time [#date_time]

Use `date_time()` to show an absolute date and clock time. Nullable values use the placeholder when absent. The value’s type must support date formatting.

```rust,standalone_crate {preview="A Placed at column with each order's date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time)

### Clock time [#time]

Use `time()` to show the clock component without a calendar date. The formatting locale determines clock notation.

```rust,standalone_crate {preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).time()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time)

### Relative time [#since]

Use `since()` for relative text, such as **3 days ago**. A tooltip supplies the absolute date and time. Relative text depends on the time at which the page is drawn.

```rust,standalone_crate {preview="A Placed at column giving each order's placement as relative time, counted back from today."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since)

### Date detail [#date_style]

Set `DateStyle::Short`, `Medium`, `Long` or `Full` to choose date detail. `Medium` is the default; `Long` spells out the month.

```rust,standalone_crate {preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date().date_style(DateStyle::Long)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_style)

### Time detail [#time_style]

Set the clock detail with a `DateStyle`. The default `Short` omits seconds; `Medium` includes them. This accompanies a time or combined date-time format.

```rust,standalone_crate {preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().time_style(DateStyle::Medium)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_style)

### Calendar date tooltip [#date_tooltip]

Add `date_tooltip()` to show an absolute calendar date on hover or keyboard focus while retaining the main value’s format.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since().date_tooltip()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_tooltip)

### Date and time tooltip [#date_time_tooltip]

Add `date_time_tooltip()` to show both absolute date and clock time on hover or focus. It complements a relative main value.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).since().date_time_tooltip()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.date_time_tooltip)

### Clock time tooltip [#time_tooltip]

Add `time_tooltip()` when the clock time matters as supporting detail, for example beside a displayed calendar date.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date().time_tooltip()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.time_tooltip)

### Relative time tooltip [#since_tooltip]

Add `since_tooltip()` to put relative time in the tooltip beside an absolute main value.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().since_tooltip()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.since_tooltip)

### Time zone [#timezone]

Override timestamp display with an IANA zone such as `Europe/Berlin`. Unknown zones fail while building the declaration. Calendar dates and wall times reject `timezone`, because they do not represent an instant to shift.

```rust,standalone_crate {preview="A Shipped at column with 10263's shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().timezone("Europe/Berlin")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.timezone)

## Numbers

### Decimal places [#numeric]

Set the decimal-place count with `numeric`. The selected formatting locale supplies separators. Formatting changes the visible representation rather than the stored number.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.numeric)

### Currency [#money]

Pass a three-letter ISO 4217 currency code to `money`. Currency rules select decimal places unless `numeric` overrides them. Codes are uppercased; a value other than three ASCII letters fails while building the declaration.

```rust,standalone_crate {preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::price).money("USD")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.money)

### Value divisor [#divide_by]

Divide the value before number formatting with `divide_by`. This supports stored minor units and other scales. Exports use the same division. Zero is rejected at boot.

```rust,standalone_crate {preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(1).divide_by(12).suffix(" dozen")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.divide_by)

### Formatting locale [#locale]

Pass a BCP 47 language tag to `locale`, such as `de-DE`, to override number formatting. Malformed tags fail while building the declaration. This does not translate labels.

```rust,standalone_crate {preview="A Total column in euros written the German way: 378,00 €, 129,00 € and 64,50 €."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::total).money("EUR").locale("de-DE")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.locale)

### Compact notation [#compact]

Use `compact()` to abbreviate large numbers according to the formatting locale, for example **1.2K**. Keep ordinary numeric display when exact digits matter.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).compact()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.compact)

## Lists

### Lines of values [#list]

Use `list()` to display each list item on its own line. Without a list layout, items are comma-separated.

```rust,standalone_crate {preview="A Files column listing each product's photo paths one per line, three for the headphones and one for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").list()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.list)

### Bullet points [#bulleted]

Use `bulleted()` to place a bullet before each item on its own line. The underlying value remains a typed list.

```rust,standalone_crate {preview="A Files column listing each product's photo paths as bullet points, three for the headphones and one for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").bulleted()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.bulleted)

### Visible item limit [#limit_list]

Set `limit_list` to show an initial subset and the remaining-item count. The server still supplies the complete list.

```rust,standalone_crate {preview="A Files column with the headphones' first two photo paths followed by and 1 more, and the earbuds' single path."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::images).label("Files").list().limit_list(2)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit_list)

### List expansion [#expandable_limited_list]

Call `expandable_limited_list()` beside `limit_list` to let users reveal and collapse the hidden items. Expanding uses values already sent to the page.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.expandable_limited_list)

### Text separator [#separator]

Use `separator` to divide stored text into display items. Items are trimmed and empty items discarded. This does not change the model column’s type.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note split at its semicolon into two gray badges, each cut at the column's width, and dashes for the other orders."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).separator(";").badge()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.separator)

## Markdown and HTML

### Markdown

Use `markdown()` for stored Markdown text. The server converts it to HTML and applies the rich editor’s allow-list before sending it to the browser. Scripts and unsafe attributes are removed.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).markdown().line_clamp(2)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.markdown)

### HTML

Use `html()` for stored rich-editor content. The server sanitizes it with the rich editor’s allow-list. Rich text can contain its own links, so table cells do not inherit the row link.

```rust,standalone_crate {preview="A Description column with each product's formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::description).html().line_clamp(3)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.html)


## Testing

Assert raw record values before browser formatting. Prices remain decimal strings and timestamps retain their wire representation. Use browser checks for locale-specific separators, date detail and list expansion. [Test tables](../testing/tables.md) covers list response assertions.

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

- How-to: [Time zones and formatting](../panels/time-zones.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Explanation: [The schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test tables](../testing/tables.md)
