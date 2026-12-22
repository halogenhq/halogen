---
title: Text Column
description: Format values as text, badges, money, dates or lists, and give cells a description or action.
type: reference
related:
  - tables/column-basics
  - tables/relationship-columns
  - tables/grouping
  - tables/search
filament: TextColumn
api:
  rust: halogen::table::TextColumn
  go: halogenhq.dev/halogen/table.TextColumn
---

A `TextColumn` can show an order’s number, a labelled status badge or a total in dollars.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders: numbers with their shipping country, status badges, totals in dollars, placed dates and notes cut short."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/1]{meta='title="admin/columns.go"'}

## Options

See [Column basics](column-basics.md) for headings, visibility and links. [Search and sort](search.md) covers collation, folding and individual search boxes.

| Option | Rust | Go | Does |
|---|---|---|---|
| Order | `sort_collation` | `SortCollation` | Choose how text compares when sorting. |
| Search | `without_search_folding`, `searchable_individually`, `without_global_search` | `WithoutSearchFolding`, `SearchableIndividually`, `WithoutGlobalSearch` | Keep case and accents, add a column search or exclude global matches. |
| Translation | `translatable` | `Translatable` | Read and sort in the content locale. Search includes the fallback locale. |
| Second line | `description`, `description_with` | `Description`, `DescriptionFunc` | Show another column or text calculated from the record. |
| Affixes | `prefix`, `suffix` | `Prefix`, `Suffix` | Put text before or after the value. |
| Missing value | `placeholder`, `default` | `Placeholder`, `Default` | Show muted text or format a fallback as a value. |
| Length | `limit`, `words` | `Limit`, `Words` | Cut after a number of characters or words. |
| Lines | `wrap`, `line_clamp` | `Wrap`, `LineClamp` | Wrap freely or stop after a chosen number of lines. |
| Type | `size`, `weight`, `font_family` | `Size`, `Weight`, `FontFamily` | Set text size, weight and font. |
| Icon | `icon`, `icon_with` | `Icon`, `IconFunc` | Put a fixed or record-specific icon before the value. |
| Clipboard | `copyable` | `Copyable` | Show a copy button. |
| Help | `tooltip`, `tooltip_with` | `Tooltip`, `TooltipFunc` | Give every cell the same help or calculate it per record. |
| Badge | `badge` | `Badge` | Draw a badge around the value. |
| Color | `color`, `colors`, `color_with` | `Color`, `Colors`, `ColorFunc` | Set a fallback, map values or calculate the color per record. |
| Labels | `labels` | `Labels` | Replace stored values with readable names. |
| Click | `action`, `without_click` | `Action`, `WithoutClick` | Run a record action or exclude the cell from the row’s click. |

## Search a code or a name

Choose [search and sort rules](search.md) for the stored value. A translated column needs content locales and a driver that translates that field.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/4]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/5]{meta='preview="A Name column with Ethan Carter and Poppy Turner under a Search Name box."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/6]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/7]{meta='preview="An Email column with both customers’ addresses under the list’s search box and a Search Email box of its own."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/8]{meta='preview="A Phone column with +1 415 555 0142 and a dash, under a Search Phone box of its own and no list search."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

### Distinguish missing values

A placeholder can say **Not shipped**. Use a default for a value such as zero that should receive the column’s number format.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/9]{meta='preview="A Number column with each order number over its shipping country in muted text, such as 10263 over United States."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/10]{meta='preview="A Number column with each order number after a # prefix: #10263, #10264 and #10265."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/11]{meta='preview="A Stock column reading 25 units for the headphones and 64 units for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/12]{meta='preview="A Shipped at column with Nov 15, 2026, 4:05 PM for order 10263 and Not shipped in muted text for the others."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/13]{meta='preview="A Phone column with +1 415 555 0142 for the first customer and Not given for the second, who has none."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

### Fit a long value

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/14]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/15]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/16]{meta='preview="A Notes column with 10263’s delivery note wrapped over several lines, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/17]{meta='preview="A Notes column with 10263’s delivery note cut after two lines with an ellipsis, and dashes for the orders without notes."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/18]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in extra-small text."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/19]{meta='preview="A Name column with Aria Wireless Headphones and Pulse Sport Earbuds in semibold type."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/20]{meta='preview="A Sku column with AUD-1001 and AUD-1002 in a monospace font."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

### Draw attention to a status

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/21]{meta='preview="A Shipping country column with a map pin before United States, United Kingdom and France."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/22]{meta='preview="A Sku column with AUD-1001 and AUD-1002, each followed by a copy button."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/23]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/24]{meta='preview="A Status column with active in a gray badge for both products."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/25]{meta='preview="A Country column with United States and United Kingdom in teal badges."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/26]{meta='preview="A Status column of badges with the statuses’ labels and colors: Shipped in blue, Processing in teal and Pending in amber."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/27]{meta='preview="A Featured column reading Featured for the headphones and Not featured for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

### Use the whole record

Callbacks run on the server. For example, two orders in the same state may need different colors if one is overdue.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/28]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/29]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/30]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/31]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

### Run an action from the cell

Register the action among the resource’s record actions. When the user can’t run it on a row, clicking follows the row’s usual behavior.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/32]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column.rs#tables/text-column/33]

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

