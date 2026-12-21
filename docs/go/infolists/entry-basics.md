---
title: Entry basics
description: Set an entry's label, grid place, link, visibility and actions, and show read-only entries among a form's fields.
type: reference
related:
  - infolists
  - resources/view-page
  - layouts/compose
  - testing/resources
prerequisites:
  - infolists
filament: Entry
---

Every entry of an [infolist](index.md) can describe its value, take a place in the grid and decide who receives it.

## Usage

Build an `*entries.Infolist` over `*models.Product` in two columns. The product name spans the row. The slug links to the storefront and has a **Preview** action of its own. Only the users whom `policies.ViewProductCost` allows receive the supplier's price.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/products.go#infolists/entry-basics/1]{meta='title="admin/products.go"'}

`Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** a field of the probe, a related record's column, an aggregate of a relationship or what a function computes from the record. Each entry type sets the values it shows, as [TextEntry](text-entry.md) holds its formatters to the field's type.

**Checked at boot:** that the functions of `URLFunc`, `VisibleFunc` and a computed entry read the infolist's own model, that a form's entry takes no `VisibleFor`, `VisibleFunc` or suffix action, and that a suffix action is one of the resource's record actions.

<details>
<summary>An entry with <code>VisibleFor</code> in a form</summary>

`laravel.New` returns, for Shop's products with the cost entry, its `VisibleFor` included, as the form's first component:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the cost entry's VisibleFor, VisibleFunc and suffix action apply on the View page: put it in the resource's Infolist, or hide it from the form with a layout's VisibleFor
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `Label` | `string` or an `i18n.Label` | Names the value. |
| [Hidden label](#hidden_label) | `HiddenLabel` | None | Keeps the label for screen readers alone. |
| [Inline label](#inline_label) | `InlineLabel` | None | Aligns label and value side by side. |
| [Empty value text](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Explains an absent value. |
| [Help text](#helper_text) | `HelperText` | `string` or an `i18n.Label` | Shows an explanation beneath the value. |
| [Hover and focus text](#tooltip) | `Tooltip` | `string` or an `i18n.Label` | Explains on hover or focus. |
| [Horizontal alignment](#alignment) | `Alignment` | `schema.Alignment` | Positions the value horizontally. |
| [Grid span](#column_span) | `ColumnSpan`, `ResponsiveColumnSpan` | `int`, or a `schema.Responsive[schema.ColumnSpan]` | Chooses how many columns to occupy. |
| [Full grid span](#column_span_full) | `ColumnSpanFull` | None | Uses the entire row. |
| [Grid start](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Chooses the first column. |
| [Visual order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Changes the visual sequence. |
| [Value links](#url_with) | `URLFunc` | `func(record *M) string` | Makes the value a link. |
| [Separate browser tab](#open_url_in_new_tab) | `OpenURLInNewTab` | None | Keeps the panel open. |
| [Excluded operations](#hidden_on) | `HiddenOn` | `...schema.Operation` | Omits the entry on chosen pages. |
| [Allowed operations](#visible_on) | `VisibleOn` | `...schema.Operation` | Includes the entry on chosen pages alone. |
| [Policy access](#visible_for) | `VisibleFor` | A policy function without a record | Checks a user ability. |
| [Record visibility](#visible_with) | `VisibleFunc` | `func(record *M) bool` | Tests the current record. |
| [Record action](#suffix_action) | `SuffixAction[A]` | An action type | Offers a registered operation. |
| [URL action](#suffix_url_action) | `SuffixURLAction` | `*action.URLAction[M]` | Offers another destination. |

The examples below use [`entries.NewTextEntry`](text-entry.md). The same setters apply to the other entries of package `entries` where the page supports them.

## Labels

An entry's label, like its placeholder, help text and tooltip, takes words or a label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale.

### Label

`Label` names the value. The default is the column's name in words with a capital first letter, so `shipping_country` reads **Shipping country**. Give the stock code a label of its own to keep its capitals.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/2]{meta='title="admin/products.go"'}

[`TextEntry.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Label)

### Hidden label [#hidden_label]

`HiddenLabel()` suits a value that identifies itself on sight, such as the product name above. Screen readers still read the label.

[`TextEntry.HiddenLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.HiddenLabel)

### Inline label [#inline_label]

`InlineLabel()` puts the label beside the value. The price and the cost share the label column, so the amounts line up.

[`TextEntry.InlineLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.InlineLabel)

## Empty values and hints

### Empty value text [#placeholder]

`Placeholder` stands in for a missing value. In this order infolist, an absent `ShippedAt` shows **Not shipped yet** in muted text, and the timestamp stays empty.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/shipment.go#infolists/entry-basics/3]{meta='title="admin/orders.go"'}

