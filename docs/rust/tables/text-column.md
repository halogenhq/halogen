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

`TextColumn` presents a typed record value as text or a badge.

## Usage

Declare identifying and supporting order values in the resource’s `table` method. Formatting examples live in [TextColumn formatting](text-formatting.md).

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
                .icon_with(|order: &Order| Some(order.status.icon())),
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

**Binds to:** Any stored model value; date, number, list and text methods require the corresponding value trait. Nullable equivalents are supported.

**Compiles only on:** the trait required by each option: text for search, numeric values for amounts, temporal values for dates and list values for list layouts.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [Character ordering](#sort_collation) | `sort_collation` | `Collation` | Sorts text by code point. |
| [Search](#searchable) | `searchable` | — | Adds the column to the list's search (on text). |
| [Exact text matching](#without_search_folding) | `without_search_folding` | — | Matches case and accents exactly. |
| [Column search input](#searchable_individually) | `searchable_individually` | — | Gives the column a search box of its own. |
| [Global search opt-out](#without_global_search) | `without_global_search` | — | Keeps the column out of the list's search. |
| [Supporting value](#description) | `description` | a model column | Shows another column under the value. |
| [Prefix](#prefix) | `prefix` | `impl Into<String>` | Text before or after the value. |
| [Suffix](#suffix) | `suffix` | `impl Into<String>` | Text before or after the value. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | What an empty cell shows. |
| [Default value](#default) | `default` | text, or a value of the column's type | What an empty cell shows. |
| [Visible value limit](#limit) | `limit` | `u32` | Cuts long text. |
| [Word limit](#words) | `words` | `u32` | Cuts long text. |
| [Wrapping](#wrap) | `wrap` | — | Lets text run onto several lines. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Lets text run onto several lines. |
| [Size](#size) | `size` | `TextSize`, `FontWeight`, `FontFamily` | The text's look. |
| [Weight](#weight) | `weight` | `TextSize`, `FontWeight`, `FontFamily` | The text's look. |
| [Font family](#font_family) | `font_family` | `TextSize`, `FontWeight`, `FontFamily` | The text's look. |
| [Icon](#icon) | `icon` | `Icon` | An icon before the value. |
| [Clipboard copying](#copyable) | `copyable` | — | A button that copies the value. |
| [Hover and focus text](#tooltip) | `tooltip` | `impl Into<String>` | Text on hover or focus. |
| [Badges](#badge) | `badge` | — | Draws the value as a badge. |
| [Fallback color](#color) | `color` | `Color`, or pairs of a value and a `Color` | Colors the value. |
| [Value colors](#colors) | `colors` | `Color`, or pairs of a value and a `Color` | Colors the value. |
| [Value labels](#labels) | `labels` | pairs of a value and a label | Shows a label in place of a value. |
| [Record descriptions](#description_with) | `description_with` | `Fn(&M) -> Option<String>` | Each record's line under the value. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&M) -> Option<String>` | Each record's tooltip. |
| [Record colors](#color_with) | `color_with` | `Fn(&M) -> Option<Color>` | Each record's color. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&M) -> Option<Icon>` | Each record's icon. |
| [Cell action](#action) | `action` | an action type | Runs a record action from the cell. |
| [Cell navigation opt-out](#without_click) | `without_click` | — | Leaves clicks on the cell alone. |

Also use the shared [column options](column-basics.md).

## Finding records

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### Character ordering [#sort_collation]

Use `Collation::Binary` to compare text by characters for codes and paths. Otherwise the database’s text collation determines the ordering.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).sortable().sort_collation(Collation::Binary)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_collation)

### Search [#searchable]

Calling `searchable()` includes a text value in table search. Column-level text search requires `String` or `Option<String>`. Lists do not become searchable JSON contents. [Search a table](search.md) covers matching and indexed modes.

```rust,standalone_crate {preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::name).searchable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

### Exact text matching [#without_search_folding]

Call `without_search_folding()` for identifiers whose case and accents must remain significant during server search.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).searchable().without_search_folding()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_search_folding)

### Column search input [#searchable_individually]

Call `searchable_individually()` to add a search input for this column. Its URL state lives under `search_columns[name]`. The declaration also makes the column searchable.

```rust,standalone_crate {preview="An Email column with both customers' addresses under the list's search box and a Search Email box of its own."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::email).searchable_individually()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable_individually)

### Global search opt-out [#without_global_search]

Call `without_global_search()` to keep this column out of the shared search box while retaining its individual input.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_global_search)

## Text

### Supporting value [#description]

Bind another model column with `description` to display supporting text below the main value. That supporting attribute is also sent for the returned records.

```rust,standalone_crate {preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).description(Order::shipping_country)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description)

### Prefix

Add text before the displayed value with `prefix`. The prefix communicates context, such as an order’s number sign, without changing stored data.

```rust,standalone_crate {preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).prefix("#")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.prefix)

### Suffix

Append a unit or other text with `suffix`. It belongs to the display and is absent from the stored value.

```rust,standalone_crate {preview="A Stock column reading 25 units for the headphones and 64 units for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).suffix(" units")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.suffix)

### Empty value text [#placeholder]

Set `placeholder` to explain a missing value. It appears muted; it does not populate the record or make an empty value available to search.

```rust,standalone_crate {preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().placeholder("Not shipped")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.placeholder)

### Default value [#default]

Supply a value accepted by the column’s type to `default`. It is formatted and labelled like a stored value when the record has none. This display fallback does not write the model.

```rust,standalone_crate {preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).default(String::from("Not given"))
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.default)

### Visible value limit [#limit]

Use `limit` to bound the visible values. Text columns count characters and expose the complete text on hover; image lists show a remainder count after the allowed images.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).limit(60)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit)

### Word limit [#words]

Use `words` to shorten text at a word boundary. The tooltip retains the complete text so the abbreviated display does not conceal its contents.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).words(12)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.words)

### Wrapping [#wrap]

Call `wrap()` to let long text occupy more than one line. Use `line_clamp` when the cell also needs a maximum line count.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note wrapped over several lines, and dashes for the orders without notes."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).wrap()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap)

### Line limit [#line_clamp]

Use `line_clamp` to wrap a long value and stop it after the chosen number of lines. The value sent by the server remains complete.

```rust,standalone_crate {preview="A Notes column with 10263's delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).line_clamp(2)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.line_clamp)

### Size

Set the text size with a `TextSize`, such as `Large`. The default uses the panel’s small text size.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).size(TextSize::ExtraSmall)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.size)

### Weight

Choose a `FontWeight`, such as `SemiBold`, to distinguish a record’s identifying value. Weight changes presentation without changing its label or data.

```rust,standalone_crate {preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::name).weight(FontWeight::SemiBold)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.weight)

### Font family [#font_family]

Choose `FontFamily::Mono` for codes and paths or another of the panel’s font families. The panel’s theme supplies the actual font.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).font_family(FontFamily::Mono)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.font_family)

### Icon

Supply an `Icon` before the text. Built-in icons use typed variants; icons supplied by your asset module use `Icon::custom`.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon)

### Clipboard copying [#copyable]

Enable `copyable()` to add a clipboard button beside the value. The button has an accessible name and confirms a successful copy. The display remains read-only.

```rust,standalone_crate {preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).copyable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.copyable)

### Hover and focus text [#tooltip]

Set `tooltip` for supporting text on hover or focus. A fixed tooltip takes precedence over temporal tooltip options on entries. Use persistent help text when every reader needs the explanation.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::total).money("USD").tooltip("Shipping included")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip)

## Badges and colors

### Badges [#badge]

Use `badge()` for compact categorical values. Its default appearance is gray; fixed colors and value mappings can distinguish statuses.

```rust,standalone_crate {preview="A Status column with active in a gray badge for both products."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::status).badge()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.badge)

### Fallback color [#color]

Set a fixed `Color` for values that have no more specific color mapping. Select a panel color rather than embedding a CSS class.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color)

### Value colors [#colors]

Provide `(value, Color)` pairs keyed by the column’s value type. A repeated key replaces its earlier mapping. Enums implementing `HasColor` can supply their shared mapping with `colors()`.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.colors)

### Value labels [#labels]

Provide `(value, label)` pairs to show readable names for stored values. Unmapped values retain their own representation. A later pair replaces an earlier pair with the same key.

```rust,standalone_crate {preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::featured).labels([(true, "Featured"), (false, "Not featured")])
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.labels)

## Per record

### Record descriptions [#description_with]

Compute supporting text with `description_with(|record: &Order| ..)`. The closure runs once per returned record and returns optional text. `None` leaves the fixed description in effect.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).description_with(|order: &Order| {
    order.shipped_at.map(|_| format!("Shipped to {}", order.shipping_country))
})
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description_with)

### Record tooltips [#tooltip_with]

Compute hover and focus text with a typed record closure. Return text or optional text. Record-dependent overrides are carried with that record’s cell data.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).tooltip_with(|order: &Order| order.notes.clone())
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip_with)

### Record colors [#color_with]

Compute a color with a typed record closure returning `Option<Color>`. It runs on the server for each returned row and overrides a fixed or mapped color when present.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::Color;

# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::stock).numeric(0).color_with(|product: &Product| {
    match product.stock {
        0 => Some(Color::Danger),
        1..10 => Some(Color::Warning),
        _ => None,
    }
})
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color_with)

### Record icons [#icon_with]

Compute an icon on the server with a typed record closure returning `Option<Icon>`. A value overrides the fixed icon or value mapping; `None` leaves it in effect.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::{HasIcon, Icon};

# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::status).icon_with(|order: &Order| Some(order.status.icon()))
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon_with)

## Clicks

### Cell action [#action]

Give `action` a record-action type parameter. Register it in `record_actions` too, or boot rejects the declaration. Its authorization and enabled state determine whether the cell offers the action.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.action)

### Cell navigation opt-out [#without_click]

Call `without_click()` to let the user select cell text without activating the row’s navigation. Cells with interactive controls also manage their own clicks.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).without_click()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_click)

## Testing

Assert column presence with `assert_table_column_exists` and raw values with `equals` under `records.data`. Formatting does not change the stored attribute. [Test tables](../testing/tables.md) describes the typed response helpers.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
