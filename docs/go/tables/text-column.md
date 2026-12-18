---
title: TextColumn
description: Display model fields in a table, control search and sorting, and choose text, badges, colors or actions for each cell.
type: reference
related:
  - tables/filter-basics
  - tables/grouping
  - tables/summaries
  - actions/write-an-action
  - testing
prerequisites:
  - resources
filament: TextColumn
---

`table.NewTextColumn` shows a field of a [resource's](../resources/index.md) record as text or a badge, with optional supporting text, icons and actions.

## Usage

The orders resource's `Table` takes `OrdersTable`. Each column takes a pointer into the order probe `o`. The number names the order over its shipping country, the badge shows its stage with the status's own icon, and staff sort by the total or the placement time and read the first 60 characters of the notes.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/1]{meta='title="admin/columns.go"'}

**Binds to:** a field of the model, a nullable one included, or one of the [relationship, aggregate and computed values](relationship-columns.md). [Formatting](text-formatting.md) follows the stored type: `Money("USD")` writes the amount in dollars, `DateTime()` the placement time and `SinceTooltip()` its age on hover.

**Checked at boot:** the field pointers, the types that the date, number and text setters need, and the model that each function reads. The order number is a string, even when every character is a digit.

<details>
<summary>A date format on the order number</summary>

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/2]{meta='title="admin/columns.go"'}

With `InvalidDate` as the orders table, `laravel.New` returns this error:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