[`TextEntry.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Placeholder)

### Help text [#helper_text]

`HelperText` stays below the value. In the product example it tells readers that the cost is what the supplier charges for one unit.

[`TextEntry.HelperText` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.HelperText)

### Hover and focus text [#tooltip]

`Tooltip` explains a value on hover or focus. A fixed tooltip takes precedence over date and time tooltips. Use help text for details that everyone needs to see.

[`TextEntry.Tooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Tooltip)

## Placement

### Horizontal alignment [#alignment]

Pass `schema.AlignmentStart`, `schema.AlignmentCenter` or `schema.AlignmentEnd`. Values start at the leading edge by default. The stock entry in [Usage](#usage) aligns to the other end.

[`TextEntry.Alignment` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.Alignment)

### Grid span [#column_span]

`ColumnSpan` takes a number of columns from 1 to 255, and `ResponsiveColumnSpan` a `schema.Responsive[schema.ColumnSpan]` by container size. An entry at the infolist's top level fills the grid by default. An entry inside a grid or a repeated item starts at one column. This product infolist gives the name two columns and the price one.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/4]{meta='title="admin/products.go"'}

[`TextEntry.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.ColumnSpan)

### Full grid span [#column_span_full]

`ColumnSpanFull()` stretches the entry across its grid at every container size. Use it for a heading or a long description.

[`TextEntry.ColumnSpanFull` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.ColumnSpanFull)

### Grid start [#column_start]

`ColumnStart` reserves space before a value. `schema.NewResponsive(2)` starts it in the second column at every size. This three-column infolist leaves the first column free, starts the name in the second and puts the SKU in the third.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/5]{meta='title="admin/products.go"'}

[`TextEntry.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.ColumnStart)

### Visual order [#column_order]

A negative `ColumnOrder` moves an entry before the components without an order, and a positive one after them. In this function the SKU comes first in the declaration, but the name appears first.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/6]{meta='title="admin/products.go"'}

Chain `From` on the `schema.Responsive` value to vary the order by width. Keep the source order meaningful for keyboard and screen reader users.

[`TextEntry.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.ColumnOrder)

## Links

### Value links [#url_with]

In a customer infolist, turn the email address into a `mailto` link. The function takes the `*models.Customer` and returns a URL, or `""` for none.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/customers.go#infolists/entry-basics/7]{meta='title="admin/customers.go"'}

A panel destination opens through Inertia, and any other link navigates as usual. Relative paths and the schemes `http`, `https`, `mailto` and `tel` are allowed. An empty or rejected URL leaves plain text. The function must read the infolist's model, which the boot checks.

[`TextEntry.URLFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.URLFunc)

### Separate browser tab [#open_url_in_new_tab]

Chain `OpenURLInNewTab()` on the entry to keep the View page open. In [Usage](#usage), the slug and its **Preview** action each set it on their own.

[`TextEntry.OpenURLInNewTab` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.OpenURLInNewTab)

## Pages

### Excluded operations [#hidden_on]

`HiddenOn` leaves the entry and its state out of the pages of `schema.OperationCreate`, `schema.OperationEdit` or `schema.OperationView`. Pass several operations, or call it again. An order has no creation time while the user is creating it.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entry-basics/8]{meta='title="admin/orders.go"'}

[`TextEntry.HiddenOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.HiddenOn)

### Allowed operations [#visible_on]

`VisibleOn` lists the operations where an entry belongs. Each call adds more.

[`TextEntry.VisibleOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.VisibleOn)

## Who sees an entry

The server checks access before it sends the entry and its state. Route keys and titles travel apart from the entries, so keep sensitive values out of both.

### Policy access [#visible_for]

Define a policy ability that takes the user alone. Shop's policies hold `ViewProductCost` beside the product's other abilities.

