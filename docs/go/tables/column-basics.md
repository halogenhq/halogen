---
title: Column basics
description: Label a table's columns, sort and search them, decide who sees them, arrange them on each screen and link their cells.
type: reference
related:
  - tables/text-column
  - tables/layout
  - tables/search
  - tables/sort
  - users-and-access/authorization
prerequisites:
  - tables
filament: Column
---

A column shows one value of each record in the [resource's list](index.md). The setters on this page are the ones that the `table` package's columns share, whatever each draws.

## Usage

The customers' list searches and sorts by name, shows how many orders each customer has placed, and keeps the phone numbers behind the column manager. `ViewRevenue` is an ability of its own beside the resource's `Policy`, so an admin alone sees what each customer **Spent**.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/1]{meta='title="admin/customers.go"'}

**Binds to:** a field of the model, or one of the [relationship, aggregate and computed values](relationship-columns.md) that the constructors of `TextColumn`, `IconColumn` and `ProgressColumn` read.

**Checked at boot:** each pointer, which must lead to a column of the probe that the table's function receives, whether the column's value can sort or search, the model that `URLFunc`'s function reads, and the resource that `URLToRelated` needs. `laravel.New` returns the problems. [Related record links](#url_to_related) quotes one.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `Label` | Words or an `i18n.Label` | Names the header. |
| [Header help](#header_tooltip) | `HeaderTooltip` | Words or an `i18n.Label` | Explains the column beside its header. |
| [Wrapped headers](#wrap_header) | `WrapHeader` | None | Breaks a long header over several lines. |
| [Sorting](#sortable) | `Sortable` | None | Lets users order the list by the column. |
| [Search](#searchable) | `Searchable` | None | Adds the column to the list's search. |
| [User visibility](#toggleable) | `Toggleable` | None | Lets users hide the column. |
| [Initially hidden columns](#toggleable_hidden_by_default) | `ToggleableHiddenByDefault` | None | Hides the column until a user shows it. |
| [Policy access](#visible_for) | `VisibleFor` | `func() auth.Ability[U]` | Sends the column to the users whom an ability allows. |
| [Withheld columns](#hidden) | `Hidden` | None | Sends the column to nobody. |
| [Minimum container width](#visible_from) | `VisibleFrom` | `schema.ContainerSize` | Shows the column once the table is wide enough. |
| [Horizontal alignment](#alignment) | `Alignment` | `schema.Alignment` | Places the content across the cell. |
| [Vertical alignment](#vertical_alignment) | `VerticalAlignment` | `schema.VerticalAlignment` | Places the content within a tall row. |
| [Column width](#width) | `Width` | A CSS width | Sets the column's width. |
| [Remaining width](#grow) | `Grow` | None | Takes the width that the other columns leave. |
| [Empty sort values](#sort_nulls) | `SortNulls` | `table.Nulls` | Places the records without a value in a sort. |
| [Card title](#card_title-card_description-card_badge-card_meta) | `CardTitle` | None | Heads the record's card. |
| [Card description](#card_title-card_description-card_badge-card_meta) | `CardDescription` | None | Adds a line under the card's title. |
| [Card badge](#card_title-card_description-card_badge-card_meta) | `CardBadge` | None | Puts a badge beside the card's title. |
| [Card meta](#card_title-card_description-card_badge-card_meta) | `CardMeta` | None | Adds a fact at the card's foot. |
| [Value links](#url_with) | `URLFunc` | `func(*M) string` | Links each cell to a URL of yours. |
| [Related record links](#url_to_related) | `URLToRelated` | None | Links each cell to its related record's page. |

`U` is the panel's user type and `M` the resource's model. The links belong to the columns that show text, and `IconColumn` takes `URLFunc` too. Each column's own page lists the rest of its options.

Each function below can replace the `Table` of a resource over the model that it takes.

## The header

`Label` and `HeaderTooltip` take words, or a [catalog's label](../../panels/languages.md#label-your-own-fields-from-a-catalog) that reads in the request's locale.

### Label

Without `Label`, a column's header is its name in sentence case, so `orders_count` reads **Orders count**. Here the [count of a customer's orders](relationship-columns.md#textcolumncount) reads **Orders**.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/2]{meta='title="admin/customers.go"'}

[`TextColumn.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Label)

### Header help [#header_tooltip]

`HeaderTooltip` puts a help icon beside the header. A pointer over the icon beside **Total**, the keyboard's focus or a press shows that the amount includes shipping.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/3]{meta='title="admin/orders.go"'}

[`TextColumn.HeaderTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.HeaderTooltip)

### Wrapped headers [#wrap_header]

`WrapHeader` breaks a long header over several lines, so a short value doesn't take a wide column. `Width("1%")` narrows the count here and leaves the room to the names.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/4]{meta='title="admin/customers.go"'}

The count holds every order of the customer, since the sample shows the header alone. A count of one year's orders needs a relationship that reads that year.

[`TextColumn.WrapHeader` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.WrapHeader)

## Finding records

### Sorting [#sortable]

`Sortable` lets users order the list from the column's header or from **Sort by**. The list ignores a sort in the URL that the table doesn't declare. [Sort a table](sort.md) covers the default order and several levels.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/5]{meta='title="admin/orders.go"'}

[`TextColumn.Sortable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Sortable)

### Search [#searchable]

`Searchable` makes the list's search look in the column. A text column matches without regard to case and accents, and a column of another type matches any part of its value written as text. [Search a table](search.md) adds targets that no column shows.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/6]{meta='title="admin/customers.go"'}

[`TextColumn.Searchable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Searchable)

## Visibility

### User visibility [#toggleable]

`Toggleable` lists the column under **Columns** in the **View** menu. The signup day shows until the user hides it, and the browser remembers the choice.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/7]{meta='title="admin/customers.go"'}

[`TextColumn.Toggleable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Toggleable)

### Initially hidden columns [#toggleable_hidden_by_default]

`ToggleableHiddenByDefault` lists the column there too, and starts with it hidden. The page still receives the phone numbers, so use [policy access](#visible_for) for a value that a user may not read.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/8]{meta='title="admin/customers.go"'}

[`TextColumn.ToggleableHiddenByDefault` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.ToggleableHiddenByDefault)

### Policy access [#visible_for]

`VisibleFor` takes a policy's function without a record, which the panel asks on each request. Pass the function itself, as `VisibleFor(ViewRevenue)`.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/9]{meta='title="admin/customers.go"'}

For a user whom the ability denies, the server leaves out the column's schema and its values, and the column takes no part in the search, the sorts or the filters. The column's functions don't run. Check that no other column shows the same value.

[`TextColumn.VisibleFor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.VisibleFor)

### Withheld columns [#hidden]

`Hidden` withholds the column from every user, as `VisibleFor` does from the ones that its ability denies. No phone number leaves the server here.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/10]{meta='title="admin/customers.go"'}

[`TextColumn.Hidden` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Hidden)

### Minimum container width [#visible_from]

`VisibleFrom` measures the table's container, not the window. The country shows from `schema.ContainerSizeMD`, a width of `28rem`. A narrower table hides the column, and the browser still receives its values.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/11]{meta='title="admin/customers.go"'}

[`TextColumn.VisibleFrom` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.VisibleFrom)

## Look

### Horizontal alignment [#alignment]

`Alignment` places the header and the cells at `schema.AlignmentStart`, `AlignmentCenter` or `AlignmentEnd`. A column with a number format sits at the end without it. A plain count starts where text does, so this one asks for the end.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/12]{meta='title="admin/customers.go"'}

[`TextColumn.Alignment` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Alignment)

### Vertical alignment [#vertical_alignment]

`VerticalAlignment` matters in a row that another column makes tall. `schema.VerticalAlignmentStart` keeps the placement time beside the first line, and `VerticalAlignmentEnd` beside the last. The default is the middle.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/13]{meta='title="admin/orders.go"'}

[`TextColumn.VerticalAlignment` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.VerticalAlignment)

### Column width [#width]

`Width` takes a CSS width, such as `8rem` or `40%`. A width that the user drags in the header wins over it.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/14]{meta='title="admin/orders.go"'}

[`TextColumn.Width` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Width)

### Remaining width [#grow]

`Grow` gives the column the width that the others leave, and they take the width of their content. The notes fill the row here, cut after two lines. Growing columns in a [split](layout.md#lay-records-out-as-cards) share its spare width.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/15]{meta='title="admin/orders.go"'}

[`TextColumn.Grow` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.Grow)

### Empty sort values [#sort_nulls]

A sort puts the records without a value last, in both directions and on every database. `SortNulls(table.NullsFirst)` puts the orders that wait for shipment above the shipped ones.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/16]{meta='title="admin/orders.go"'}

[`TextColumn.SortNulls` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.SortNulls)

### Mobile card roles [#card_title-card_description-card_badge-card_meta]

On a phone, the list draws each record as a card. `CardTitle` heads it with the order's number, and `CardDescription`, `CardBadge` and `CardMeta` place the columns that take them.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/17]{meta='title="admin/orders.go"'}

Once a column takes a role, the card shows only the columns with one. A column that the user hid stays off the card. [Lay out a table on every screen](layout.md#choose-what-a-card-shows) shows a card with all four roles.

[`TextColumn.CardTitle` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.CardTitle)

## Links

A click on a row opens its record's page. A cell with a link of its own opens that link. When a column calls both setters below, the later one applies.

### Value links [#url_with]

`URLFunc` takes a function over the record, which the server calls for each row of the page. This one writes to the customer.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/18]{meta='title="admin/customers.go"'}

An empty string gives the cell no link, and neither does a URL whose scheme isn't safe to follow, such as `javascript:`. The row's link stays in effect there. `OpenURLInNewTab` opens the cell's link in a new tab.

[`TextColumn.URLFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.URLFunc)

### Related record links [#url_to_related]

`URLToRelated` goes on a [relationship column](relationship-columns.md#textcolumnrelationship). Each order's customer links to their own page, without a function that builds the URL.

::include[../../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/19]{meta='title="admin/orders.go"'}

The resource that the panel has for the related model decides where each cell leads:

| The user's access to the related record | The cell opens |
|---|---|
| The policy's `View` allows it | Its View page |
| `View` denies it or the policy has none, and `Update` allows it | Its edit page |
| Neither allows it, the resource has no such page, or its query leaves the record out | The row's page, as a cell without a link |

The customers' policy has no `View`, so a name opens the edit page. The URL holds the related model's [route key](../../resources/labels-and-urls.md#choose-a-path), which is the number for an order. A guest gets no link.

Each linked column costs one more query for a page of the list, which reads the related records through their resource.

A relationship to several records has no one page to open, and fails the boot. For the quantities of an order's items, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the items__quantity column can't link to its related record: the items relationship relates several records. Link a column of a relationship to one record, or drop URLToRelated
```

So does a related model that the panel has no resource of, or only a [nested one](../../resources/relation-managers.md#nested-resources), whose URL needs a parent that the cell doesn't name. Link such a cell with [`URLFunc`](#url_with).

[`TextColumn.URLToRelated` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TextColumn.URLToRelated)

## Testing

`halogentest.ReadList` reads a list's page, and `AssertTableColumnExists` finds a column by its name.

::include[../../../go/examples/shop/docs/tables/column-basics/tests/customers_test.go#tables/column-basics/20]{meta='title="tests/customers_test.go"'}

Request the customers as staff as well, and check that **Spent** is missing from the columns and from `records.data`. For a linked cell, compare `records.data.0.$cells.customer__name.url` with `AssertProp`, and use `AssertPropMissing` for a user without access. [Test tables](../testing/tables.md) covers the other assertions.

## See also

- Reference: [TextColumn](text-column.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- How-to: [Lay out a table on every screen](layout.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