Keep the number as text, and call `DateTime()` on `&o.PlacedAt`.

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Sorting](#sortable) | [`Sortable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Sortable) | None | Offers the stored value as a sort. |
| [Character ordering](#sort_collation) | [`SortCollation`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SortCollation) | `table.Collation` | Chooses how a sort compares text. |
| [Search](#searchable) | [`Searchable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Searchable) | None | Adds the column to the table's search. |
| [Exact text matching](#without_search_folding) | [`WithoutSearchFolding`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutSearchFolding) | None | Tells case and accents apart. |
| [Column search input](#searchable_individually) | [`SearchableIndividually`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SearchableIndividually) | None | Adds a search box under the header. |
| [Global search opt-out](#without_global_search) | [`WithoutGlobalSearch`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutGlobalSearch) | None | Leaves the column out of the shared search. |
| [Supporting value](#description) | [`Description`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Description) | A pointer to another field | Shows a second field under the value. |
| [Prefix](#prefix) | [`Prefix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | Words or an `i18n.Label` | Puts text before the value. |
| [Suffix](#suffix) | [`Suffix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | Words or an `i18n.Label` | Puts text after the value. |
| [Empty value text](#placeholder) | [`Placeholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Placeholder) | Words or an `i18n.Label` | Explains an empty cell. |
| [Default value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Default) | `any` | Gives the cell a value to show. |
| [Visible value limit](#limit) | [`Limit`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Cuts the text after a number of characters. |
| [Word limit](#words) | [`Words`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Cuts the text at a word's end. |
| [Wrapping](#wrap) | [`Wrap`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Wrap) | None | Lets the text take several lines. |
| [Line limit](#line_clamp) | [`LineClamp`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Caps the number of lines. |
| [Size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.TextSize` | Chooses the text's size. |
| [Weight](#weight) | [`Weight`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontWeight` | Emphasizes the text. |
| [Font family](#font_family) | [`FontFamily`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontFamily` | Chooses a theme font. |
| [Icon](#icon) | [`Icon`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Icon` | Places an icon before the text. |
| [Clipboard copying](#copyable) | [`Copyable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | None | Offers a copy button. |
| [Hover and focus text](#tooltip) | [`Tooltip`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Tooltip) | Words or an `i18n.Label` | Explains the value on hover or focus. |
| [Badges](#badge) | [`Badge`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | None | Shows the value in a badge. |
| [Fallback color](#color) | [`Color`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Color` | Chooses the base color. |
| [Value colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...schema.ValueColor` | Maps stored values to colors. |
| [Value labels](#labels) | [`Labels`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...i18n.ValueLabel` | Replaces stored values with labels. |
| [Record descriptions](#description_with) | [`DescriptionFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DescriptionFunc) | `func(*M) string` | Writes each row's supporting line. |
| [Record tooltips](#tooltip_with) | [`TooltipFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TooltipFunc) | `func(*M) string` | Writes each row's tooltip. |
| [Record colors](#color_with) | [`ColorFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ColorFunc) | `func(*M) schema.Color` | Picks each row's color. |
| [Record icons](#icon_with) | [`IconFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.IconFunc) | `func(*M) schema.Icon` | Picks each row's icon. |
| [Cell action](#action) | [`Action[A]`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Action) | None | Runs a record action from the cell. |
| [Cell navigation opt-out](#without_click) | [`WithoutClick`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutClick) | None | Leaves a click to the browser. |

`M` stands for the resource's model. An `i18n.Label` is a key of a [catalog](../panels/languages.md), which each request reads in its own language.

The [table package](https://pkg.go.dev/halogenhq.dev/halogen/table) lists the setters that every column shares, such as `Label`, `Width` and `Toggleable`. The format's setters, from `Prefix` to `Labels` in the table above, are the ones that an [infolist's text entry](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry) takes too, and both check them against the field's type at boot. The column embeds them from another package, so pkg.go.dev doesn't list them under `TextColumn`, and their links lead to the type. [TextColumn formatting](text-formatting.md) indexes the date, number, list and rich text setters, and [summaries](summaries.md) add totals under a column.

Each function below can replace `OrdersTable` on a resource of the model that it takes.

## Finding records

### Sorting [#sortable]

`Sortable()` lets staff order the list by the column from its header or **Sort by**. The list accepts the sorts that the table declares, and a formatted amount sorts by the stored number. [Sort a table](sort.md) covers the default order and several levels.

### Character ordering [#sort_collation]

`SortCollation(table.CollationBinary)` on a sortable text column orders by the characters' codes, upper case first, for codes where case matters. The default, `table.CollationCaseInsensitive`, follows the database's collation. On a column that isn't text, `SortCollation` fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

### Search [#searchable]

`Searchable()` adds the column to the [table's search](search.md), here the customer's name. A format or a prefix leaves the searched value as it is stored.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

### Exact text matching [#without_search_folding]

On a searchable text column, `WithoutSearchFolding()` tells case and accents apart, for codes where `AUD` and `aud` differ. A term still matches any part of the value.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

### Column search input [#searchable_individually]

`SearchableIndividually()` makes the column searchable and puts a search box under its header. The URL carries the email's terms in `search_columns[email]`, and the list applies them beside the shared search.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

### Global search opt-out [#without_global_search]

`WithoutGlobalSearch()` beside a column's own box lets staff look a phone number up, while the shared box leaves the numbers out.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

## Text

### Supporting value [#description]

`Description` takes a pointer to another field of the same probe, and the list sends that field with each record. The order's number stays the main value, with the shipping country under it.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

### Prefix

`Prefix("#")` shows the order's number after a hash. The route key stays the number alone.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

### Suffix

`Suffix(" units")` follows the formatted stock count. Put the space in the suffix.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

### Empty value text [#placeholder]

`Placeholder` shows muted text in an empty cell. An order that hasn't shipped shows **Not shipped** in place of a date. The record keeps its empty value.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

### Default value [#default]

`Default` gives the cell a value to format when the record has none. Choose one that the column's format and labels take. The stored phone stays empty.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

### Visible value limit [#limit]

`Limit(60)` cuts the shown text after 60 characters. The browser still receives the whole note.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

### Word limit [#words]

`Words(12)` keeps the first twelve words, where a character limit would cut a word in two. On a column that isn't text, it fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

### Wrapping [#wrap]

`Wrap()` lets a note take more lines as the table narrows, and a long one makes its whole row taller.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

### Line limit [#line_clamp]

`LineClamp` wraps the text and shows 1 to 255 lines of it, with an ellipsis after the last. Another count fails the boot, as `LineClamp(0)` does with `the notes column's LineClamp needs 1 to 255 lines, got 0`.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

### Size

`schema.TextSizeXS` fits a secondary code in extra small type. Without `Size`, the column takes the table's small text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

### Weight

`schema.FontWeightSemibold` sets the product's name apart from the other text in its row.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

### Font family [#font_family]

`schema.FontFamilyMono` gives each character of a code the same width. The theme supplies the font.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

### Icon

`Icon` takes an [icon](../panels/icons.md). A map pin marks the shipping country before its name.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

### Clipboard copying [#copyable]

`Copyable()` puts a copy button beside the SKU, which confirms the copy. The value stays read-only.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

### Hover and focus text [#tooltip]

`Tooltip` explains a value with text that every row shares, here what the total covers. Put what staff need while they scan the list in a visible description.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

## Badges and colors

### Badges [#badge]

`Badge()` shows the value in a badge, gray by default. Labels turn stored codes into words.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

### Fallback color [#color]

`Color` colors each value that maps to no color of its own. The panel's [palette](../panels/colors.md) gives the shade.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

### Value colors [#colors]

`Colors` takes `table.ValueColor` pairs. Build the colors and the labels from one list of statuses, so every stage has a name and a color. A later pair for the same value wins.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

### Value labels [#labels]

`Labels` takes `table.ValueLabel` pairs of a stored value and what shows for it: words, or an `i18n.Label`, which each request reads in its own language. When a status's `Label` method returns a catalog's label, each stage reads in the reader's language. A later pair for the same value wins, and a value without a pair shows as it is.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

## Per record

### Record descriptions [#description_with]

The server calls `DescriptionFunc`'s function with each record that the list returns. Here a shipped order alone gets a description, and an empty string adds none.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

### Record tooltips [#tooltip_with]

`TooltipFunc` shows the order's note on its number. Check the pointer before you read a nullable field. The text reaches the browser, so return only what the viewer may read.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

### Record colors [#color_with]

The color that `ColorFunc` returns wins over the value colors and the fallback color. Here an empty shelf is danger and fewer than ten units a warning, while an empty result keeps the usual color.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

### Record icons [#icon_with]

`IconFunc` returns each record's `schema.Icon`, in place of the fixed icon. The order's status knows its icon, so the column calls that method.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

## Clicks

### Cell action [#action]

Register [`MarkAsShipped`](../actions/write-an-action.md) in `RecordActions`, and give its type to `Action`. The cell runs the row's action of that type under the action's name: the one that its definition's `Name` gives, or else the type's in kebab case, `mark-as-shipped`. A type that the rows don't offer fails the boot. The action's authorization and enabled state still apply.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

### Cell navigation opt-out [#without_click]

`WithoutClick()` keeps a click on the cell from opening the row's link, so staff can select part of a SKU while the rest of the row stays a link.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

## Testing

Read the list with [`halogentest.ReadList`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList). `AssertTableColumnExists` checks that the table has the column, and `AssertCanSeeTableRecords` finds the record by its route key. Compare the raw amount in `records.data`, since the browser adds the currency's symbol.

::include[../../../go/examples/shop/docs/tables/text-column/tests/tables_test.go#tables/text-column/34]{meta='title="tests/tables_test.go"'}

[Test tables](../testing/tables.md) covers the other list assertions.

## See also

- Reference: [TextColumn formatting](text-formatting.md)
- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Search a table](search.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