## Formatting [#text-formatting]

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-1]{meta='title="src/admin/resources/products.rs" preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Date and time | `date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | Show a date, a timestamp, a clock time or a relative time. |
| Detail | `date_style`, `time_style` | `DateStyle`, `TimeStyle` | Choose how much detail each part shows. |
| Time on hover | `date_tooltip`, `date_time_tooltip`, `time_tooltip`, `since_tooltip` | `DateTooltip`, `DateTimeTooltip`, `TimeTooltip`, `SinceTooltip` | Show a second representation on hover or focus. |
| Time zone | `timezone` | `Timezone` | Display a timestamp in an IANA zone. |
| Amount | `numeric`, `money` | `Numeric`, `Money` | Set decimal places or an ISO currency code. |
| Scale | `divide_by`, `compact` | `DivideBy`, `Compact` | Divide before formatting or abbreviate large numbers. |
| Locale | `locale` | `Locale` | Use a BCP 47 language tag for formatting. |
| Code names | `country_name`, `currency_name`, `language_name`, `time_zone_name` | `CountryName`, `CurrencyName`, `LanguageName`, `TimeZoneName` | Expand codes to names and show the UTC offset for a zone. |
| Items | `list`, `bulleted`, `separator` | `List`, `Bulleted`, `Separator` | Put items on separate lines, add bullets or split stored text into items. |
| Long lists | `limit_list`, `expandable_limited_list` | `LimitList`, `ExpandableLimitedList` | Show the first items and a count. Optionally let users reveal the rest. |
| Rich text | `markdown`, `html` | `Markdown`, `HTML` | Render sanitized content using the rich editor’s allow-list. |

### Show a date or time [#time]

Use a temporal field. :rust[The compiler rejects a date formatter on a string.]:go[Panel registration rejects a date formatter on a string.]

<details>
<summary>Why an order number can’t show a date</summary>

::include[../../rust/examples/shop/tests/compile_fail/tables/text_column/usage_2.rs#tables/text-column/2]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/2]{meta='title="admin/columns.go"'}

:::rust
```text
error[E0277]: a date component can't show a column of type `String`
```
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```
:::

Keep the number as text and format :rust[`Order::placed_at`]:go[`&o.PlacedAt`] instead.

</details>

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-2]{meta='preview="A Customer since column with each customer’s join date, Nov 3, 2025 and Nov 18, 2025."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-2]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-3]{meta='preview="A Placed at column with each order’s date and time, from Nov 14, 2026, 9:30 AM to Nov 21, 2026, 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-4]{meta='preview="A Placed at column with the times alone: 9:30 AM, 2:12 PM and 8:47 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-5]{meta='preview="A Placed at column giving each order’s placement as relative time, counted back from today."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-6]{meta='preview="A Placed at column with the dates written out: November 14, 2026, November 20, 2026 and November 21, 2026."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-6]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-7]{meta='preview="A Placed at column with dates and times to the second, such as Nov 14, 2026, 9:30:00 AM."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-7]{meta='title="admin/orders.go"'}

### Pair relative and exact times

A timestamp follows the viewer’s time zone unless you supply one. A calendar date or clock time alone has no zone to convert.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-8]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-9]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-9]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-10]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-10]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-11]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-12]{meta='preview="A Shipped at column with 10263’s shipping time in Berlin, Nov 15, 2026, 5:05 PM, and dashes for the orders not shipped."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-12]{meta='title="admin/orders.go"'}

### Show money and quantities [#divide_by]

For prices stored in cents, divide by 100 before formatting. The divisor must be nonzero.

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-13]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-13]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-14]{meta='preview="A Price column with $249.00 for the headphones and $129.00 for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-14]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-15]{meta='preview="A Stock column counted in dozens: 2.1 dozen for the headphones and 5.3 dozen for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-15]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-16]{meta='preview="A Total column in euros written the German way: 378,00 €, 129,00 € and 64,50 €."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-16]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-17]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-17]{meta='title="admin/products.go"'}

### Expand a code [#country_name]

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-country-name]{meta='preview="A Country column with United States and United Kingdom for the stored codes US and GB."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/customers.go#tables/text-column/text-formatting-country-name]{meta='title="admin/customers.go"'}

### Show a list

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-18]{meta='preview="A Files column listing each product’s photo paths one per line, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-18]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-19]{meta='preview="A Files column listing each product’s photo paths as bullet points, three for the headphones and one for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-19]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-20]{meta='preview="A Files column with the headphones’ first two photo paths followed by and 1 more, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-20]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-21]{meta='preview="An Images column with the headphones’ first two photo paths and a Show 1 more link, and the earbuds’ single path."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-21]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-22]{meta='preview="A Notes column with 10263’s delivery note split at its semicolon into two gray badges, each cut at the column’s width, and dashes for the other orders."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-22]{meta='title="admin/orders.go"'}

### Render rich text

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-23]

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/orders.go#tables/text-column/text-formatting-23]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/text_formatting.rs#tables/text-column/text-formatting-24]{meta='preview="A Description column with each product’s formatted text: active noise cancelling in bold and two bullet points for the headphones, one sentence for the earbuds."'}

::include[../../go/examples/shop/docs/tables/text-column/text-formatting/admin/products.go#tables/text-column/text-formatting-24]{meta='title="admin/products.go"'}
