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

`table.NewTextColumn` displays a field from a [resource](../resources/index.md) as text or a badge.

## Usage

Pass `OrdersTable` to the resource's `Table` method. Each column takes a pointer into the order probe `o`. The number identifies the order, the badge shows its stage and the total sorts as an amount.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/1]{meta='title="admin/columns.go"'}

**Binds to** a model field, including a nullable field. Choose formatting for its stored type. `Money("USD")` formats the amount in dollars. `DateTime()` shows the placement time and `SinceTooltip()` adds its age on hover.

**Checked at boot** are the field pointers, the types required by date and text options and the model each callback reads. For example, the number is a string even when every character is a digit.

<details>
<summary>A date format on the order number</summary>

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/2]{meta='title="admin/columns.go"'}

With `InvalidDate` as the orders table, `laravel.New` returns the following error.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds
```

Keep the number as text and use `DateTime()` on `&o.PlacedAt`.

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Sorting](#sortable) | [`Sortable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Sortable) | No argument | Offer the stored value as a sort key. |
| [Character ordering](#sort_collation) | [`SortCollation`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SortCollation) | `table.Collation` | Choose how to compare text. |
| [Search](#searchable) | [`Searchable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Searchable) | No argument | Include the column in table search. |
| [Exact text matching](#without_search_folding) | [`WithoutSearchFolding`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutSearchFolding) | No argument | Distinguish case and accents. |
| [Column search input](#searchable_individually) | [`SearchableIndividually`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SearchableIndividually) | No argument | Add a search box under the header. |
| [Global search opt-out](#without_global_search) | [`WithoutGlobalSearch`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutGlobalSearch) | No argument | Exclude a column from the shared search. |
| [Supporting value](#description) | [`Description`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Description) | a pointer to another field | Show a second attribute below the value. |
| [Prefix](#prefix) | [`Prefix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `string` or an `i18n.Label` | Put text before the value. |
| [Suffix](#suffix) | [`Suffix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `string` or an `i18n.Label` | Put text after the value. |
| [Empty value text](#placeholder) | [`Placeholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Placeholder) | `string` or an `i18n.Label` | Explain an empty cell. |
| [Default value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Default) | `any` | Supply a display value. |
| [Visible value limit](#limit) | [`Limit`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Limit visible characters. |
| [Word limit](#words) | [`Words`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Stop at a word boundary. |
| [Wrapping](#wrap) | [`Wrap`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Wrap) | No argument | Allow several lines. |
| [Line limit](#line_clamp) | [`LineClamp`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Cap the number of lines. |
| [Size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.TextSize` | Choose the text size. |
| [Weight](#weight) | [`Weight`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontWeight` | Emphasize text. |
| [Font family](#font_family) | [`FontFamily`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontFamily` | Select a theme font. |
| [Icon](#icon) | [`Icon`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Icon` | Place an icon before the text. |
| [Clipboard copying](#copyable) | [`Copyable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | No argument | Offer a copy button. |
| [Hover and focus text](#tooltip) | [`Tooltip`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Tooltip) | `string` or an `i18n.Label` | Explain a value on hover or focus. |
| [Badges](#badge) | [`Badge`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | No argument | Display a badge. |
| [Fallback color](#color) | [`Color`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Color` | Choose a base color. |
| [Value colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...schema.ValueColor` | Map stored values to colors. |
| [Value labels](#labels) | [`Labels`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...schema.ValueLabel` | Replace values with labels. |
| [Record descriptions](#description_with) | [`DescriptionFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DescriptionFunc) | `func(*M) string` | Compose the supporting line. |
| [Record tooltips](#tooltip_with) | [`TooltipFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TooltipFunc) | `func(*M) string` | Compose the tooltip. |
| [Record colors](#color_with) | [`ColorFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ColorFunc) | `func(*M) schema.Color` | Pick a color for this row. |
| [Record icons](#icon_with) | [`IconFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.IconFunc) | `func(*M) schema.Icon` | Pick an icon for this row. |
| [Cell action](#action) | [`Action[A]`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Action) | No argument | Offer a record action in the cell. |
| [Cell navigation opt-out](#without_click) | [`WithoutClick`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutClick) | No argument | Leave clicks to the browser. |

`M` stands for the resource's model. An `i18n.Label` is a key of a [catalog](../panels/languages.md), which each request reads in its own language.

The [table package](https://pkg.go.dev/halogenhq.dev/halogen/table) also lists shared column options such as `Label`, `Width` and `Toggleable`. The format's setters, `Prefix`, `Suffix`, `Limit`, `Words`, `LineClamp`, `Size`, `Weight`, `FontFamily`, `Icon`, `Copyable`, `Badge`, `Color`, `Colors` and `Labels`, are the ones that an [infolist's text entry](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry) takes too, and both check them against the field's type at boot. The column embeds them from another package, so pkg.go.dev doesn't list them, and their links lead to the `TextColumn` type. Each function below can replace `OrdersTable` on the resource for the model it takes.

## Finding records

### Sorting [#sortable]

Call `Sortable()` to let users order the list from the column header or **Sort by**. The server accepts declared sorts. Sorting a formatted amount compares the stored numbers.

### Character ordering [#sort_collation]

Use `table.CollationBinary` on a sortable text column when the case of a code matters. The default is `table.CollationCaseInsensitive`. A binary collation on a non-text column fails at boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

### Search [#searchable]

`Searchable()` includes the column in the list's search box. Here a customer can be found by name. Formatting a value or adding a prefix leaves the search target unchanged.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

### Exact text matching [#without_search_folding]

On a searchable text column, `WithoutSearchFolding()` preserves case and accents when matching the search terms. Use it for codes where `AUD` and `aud` mean different things. It doesn't require a match against the whole value.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

### Column search input [#searchable_individually]

`SearchableIndividually()` enables search and adds a separate input for this column. The URL carries the email query in `search_columns[email]`. The list applies it alongside the shared search.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

### Global search opt-out [#without_global_search]

Pair `WithoutGlobalSearch()` with an individual input so users can look up phone numbers without matching those numbers in a general search. This setting concerns the table's search box.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

## Text

### Supporting value [#description]

Pass a pointer to a second field of the same probe, which the compiler checks is a pointer. Halogen includes that attribute in the returned records. The order number stays the main value, with the shipping country below it.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

### Prefix

Use `Prefix` to display an order number with a leading `#`. The route key stays the original number.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

### Suffix

Add the unit after the formatted stock count. Include the space in the suffix.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

### Empty value text [#placeholder]

`Placeholder` shows muted text when a value is missing. For an order that hasn't shipped, the cell explains the absent date. It writes nothing to the record.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

### Default value [#default]

`Default` supplies a value for the cell to format when the record has none. Choose a value that works with the column's formatting and labels. The stored phone number stays empty.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

### Visible value limit [#limit]

`Limit` shortens the displayed text after the requested number of characters. The browser still receives the full note and can show it in a tooltip.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

### Word limit [#words]

Choose `Words` when a character limit would cut a word in two. The cell keeps the first twelve words here. The panel checks at boot that the column holds text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

### Wrapping [#wrap]

`Wrap()` lets a note occupy additional lines as the table narrows. Long notes can increase the height of the whole row.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

### Line limit [#line_clamp]

`LineClamp` turns on wrapping and limits the number of lines, from 1 to 255. The ellipsis marks text beyond the last visible line. Another count fails the boot with `the notes column's LineClamp needs 1 to 255 lines`.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

### Size

Use `schema.TextSizeXS` for a compact secondary identifier. Leave `Size` unset for the table's normal small text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

### Weight

`schema.FontWeightSemibold` draws attention to the product name when several columns contain text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

### Font family [#font_family]

Use `schema.FontFamilyMono` to align characters in codes. The theme supplies the font.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

### Icon

Pass an [icon name](../panels/icons.md) to `Icon`. A map pin marks the destination without replacing the country name.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

### Clipboard copying [#copyable]

`Copyable()` adds a button beside the SKU. The user gets confirmation after copying and the value remains read-only.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

### Hover and focus text [#tooltip]

Use `Tooltip` for a short explanation shared by every row. Put information users need while scanning the list in a visible description.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

## Badges and colors

### Badges [#badge]

`Badge()` puts a categorical value in a gray badge by default. Use labels to turn stored status codes into words for the team.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

### Fallback color [#color]

`Color` sets the color for values without a matching color of their own. The panel's [palette](../panels/colors.md) determines the shade.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

### Value colors [#colors]

Pass `table.ValueColor` pairs to `Colors`. Build the colors and labels from the same status list so every stage has both a name and a color. A later mapping for the same value wins.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

### Value labels [#labels]

`table.ValueLabel` pairs a stored value with the text to display. A later pair replaces an earlier one for the same value. Unmapped values keep their own text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

## Per record

### Record descriptions [#description_with]

The server calls the function with each returned record. Here only orders that have shipped get a description. Return an empty string when there's no text to add.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

### Record tooltips [#tooltip_with]

Use the order's note as hover and focus text on its number. Check the pointer before reading a nullable field. The returned text reaches the browser, so only use information the viewer may read.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

### Record colors [#color_with]

A color returned by `ColorFunc` takes precedence over the value mapping and base color. Here zero stock means danger, fewer than ten units means warning and an empty result leaves the usual color in place.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

### Record icons [#icon_with]

Return a `schema.Icon` to override the fixed icon for a record. The order's status already knows its icon, so the column can use that method.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

## Clicks

### Cell action [#action]

Register [`MarkAsShipped`](../actions/write-an-action.md) in `RecordActions` and give its type to `Action`. The cell runs the record action of that type under the action's own name, the one its definition's `Name` gives or else the type's in kebab case, `mark-as-shipped`. A type that the rows don't offer stops the panel at boot. The action's authorization and enabled state still apply.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

### Cell navigation opt-out [#without_click]

`WithoutClick()` keeps a click on this cell from opening the row's link. A team member can select part of a SKU while the rest of the row remains a link.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

## Testing

Read the list with [`halogentest.ReadList`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList). `AssertTableColumnExists` checks that the table has the column, and `AssertCanSeeTableRecords` finds the record by its route key. Compare the raw amount in `records.data`: the browser adds the currency symbol.

::include[../../../go/examples/shop/docs/tables/text-column/tests/tables_test.go#tables/text-column/34]{meta='title="tests/tables_test.go"'}

## See also

- [How to group rows](grouping.md)
- [Reference for filter options](filter-basics.md)
- [Explanation of the schema and renderer](../concepts/schema-and-renderers.md)
- [Testing guide for panels](../testing/index.md)
