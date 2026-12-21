---
title: TextColumn
description: Display model fields in a table, control search and sorting, and choose text, badges, colors, translations or actions for each cell.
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

`table.NewTextColumn` shows a field of a [resource's](../resources/index.md) record as text or a badge, with optional supporting text, icons and a cell action.

## Usage

The orders resource's `Table` takes `OrdersTable`, whose columns each take a pointer into the order probe `o`. The number is searchable and shows the shipping country under it. The status badge takes its labels and colors from the statuses and each order's icon from its status. Staff sort by the total or the placement time, and read the first 60 characters of the notes.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/1]{meta='title="admin/columns.go"'}

**Binds to:** a field of the model, a nullable one included, one of the [relationship, aggregate, computed and loaded values](relationship-columns.md), or a plugin's [related value](../extending/custom-components.md#give-a-field-a-column-and-an-entry-the-value) through `table.NewRelatedTextColumn`. [Formatting](text-formatting.md) follows the stored type: `Money("USD")` writes the amount in dollars, `DateTime()` the placement time and `SinceTooltip()` its age on hover.

**Checked at boot:** the field pointers, the types that the date, number, text and translation setters need, and the model that each function reads. An order number is a string, even when every character is a digit.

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
| [Content locale](#translatable) | [`Translatable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Translatable) | None | Shows a translated value in the list's content locale. |
| [Supporting value](#description) | [`Description`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Description) | A pointer to another field | Shows a second field under the value. |
| [Prefix](#prefix) | [`Prefix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | Words or an `i18n.Label` | Puts text before the value. |
| [Suffix](#suffix) | [`Suffix`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | Words or an `i18n.Label` | Puts text after the value. |
| [Empty value text](#placeholder) | [`Placeholder`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Placeholder) | Words or an `i18n.Label` | Explains an empty cell. |
| [Default value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Default) | `any` | Gives an empty cell a value to format. |
| [Visible value limit](#limit) | [`Limit`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Cuts the text after a number of characters. |
| [Word limit](#words) | [`Words`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Cuts the text after a number of words. |
| [Wrapping](#wrap) | [`Wrap`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Wrap) | None | Lets the text take several lines. |
| [Line limit](#line_clamp) | [`LineClamp`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `int` | Caps the number of lines. |
| [Size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.TextSize` | Chooses the text's size. |
| [Weight](#weight) | [`Weight`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontWeight` | Chooses the text's weight. |
| [Font family](#font_family) | [`FontFamily`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.FontFamily` | Chooses one of the theme's fonts. |
| [Icon](#icon) | [`Icon`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Icon` | Places an icon before the value. |
| [Clipboard copying](#copyable) | [`Copyable`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | None | Adds a copy button. |
| [Hover and focus text](#tooltip) | [`Tooltip`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Tooltip) | Words or an `i18n.Label` | Shows the same tooltip on every cell. |
| [Badges](#badge) | [`Badge`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | None | Shows the value in a badge. |
| [Fallback color](#color) | [`Color`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `schema.Color` | Colors the values without a color of their own. |
| [Value colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...schema.ValueColor` | Maps values to colors. |
| [Value labels](#labels) | [`Labels`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn) | `...i18n.ValueLabel` | Shows a label in place of a value. |
| [Record descriptions](#description_with) | [`DescriptionFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.DescriptionFunc) | `func(context.Context, *M) string` | Computes each row's supporting line. |
| [Record tooltips](#tooltip_with) | [`TooltipFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.TooltipFunc) | `func(context.Context, *M) string` | Computes each row's tooltip. |
| [Record colors](#color_with) | [`ColorFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ColorFunc) | `func(*M) schema.Color` | Picks each row's color. |
| [Record icons](#icon_with) | [`IconFunc`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.IconFunc) | `func(*M) schema.Icon` | Picks each row's icon. |
| [Cell action](#action) | [`Action[A]`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Action) | None | Runs a record action from the cell. |
| [Cell navigation opt-out](#without_click) | [`WithoutClick`](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WithoutClick) | None | Keeps a click on the cell from opening the row. |

`M` is the resource's model. An `i18n.Label` is a key of a [catalog](../../panels/languages.md), which each request reads in its own language.

[Column basics](column-basics.md) covers the setters that every column shares, such as `Label`, `Width`, visibility and `URLFunc`. The format's setters, from `Prefix` to `Labels` in the table above, are the ones that an [infolist's text entry](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry) takes too, and both check them against the field's type at boot. The column embeds them from another package, so pkg.go.dev doesn't list them under `TextColumn`, and their links lead to the type. [TextColumn formatting](text-formatting.md) indexes the date, number, list and rich text setters, and [summaries](summaries.md) add totals under a column.

Each function below can replace `OrdersTable` on a resource of the model that it takes.

## Finding records

### Sorting [#sortable]

`Sortable()` offers the column in its header and in **Sort by**. A sort compares the stored values, so a formatted amount sorts by its number. Records without a value come last in both directions. [Sort a table](sort.md) covers the default order and several levels.

### Character ordering [#sort_collation]

A sort orders text alphabetically, upper and lower case together, as the database's collation does: `table.CollationCaseInsensitive`, the default. `table.CollationBinary` orders by code point, upper case first, for codes where case matters such as SKUs. Binary ordering on a column that isn't text fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/4]{meta='title="admin/columns.go"'}

### Search [#searchable]

`Searchable()` adds the customer's name to the [table's search](search.md), as `?search=`. The search ignores case and accents, so "pho" finds "Phở". A format or a prefix leaves the searched value as it is stored. A `db.JSON[any]` field searched without [`Translatable`](#translatable) fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/5]{meta='title="admin/columns.go"'}

### Exact text matching [#without_search_folding]

`WithoutSearchFolding()` tells case and accents apart, for codes where `AUD` and `aud` differ. A term still matches any part of the value. On a column that isn't text, it fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/6]{meta='title="admin/columns.go"'}

### Column search input [#searchable_individually]

`SearchableIndividually()` puts a search box under the email's header and makes the column searchable. The list's query carries its terms as `search_columns[email]`, and the list keeps the records whose email holds each word, beside the shared search.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/7]{meta='title="admin/columns.go"'}

### Global search opt-out [#without_global_search]

`WithoutGlobalSearch()` beside a column's own box lets staff look a phone number up there, while the shared box leaves the numbers out.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/8]{meta='title="admin/columns.go"'}

## Text

A column's fixed texts, its prefix, suffix, placeholder and tooltip, take words or a [catalog's label](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale.

### Content locale [#translatable]

`Translatable()` shows a JSON field that holds a value for each content locale, such as a product's summary, in the list's content locale. The field is a `db.JSON[any]` or a `*db.JSON[any]`, and the boot refuses any other type.

A **Content language** switcher above the list picks the locale, which the list keeps in its query as `?locale=vi`. The panel's translation driver reads each value with its fallback. When it falls back to another locale, the cell shows that locale beside the value. `Sortable` orders by the shown locale's text, and `Searchable` looks in it and in the fallback locale.

The panel fails to boot without content locales or a translation driver, and when the driver doesn't translate the column. [Translate a field's values](../../forms/translatable-fields.md#show-a-translatable-column-in-a-list) covers the switcher, the stored map and the filter of missing translations.

### Supporting value [#description]

`Description` takes a pointer to another field of the same probe, which the list sends with each record. The order's number stays the value, with the shipping country under it in muted text.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/9]{meta='title="admin/columns.go"'}

### Prefix

`Prefix("#")` shows each order number after a hash. The stored number and the route key stay the number alone.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/10]{meta='title="admin/columns.go"'}

### Suffix

`Suffix(" units")` follows the stock count, which `Numeric(0)` writes as a whole number. Put the space in the suffix.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/11]{meta='title="admin/columns.go"'}

### Empty value text [#placeholder]

`Placeholder` shows muted text in a cell without a value. An order that hasn't shipped shows **Not shipped** in place of a date. The record keeps its empty value, and the placeholder matches no search.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/12]{meta='title="admin/columns.go"'}

### Default value [#default]

`Default` gives a cell without a value one to show, which the column's format and labels treat as any other. Choose one that they take. **Not given** shows in the list, and the stored phone stays empty. A value that doesn't encode as JSON fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/13]{meta='title="admin/columns.go"'}

### Visible value limit [#limit]

`Limit(60)` cuts a note after 60 characters and shows the whole note on hover. The browser receives the whole value. A count under one fails the boot, as `Limit(0)` does with `the notes column's Limit needs at least 1 character, got 0`.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/14]{meta='title="admin/columns.go"'}

### Word limit [#words]

`Words(12)` keeps the first twelve words, where a character limit would cut a word in two. The tooltip shows the whole note. On a column that isn't text, it fails the boot.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/15]{meta='title="admin/columns.go"'}

### Wrapping [#wrap]

`Wrap()` lets a note take as many lines as the cell's width needs, and a long one makes its row taller.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/16]{meta='title="admin/columns.go"'}

### Line limit [#line_clamp]

`LineClamp` wraps the text and shows 1 to 255 lines of it, with an ellipsis after the last. The server still sends the whole value. Another count fails the boot, as `LineClamp(0)` does with `the notes column's LineClamp needs 1 to 255 lines, got 0`.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/17]{meta='title="admin/columns.go"'}

### Size

A column takes the table's small text. `schema.TextSizeXS` fits a secondary code such as the SKU.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/18]{meta='title="admin/columns.go"'}

### Weight

`schema.FontWeightSemibold` sets the product's name apart from the other text in its row. The orders list gives its numbers the same weight.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/19]{meta='title="admin/columns.go"'}

### Font family [#font_family]

`schema.FontFamilyMono` gives each character of a code the same width. The theme supplies the font.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/20]{meta='title="admin/columns.go"'}

### Icon

`Icon` takes an [icon](../../panels/branding.md#icons), here a map pin before the shipping country. `schema.CustomIcon` names one that an icon set or your asset module draws.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/21]{meta='title="admin/columns.go"'}

### Clipboard copying [#copyable]

`Copyable()` puts a copy button beside each SKU, which confirms the copy. The value stays read-only.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/22]{meta='title="admin/columns.go"'}

### Hover and focus text [#tooltip]

`Tooltip` explains a value with text that every row shares. Hovering over or focusing the total shows **Shipping included**. Put what staff need while they scan the list in a visible description.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/23]{meta='title="admin/columns.go"'}

## Badges and colors

### Badges [#badge]

`Badge()` shows the product's status in a badge, gray unless a color says otherwise. [Labels](#labels) turn stored codes into words.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/24]{meta='title="admin/columns.go"'}

### Fallback color [#color]

`Color` colors each value that maps to no color of its own. The panel's [palette](../../panels/branding.md#colors) gives the shade, here `schema.ColorInfo` for the customers' countries.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/25]{meta='title="admin/columns.go"'}

### Value colors [#colors]

`Colors` takes `schema.ValueColor` values, which `table.ValueColor(value, color)` makes. Build the colors and the labels from one list of statuses, so every stage has a name and a color. A later color for the same value wins.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/columns.go"'}

### Value labels [#labels]

`Labels` takes `i18n.ValueLabel` values, which `table.ValueLabel(value, label)` makes from a stored value and what shows for it: words, or an `i18n.Label`, which each request reads in its own language. When a status's `Label` method returns a catalog's label, each stage reads in the reader's language. The featured flag takes boolean values. A later label for the same value wins, and a value without one shows as it is.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/27]{meta='title="admin/columns.go"'}

## Per record

These functions run on the server, once for each row that the list returns.

### Record descriptions [#description_with]

`DescriptionFunc` writes each row's supporting line, in place of `Description`'s field. Here a shipped order alone gets one, and an empty string adds none.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/28]{meta='title="admin/columns.go"'}

### Record tooltips [#tooltip_with]

`TooltipFunc` shows the order's note on its number, in place of `Tooltip`'s text. Check the pointer before you read a nullable field. The text reaches the browser, so return only what the viewer may read.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/29]{meta='title="admin/columns.go"'}

### Record colors [#color_with]

The color that `ColorFunc` returns wins over the value colors and the fallback color. Here an empty shelf is danger and fewer than ten units a warning, while an empty result keeps the usual color.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/30]{meta='title="admin/columns.go"'}

### Record icons [#icon_with]

`IconFunc` returns each record's `schema.Icon`, in place of the fixed `Icon`. The order's status knows its icon, so the function calls that method.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/31]{meta='title="admin/columns.go"'}

## Clicks

### Cell action [#action]

`Action[MarkAsShipped]()` makes the status badge run the row's [`MarkAsShipped`](../actions/write-an-action.md) action, in place of the row's link. The cell finds the action by its type, under the name that its definition's `Name` gives, or else the type's in kebab case, `mark-as-shipped`. Register the action in the resource's `RecordActions`, or the panel fails to boot. A record that doesn't offer the action to the user opens its row as any other cell does, and the action's authorization and enabled state still apply.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/32]{meta='title="admin/columns.go"'}

### Cell navigation opt-out [#without_click]

`WithoutClick()` keeps a click on the SKU from opening the row, so staff can select part of the code while the rest of the row stays a link. Interactive controls in a cell handle their own clicks.

::include[../../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/33]{meta='title="admin/columns.go"'}

## Testing

Read the list with [`halogentest.ReadList`](https://pkg.go.dev/halogenhq.dev/halogen/halogentest#ReadList). `AssertTableColumnExists` checks that the table has the column, and `AssertCanSeeTableRecords` finds the record by its route key.

::include[../../../go/examples/shop/docs/tables/text-column/tests/tables_test.go#tables/text-column/34]{meta='title="tests/tables_test.go"'}

Compare the raw amount under `records.data`, since the browser formats the currency. [Test tables](../testing/tables.md) covers the other list assertions.

## See also

- Reference: [TextColumn formatting](text-formatting.md)
- How-to: [Lay out a table on every screen](layout.md)
- How-to: [Translate a field's values](../../forms/translatable-fields.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
