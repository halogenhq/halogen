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

`TextColumn` shows a record value as text or a badge, with optional supporting text, icons and actions.

## Usage

In `OrderResource::table`, make the order number searchable and put the shipping country below it. The status badge uses `HasOptions` for labels, `HasColor` for colors and `HasIcon` for the icon on each order. Staff can sort by total or placement time and scan the first 60 characters of the notes.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: numbers with their shipping country, status badges, totals in dollars, placed dates and notes cut short."'}

**Binds to:** a stored value or one of the [relationship, aggregate and computed values](relationship-columns.md).

**Compiles only on:** the value types each option accepts. Search requires text. [Formatting](text-formatting.md) checks the corresponding numeric, temporal or list bound, including for nullable values.

Even when the order number contains only digits, its type is `String`. Calling `date_time()` on it fails at compile time.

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
| [Sorting](#sortable) | `sortable` | None | Offers the column as a sort key. |
| [Character ordering](#sort_collation) | `sort_collation` | `Collation` | Sets the collation for text. |
| [Search](#searchable) | `searchable` | None | Adds a target to the list search. |
| [Exact text matching](#without_search_folding) | `without_search_folding` | None | Preserves case and accent distinctions. |
| [Column search input](#searchable_individually) | `searchable_individually` | None | Adds a dedicated input. |
| [Global search opt-out](#without_global_search) | `without_global_search` | None | Excludes this target from the shared input. |
| [Supporting value](#description) | `description` | a model column | Displays another field below the value. |
| [Prefix](#prefix) | `prefix` | `impl Into<Label>` | Prepends text. |
| [Suffix](#suffix) | `suffix` | `impl Into<Label>` | Appends text. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Explains a missing value. |
| [Default value](#default) | `default` | `impl Into<V>` | Formats a substitute value. |
| [Visible value limit](#limit) | `limit` | `u32` | Limits characters. |
| [Word limit](#words) | `words` | `u32` | Limits whole words. |
| [Wrapping](#wrap) | `wrap` | None | Uses multiple lines. |
| [Line limit](#line_clamp) | `line_clamp` | `u8` | Caps the number of lines. |
| [Size](#size) | `size` | `TextSize` | Sets the text size. |
| [Weight](#weight) | `weight` | `FontWeight` | Sets the stroke weight. |
| [Font family](#font_family) | `font_family` | `FontFamily` | Chooses a theme font family. |
| [Icon](#icon) | `icon` | `Icon` | Places a symbol before the value. |
| [Clipboard copying](#copyable) | `copyable` | None | Copies the value to the clipboard. |
| [Hover and focus text](#tooltip) | `tooltip` | `impl Into<Label>` | Shows a fixed tooltip. |
| [Badges](#badge) | `badge` | None | Encloses the value in a badge. |
| [Fallback color](#color) | `color` | `Color` | Sets a base color. |
| [Value colors](#colors) | `colors` | pairs of a value and a `Color` | Maps values to colors. |
| [Value labels](#labels) | `labels` | pairs of a value and a label | Maps values to readable names. |
| [Record descriptions](#description_with) | `description_with` | `Fn(&M) -> impl Into<Option<String>>` | Computes supporting text. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&M) -> impl Into<Option<String>>` | Computes hover and focus text. |
| [Record colors](#color_with) | `color_with` | `Fn(&M) -> Option<Color>` | Overrides color for a record. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&M) -> Option<Icon>` | Chooses a symbol for a record. |
| [Cell action](#action) | `action` | an action type | Triggers an authorized record action. |
| [Cell navigation opt-out](#without_click) | `without_click` | None | Prevents a click from opening the row. |

See [Column basics](column-basics.md) for layout, visibility and links. [TextColumn formatting](text-formatting.md) indexes the date, number, list and rich text options. Use [summaries](summaries.md) for totals in the footer.

## Finding records

### Sorting [#sortable]

`TextColumn::sortable` makes **Total** and **Placed** available in the header and **Sort by** menu. Both sort on the underlying values. [Sort a table](sort.md) covers default ordering and multiple levels.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### Character ordering [#sort_collation]

For product identifiers, import `Collation` from `halogen::table` and select `Binary`. The SKU column then uses binary ordering. Otherwise the database determines the text order.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_collation)

### Search [#searchable]

Add `searchable()` to the customer name to include it in the [table search](search.md). A stored column needs `String` or `Option<String>`. The search doesn't inspect a JSON list.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/5]{meta='preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

### Exact text matching [#without_search_folding]

For identifiers whose spelling matters, disable case and accent folding on the server. The SKU stays searchable.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/6]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_search_folding)

### Column search input [#searchable_individually]

`searchable_individually()` gives customer email its own input and also enables the shared search. The individual term goes under `search_columns[email]`.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/7]{meta='preview="An Email column with both customers’ addresses under the list’s search box and a Search Email box of its own."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable_individually)

### Global search opt-out [#without_global_search]

To search phone numbers only through their own input, pair `searchable_individually()` with `without_global_search()`.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/8]{meta='preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_global_search)

## Text

The fixed texts of a column, its prefix, suffix, placeholder and tooltip, take words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Supporting value [#description]

Give `description` another column on the same model. Here the server sends each order's shipping country so the cell can show it below the number.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/9]{meta='preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description)

### Prefix

Add `#` before each order number with `prefix`. The stored number keeps its original spelling.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/10]{meta='preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.prefix)

### Suffix

Include the space in `" units"` to separate the stock count from its unit. `numeric(0)` displays a whole number.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/11]{meta='preview="A Stock column reading 25 units for the headphones and 64 units for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.suffix)

### Empty value text [#placeholder]

On an order without a shipment time, `placeholder` shows **Not shipped** in muted text. The database value stays null and the placeholder can't match a search.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/12]{meta='preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.placeholder)

### Default value [#default]

Use `default` for a substitute that should receive the column's normal formatting and label rules. The optional phone column accepts a `String`. **Not given** appears only in the list.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/13]{meta='preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.default)

### Visible value limit [#limit]

`limit(60)` shortens long order notes to 60 characters. Hover over the shortened text to read the full note.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/14]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.limit)

### Word limit [#words]

Use `words(12)` to stop after the twelfth word. The tooltip keeps the full note.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/15]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.words)

### Wrapping [#wrap]

Let the notes occupy as many lines as they need with `wrap()`. The available cell width determines the breaks.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/16]{meta='preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap)

### Line limit [#line_clamp]

Use `line_clamp(2)` when you want at most two lines of notes. The cell shows an ellipsis for overflow. The server still sends the complete value.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/17]{meta='preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.line_clamp)

### Size

The default text size is small. To reduce the size of a secondary identifier, import `TextSize` from `halogen::table` and choose `ExtraSmall` for the SKU.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/18]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.size)

### Weight

Give the product name more weight with `FontWeight::SemiBold`. The orders resource uses the same weight for order numbers.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/19]{meta='preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.weight)

### Font family [#font_family]

Choose `FontFamily::Mono` for codes such as product SKUs. The theme supplies the monospace font.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/20]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.font_family)

### Icon

This `table` function takes and returns `Table<Order>`. It imports `halogen::Icon` and puts a map pin before the shipping country. Use `Icon::custom` for a symbol supplied by your asset module.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/21]{meta='preview="A Shipping country column with a map pin before United States, United Kingdom and France."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon)

### Clipboard copying [#copyable]

Call `copyable()` on the SKU column to add a named clipboard button beside each code. The button confirms a successful copy. The value stays read-only.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/22]{meta='preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.copyable)

### Hover and focus text [#tooltip]

Set `tooltip` for the same explanation on every row. Hovering over or focusing the dollar total shows **Shipping included**.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/23]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip)

## Badges and colors

### Badges [#badge]

`badge()` gives the product status a gray background by default. Add [labels](#labels) for display names that differ from the stored values.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/24]{meta='preview="A Status column with active in a gray badge for both products."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.badge)

### Fallback color [#color]

A fixed `color` supplies the fallback for values without their own mapping. This customer table imports `halogen::Color` and applies `Color::Info` to country badges.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/25]{meta='preview="A Country column with United States and United Kingdom in teal badges."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color)

### Value colors [#colors]

Supply value and color pairs through `colors`. A later pair for the same key wins. This `Table<Order>` function reads both badge labels and colors from `OrderStatus`.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/26]{meta='preview="A Status column of badges with the statuses’ labels and colors: Shipped in blue, Processing in teal and Pending in amber."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.colors)

### Value labels [#labels]

`labels` replaces matching values with text. The last label for each key wins. Unmapped values keep their usual display. On the products list, use boolean keys for the featured flag.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/27]{meta='preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.labels)

## Per record

### Record descriptions [#description_with]

`description_with` runs on the server for each returned row. The closure maps a shipment timestamp to a line naming the destination. An unshipped order contributes no description.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/28]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.description_with)

### Record tooltips [#tooltip_with]

Return a string or optional string from `tooltip_with`. This closure copies the order's notes for the tooltip on the number cell.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/29]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.tooltip_with)

### Record colors [#color_with]

In this products table, `color_with` marks zero stock as danger and one through nine units as warning. Returning `None` leaves the column's ordinary color in place.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/30]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.color_with)

### Record icons [#icon_with]

Import `HasIcon` to use the status enum's icon. The closure receives `&Order` and returns `Some` for each status. A supplied icon overrides a fixed column icon.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/31]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.icon_with)

## Clicks

### Cell action [#action]

Import `MarkAsShipped` from `crate::admin::actions`. The `table` function makes the status badge a trigger for that record action. Register the action in `record_actions` on the same resource or the panel fails boot.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/32]

The action's authorization and enabled state still determine whether the user can run it.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.action)

### Cell navigation opt-out [#without_click]

Call `without_click()` on the SKU so users can select the code without opening the record. Interactive controls handle their own clicks.

::include[../../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/33]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.without_click)

## Testing

The test imports `OrderResource` from `app::admin::resources` and opens its index as a signed-in user. After selecting the typed resource, `assert_table_column_exists` verifies that it exposes `Order::total`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/text_column.rs#tables/text-column/34]{meta='title="tests/tables.rs"'}

Use `equals` under `records.data` to check a stored amount. Check the formatted currency in a browser. [Test tables](../testing/tables.md) covers typed list assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