::include[../../../go/examples/shop/policies/policies.go#infolists/entry-basics/9]{meta='title="policies/policies.go"'}

Pass the function to `VisibleFor` on the cost entry of the product infolist. For the staff, the View page leaves out the entry and its value.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/cost.go#infolists/entry-basics/10]{meta='title="admin/products.go"'}

An entry with `VisibleFor` in a form fails the boot. Put the `VisibleFor` on a layout around it there.

```text
the cost entry's VisibleFor, VisibleFunc and suffix action apply on the View page: put it in the resource's Infolist, or hide it from the form with a layout's VisibleFor
```

[`TextEntry.VisibleFor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.VisibleFor)

### Record visibility [#visible_with]

`VisibleFunc` decides from the record. In the order infolist, the shipment entry stays out until `ShippedAt` has a value. Use a [placeholder](#placeholder) when the team needs to see that the order hasn't shipped.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entry-basics/12]{meta='title="admin/orders.go"'}

The function must read the infolist's model, and only an infolist's entry takes it. The boot checks both.

[`TextEntry.VisibleFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.VisibleFunc)

## Actions beside a value

### Record action [#suffix_action]

Put **Mark as shipped** beside the status badge by passing the action's type to `SuffixAction`. The button keeps its authorization, confirmation and input.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/status.go#infolists/entry-basics/13]{meta='title="admin/orders.go"'}

List the action in the resource's `RecordActions` or `ViewHeaderActions` too, as Shop's orders do. Without that, the panel fails to boot:

```text
its infolist's status entry shows the admin.MarkAsShipped action, which isn't one of its record actions: add it to RecordActions or ViewHeaderActions
```

[`TextEntry.SuffixAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.SuffixAction)

### URL action [#suffix_url_action]

`SuffixURLAction` places a [record link](../../actions/placing-actions.md#url-actions) after the value. The storefront preview in [Usage](#usage) has its own `URLFunc`, which takes the request's context and returns an error. The same scheme rules apply. An action without `URLFunc` fails the boot.

```text
the slug entry's suffix action: the preview action has no URL: set it with URLFunc
```

[`TextEntry.SuffixURLAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#TextEntry.SuffixURLAction)

## Layouts

Arrange entries with the [layouts](../layouts/compose.md) of package `form`: a section, a fieldset, a group, a grid, a flex row or [tabs](../layouts/tabs.md). A layout can set access for every value it holds.

### Outer grid [#infolistcolumns]

`Infolist.Columns` defaults to two columns. A number of columns gives each one at least 14rem, and `ResponsiveColumns` takes explicit breakpoints. This function fits the name, the SKU and the stock across three columns when space permits.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/16]{meta='title="admin/products.go"'}

[`Infolist.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#Infolist.Columns)

### Lazy sections [#sectionlazy]

`Section.Lazy()` asks for the section's values once it comes into view. This product infolist sends the name first. The collapsible **Search engines** section loads the keyword badges and the structured data under `lazyEntries.search-engines`, its heading in kebab case.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/search_engines.go#infolists/entry-basics/17]{meta='title="admin/products.go"'}

A lazy section inside a lazy section loads its own values. A form, an action modal's content and a repeatable entry's items refuse a lazy section at boot.

[`Section.Lazy` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Lazy)

### Layout policy access [#sectionvisible_for]

Give a section, a fieldset, a group, a grid, a flex row, tabs or a single tab a `VisibleFor` ability. If it denies the user, the server leaves out the layout and its entries' values, and `AssertInfolistEntryHidden` passes for those entries.

[`Section.VisibleFor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.VisibleFor)

### Layout record visibility [#sectionvisible_with]

Combine `VisibleFor` and `VisibleFunc` when access depends on both the user and the product. This **Purchasing** section needs the permission to read the cost and a product with a cost. If either fails, the page receives neither the cost nor the computed margin.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/purchasing.go#infolists/entry-basics/18]{meta='title="admin/products.go"'}

Only an infolist's layout takes `VisibleFunc`.

[`Section.VisibleFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.VisibleFunc)

### Section actions [#sectionheader_actions]

Pass `entries.HeaderAction[A]()` to `Section.HeaderActions`. This order infolist offers shipping beside the section's heading, with the shipment time and country below it.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/shipping.go#infolists/entry-basics/19]{meta='title="admin/orders.go"'}

`entries.HeaderURLAction` puts a link with its own URL there. A hidden section takes its actions with it. A typed action follows its registered visibility and disabled state. An action that the resource doesn't list fails the boot.

```text
its infolist's section shows the admin.MarkAsShipped action in its header, which isn't one of its record actions: add it to RecordActions or ViewHeaderActions
```

[`Section.HeaderActions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.HeaderActions)

## Entries in forms

A form shows text, icon, color, code, key-value and custom entries beside its fields. Each reads a stored or computed value, and the form's validation and save skip it. Give a computed entry a name apart from the form's fields.

The order form below edits the number. On Edit, it also shows the creation time, with an absolute timestamp in the tooltip.

::include[../../../go/examples/shop/docs/infolists/entry-basics/admin/number_form.go#infolists/entry-basics/21]{meta='title="admin/orders.go"'}

Aggregates, repeatable entries and images show on the View page alone, and the panel fails to boot with one in a form. A form's entry also refuses `VisibleFor`, `VisibleFunc` and a suffix action.

## Testing

In a [View test](../testing/resources.md), check both the entry and its data. This test reads the same product as an admin and as one of the staff. The admin receives the decimal cost as `"118.75"`. The staff see the price, while the cost entry and the record's `cost` are absent.

::include[../../../go/examples/shop/docs/infolists/entry-basics/tests/products_test.go#infolists/entry-basics/22]{meta='title="tests/products_test.go"'}

`AssertInfolistEntryState` checks the values that load with the record. For a lazy section, reload its prop with `ReloadOnly` and compare the nested path with `AssertProp`, as the [structured data test](code-entry.md#testing) does.

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [TextEntry](text-entry.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
