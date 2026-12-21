---
title: TextColumn
description: Display typed values as text, badges, dates, numbers, money, lists, Markdown or HTML, and translated values in the list's content locale.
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

`TextColumn` shows a record's value as text or a badge, with optional supporting text, icons and a cell action.

## Usage

In `OrderResource::table`, the order number is searchable and shows the shipping country under it. The status badge takes its labels from `HasOptions`, its colors from `HasColor` and each order's icon from `HasIcon`. Staff sort by the total or the placement time, and read the first 60 characters of the notes.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: numbers with their shipping country, status badges, totals in dollars, placed dates and notes cut short."'}

**Binds to:** a stored column, one of the [relationship, aggregate, computed and loaded values](relationship-columns.md), or a plugin's [related value](../../extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value) through `TextColumn::related`.

**Compiles only on:** the value types that each option takes. Search takes text, and `translatable` a JSON map of locales. [Formatting](text-formatting.md) checks the numeric, date or list bound of its options, nullable values included.

An order number is a `String`, even when it holds only digits, so `date_time()` on it doesn't compile.

<details>
<summary><code>date_time()</code> on a text column</summary>

::include[../../../rust/examples/shop/tests/compile_fail/tables/text_column/usage_2.rs#tables/text-column/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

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
| [Sorting](#sortable) | `sortable` | None | Offers the column as a sort. |
| [Character ordering](#sort_collation) | `sort_collation` | `Collation` | Chooses how a sort compares text. |
| [Search](#searchable) | `searchable` | None | Adds the column to the list's search. |
| [Exact text matching](#without_search_folding) | `without_search_folding` | None | Tells case and accents apart. |
| [Column search input](#searchable_individually) | `searchable_individually` | None | Adds a search box under the header. |
| [Global search opt-out](#without_global_search) | `without_global_search` | None | Leaves the column out of the shared search. |
| [Content locale](#translatable) | `translatable` | None | Shows a translated value in the list's content locale. |
| [Supporting value](#description) | `description` | A model column | Shows another column under the value. |
| [Prefix](#prefix) | `prefix` | `impl Into<Label>` | Puts text before the value. |
| [Suffix](#suffix) | `suffix` | `impl Into<Label>` | Puts text after the value. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Explains an empty cell. |
| [Default value](#default) | `default` | `impl Into<V>` | Gives an empty cell a value to format. |
| [Visible value limit](#limit) | `limit` | `u32` | Cuts the text after a number of characters. |
| [Word limit](#words) | `words` | `u32` | Cuts the text after a number of words. |
| [Wrapping](#wrap) | `wrap` | None | Lets the text take several lines. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Caps the number of lines. |
| [Size](#size) | `size` | `TextSize` | Chooses the text's size. |
| [Weight](#weight) | `weight` | `FontWeight` | Chooses the text's weight. |
| [Font family](#font_family) | `font_family` | `FontFamily` | Chooses one of the theme's fonts. |
| [Icon](#icon) | `icon` | `Icon` | Places an icon before the value. |
| [Clipboard copying](#copyable) | `copyable` | None | Adds a copy button. |
| [Hover and focus text](#tooltip) | `tooltip` | `impl Into<Label>` | Shows the same tooltip on every cell. |
| [Badges](#badge) | `badge` | None | Shows the value in a badge. |
| [Fallback color](#color) | `color` | `Color` | Colors the values without a color of their own. |
| [Value colors](#colors) | `colors` | Pairs of a value and a `Color` | Maps values to colors. |
| [Value labels](#labels) | `labels` | Pairs of a value and a label | Shows a label in place of a value. |
| [Record descriptions](#description_with) | `description_with` | `Fn(&M) -> impl Into<Option<String>>` | Computes each row's supporting line. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&M) -> impl Into<Option<String>>` | Computes each row's tooltip. |
| [Record colors](#color_with) | `color_with` | `Fn(&M) -> Option<Color>` | Picks each row's color. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&M) -> Option<Icon>` | Picks each row's icon. |
| [Cell action](#action) | `action` | An action type | Runs a record action from the cell. |
| [Cell navigation opt-out](#without_click) | `without_click` | None | Keeps a click on the cell from opening the row. |

`M` is the resource's model and `V` the column's type. [Column basics](column-basics.md) covers the options that every column shares, such as `label`, `width`, visibility and `url_with`. [TextColumn formatting](text-formatting.md) indexes the date, number, list and rich text options, and [summaries](summaries.md) add totals under a column.

## Finding records

### Sorting [#sortable]

`TextColumn::sortable` offers **Total** and **Placed** in their headers and in **Sort by**. A sort compares the stored values, so a formatted amount sorts by its number. Records without a value come last in both directions. [Sort a table](sort.md) covers the default order and several levels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### Character ordering [#sort_collation]

A sort orders text alphabetically, upper and lower case together, as the database's collation does. `Collation::Binary`, from `halogen::table`, orders by code point, upper case first, for codes where case matters such as SKUs.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_collation)

### Search [#searchable]

`searchable()` adds the customer's name to the [table's search](search.md). The search ignores case and accents, so "pho" finds "Phở". It takes a `String` or `Option<String>` column, and a `Json<Value>` one that is [translatable](#translatable). A JSON column searched without `translatable` fails the boot.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/5]{meta='preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

### Exact text matching [#without_search_folding]

`without_search_folding()` tells case and accents apart, for codes where `AUD` and `aud` differ. The SKU stays searchable.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/6]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_search_folding)

### Column search input [#searchable_individually]

`searchable_individually()` puts a search box under the email's header and makes the column searchable. The list's query carries its terms as `search_columns[email]`, and the list keeps the records whose email holds each word, beside the shared search.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/7]{meta='preview="An Email column with both customers’ addresses under the list’s search box and a Search Email box of its own."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable_individually)

### Global search opt-out [#without_global_search]

`without_global_search()` beside a column's own box lets staff look a phone number up there, while the shared box leaves the numbers out.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/8]{meta='preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_global_search)

## Text

A column's fixed texts, its prefix, suffix, placeholder and tooltip, take words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale.

### Content locale [#translatable]

`translatable()` shows a JSON column that holds a value for each content locale, such as a product's summary, in the list's content locale. The column is a `Json<Value>` or `Option<Json<Value>>`, and the compiler refuses any other type.

A **Content language** switcher above the list picks the locale, which the list keeps in its query as `?locale=vi`. The panel's translation driver reads each value with its fallback. When it falls back to another locale, the cell shows that locale beside the value. `sortable()` orders by the shown locale's text, and `searchable()` looks in it and in the fallback locale.

The panel fails to boot without content locales or a translation driver, and when the driver doesn't translate the column. [Translate a field's values](../../forms/translatable-fields.md#show-a-translatable-column-in-a-list) covers the switcher, the stored map and the filter of missing translations.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.translatable)

### Supporting value [#description]

`description` takes another column of the same model, which the list sends with each record. The order's number stays the value, with the shipping country under it in muted text.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/9]{meta='preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description)

### Prefix

`prefix("#")` shows each order number after a hash. The stored number and the route key stay the number alone.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/10]{meta='preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.prefix)

### Suffix

`suffix(" units")` follows the stock count, which `numeric(0)` writes as a whole number. Put the space in the suffix.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/11]{meta='preview="A Stock column reading 25 units for the headphones and 64 units for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.suffix)

### Empty value text [#placeholder]

`placeholder` shows muted text in a cell without a value. An order that hasn't shipped shows **Not shipped** in place of a date. The stored value stays `null`, and the placeholder matches no search.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/12]{meta='preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.placeholder)

### Default value [#default]

`default` gives a cell without a value one to show, which the column's format and labels treat as any other. It takes a value of the column's type, so the optional phone takes a `String`. **Not given** shows in the list, and the stored phone stays empty.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/13]{meta='preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.default)

### Visible value limit [#limit]

`limit(60)` cuts a note after 60 characters and shows the whole note on hover. The browser receives the whole value. `limit(0)` panics, so the panel fails to boot.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/14]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit)

### Word limit [#words]

`words(12)` keeps the first twelve words, where a character limit would cut a word in two. The tooltip shows the whole note, and `words(0)` panics.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/15]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.words)

### Wrapping [#wrap]

`wrap()` lets a note take as many lines as the cell's width needs, and a long one makes its row taller.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/16]{meta='preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap)

### Line limit [#line_clamp]

`line_clamp(2)` wraps the note and cuts it after two lines, with an ellipsis. The server still sends the whole value. `line_clamp(0)` panics.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/17]{meta='preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.line_clamp)

### Size

A column takes the table's small text. `TextSize::ExtraSmall`, from `halogen::table`, fits a secondary code such as the SKU.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/18]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.size)

### Weight

`FontWeight::SemiBold` sets the product's name apart from the other text in its row. The orders list gives its numbers the same weight.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/19]{meta='preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.weight)

### Font family [#font_family]

`FontFamily::Mono` gives each character of a code the same width. The theme supplies the font.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/20]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.font_family)

### Icon

`icon` takes an [icon](../../panels/branding.md#icons), here a map pin before the shipping country. `Icon::custom` names one that an icon set or your asset module draws.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/21]{meta='preview="A Shipping country column with a map pin before United States, United Kingdom and France."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon)

### Clipboard copying [#copyable]

`copyable()` puts a copy button beside each SKU, which confirms the copy. The value stays read-only.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/22]{meta='preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.copyable)

### Hover and focus text [#tooltip]

`tooltip` explains a value with text that every row shares. Hovering over or focusing the total shows **Shipping included**. Put what staff need while they scan the list in a visible description.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/23]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip)

## Badges and colors

### Badges [#badge]

`badge()` shows the product's status in a badge, gray unless a color says otherwise. [Labels](#labels) turn stored codes into words.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/24]{meta='preview="A Status column with active in a gray badge for both products."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.badge)

### Fallback color [#color]

`color` colors each value that maps to no color of its own. The panel's [palette](../../panels/branding.md#colors) gives the shade, here `Color::Info` from `halogen::Color` for the customers' countries.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/25]{meta='preview="A Country column with United States and United Kingdom in teal badges."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color)

### Value colors [#colors]

`colors` takes pairs of a value and a `Color`. `OrderStatus::colors()`, from `HasColor`, gives one for each status, and `OrderStatus::options()` the labels, so every stage has a name and a color. A later pair for the same value wins.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/26]{meta='preview="A Status column of badges with the statuses’ labels and colors: Shipped in blue, Processing in teal and Pending in amber."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.colors)

### Value labels [#labels]

`labels` takes pairs of a stored value and what shows for it: words, or a catalog key, which reads in the request's locale. The featured flag takes boolean keys. A later pair for the same value wins, and a value without a pair shows as it is. A value that doesn't serialize to JSON panics.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/27]{meta='preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.labels)

## Per record

These closures run on the server, once for each row that the list returns.

### Record descriptions [#description_with]

`description_with` writes each row's supporting line, in place of `description`'s column. Here a shipped order alone gets one, and `None` adds none.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/28]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description_with)

### Record tooltips [#tooltip_with]

`tooltip_with` shows the order's note on its number, in place of `tooltip`'s text. The text reaches the browser, so return only what the viewer may read.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/29]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip_with)

### Record colors [#color_with]

The color that `color_with` returns wins over the value colors and the fallback color. Here an empty shelf is danger and one to nine units a warning, while `None` keeps the usual color.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/30]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color_with)

### Record icons [#icon_with]

`icon_with` returns each record's icon, in place of the fixed `icon`. The order's status knows its icon through `HasIcon`, so the closure calls that method.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/31]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon_with)

## Clicks

### Cell action [#action]

`action::<MarkAsShipped>()` makes the status badge run that record action, in place of the row's link. Register the action in the resource's `record_actions`, or the panel fails to boot. A record that doesn't offer the action to the user opens its row as any other cell does, and the action's authorization and enabled state still apply.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/32]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.action)

### Cell navigation opt-out [#without_click]

`without_click()` keeps a click on the SKU from opening the row, so staff can select part of the code while the rest of the row stays a link. Interactive controls in a cell handle their own clicks.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/33]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_click)

## Testing

The test opens `OrderResource`'s list as a signed-in user, and `assert_table_column_exists` checks that the table has `Order::total`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/text_column.rs#tables/text-column/34]{meta='title="tests/tables.rs"'}

Compare the raw amount under `records.data` with `equals`, since the browser formats the currency. [Test tables](../testing/tables.md) covers the other list assertions.

## See also

- Reference: [TextColumn formatting](text-formatting.md)
- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Translate a field's values](../../forms/translatable-fields.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
