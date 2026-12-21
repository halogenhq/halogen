---
title: Entry basics
description: Configure shared entry labels, grid placement, links, visibility and actions, and place read-only entries in forms.
type: reference
related:
  - infolists
  - infolists/text-entry
  - resources/view-page
  - layouts/section-and-fieldset
  - testing/resources
prerequisites:
  - infolists
filament: Entry
---

Every entry in an [infolist](index.md) can describe a value, place it in the grid and control who receives it.

## Usage

Build an `Infolist<Product>` with two columns. The product name spans the row. The slug links to the storefront and has a separate **Preview** action. Only users who pass `ProductPolicy::view_cost` receive the supplier's price.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/1]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones over a two-column grid: Store page aria-wireless-headphones, inline Price $249.00, inline Cost $118.50 with a helper line, and Stock 25 aligned right."'}

**Binds to:** values an entry reads from a column, computes from a record or loads through a relation.

**Compiles only on:** entries compatible with the infolist's model. Each entry type sets its own value bounds. For example, [TextEntry](text-entry.md) checks the type before it offers a money formatter.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | `impl Into<Label>` | Names the value. |
| [Hidden label](#hidden_label) | `hidden_label` | None | Keeps the label for screen readers alone. |
| [Inline label](#inline_label) | `inline_label` | None | Aligns label and value side by side. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<Label>` | Explains an absent value. |
| [Help text](#helper_text) | `helper_text` | `impl Into<Label>` | Shows an explanation beneath the value. |
| [Hover and focus text](#tooltip) | `tooltip` | `impl Into<Label>` | Explains on hover or focus. |
| [Horizontal alignment](#alignment) | `alignment` | `Alignment` | Positions the value horizontally. |
| [Grid span](#column_span) | `column_span` | a number, or a `Responsive` value | Chooses how many columns to occupy. |
| [Full grid span](#column_span_full) | `column_span_full` | None | Uses the entire row. |
| [Grid start](#column_start) | `column_start` | a number, or a `Responsive` value | Chooses the first column. |
| [Visual order](#column_order) | `column_order` | a number, or a `Responsive` value | Changes the visual sequence. |
| [Value links](#url_with) | `url_with` | `Fn(&M) -> impl Into<Option<String>>` | Makes the value a link. |
| [Separate browser tab](#open_url_in_new_tab) | `open_url_in_new_tab` | None | Keeps the panel open. |
| [Excluded operations](#hidden_on) | `hidden_on` | `Operation` | Omits the entry on chosen pages. |
| [Allowed operations](#visible_on) | `visible_on` | `Operation` | Includes the entry on chosen pages alone. |
| [Policy access](#visible_for) | `visible_for` | a policy method without a record | Checks a user ability. |
| [Record visibility](#visible_with) | `visible_with` | `Fn(&M) -> bool` | Tests the current record. |
| [Record action](#suffix_action) | `suffix_action` | an action type | Offers a registered operation. |
| [URL action](#suffix_url_action) | `suffix_url_action` | `UrlAction<M>` | Offers another destination. |

The examples below use `TextEntry`. The same settings apply to the other entry builders where the page supports them.

## Labels

An entry's label, like its placeholder, help text and tooltip, takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Label

`label` names the value. The default turns the column name into sentence case. In the product components, give the stock code an explicit label to keep its capitals.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/2]{meta='title="src/admin/resources/products.rs" preview="An entry labelled SKU showing the headphones’ stock-keeping unit, AUD-1001."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.label)

### Hidden label [#hidden_label]

Use `hidden_label()` for a value that identifies itself visually, such as the product name above. Screen readers still get the label.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_label)

### Inline label [#inline_label]

`inline_label()` puts the label beside the value. Price and cost share the label column so the amounts line up.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.inline_label)

## Empty values and hints

### Empty value text [#placeholder]

Use `placeholder` for a missing value. In this order infolist, an absent `shipped_at` displays **Not shipped yet** in muted text. The timestamp stays empty.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/3]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.placeholder)

### Help text [#helper_text]

`helper_text` stays below the value. In the product example it tells readers that cost means the supplier's charge for one unit.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.helper_text)

### Hover and focus text [#tooltip]

`tooltip` explains a value on hover or focus. A fixed tooltip takes precedence over date and time tooltips. Use help text for details everyone needs to see.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.tooltip)

## Placement

### Horizontal alignment [#alignment]

Import `Alignment` from `halogen::entries`. Choose `Start`, `Center` or `End`. Values start at the leading edge by default. The stock entry above aligns to the other end.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.alignment)

### Grid span [#column_span]

Use `column_span` with a number or a `Responsive` setting. Outer entries fill the grid by default. Entries inside grids and repeated items start at one column. This product infolist gives the name two columns and the price one.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/4]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones spans two columns beside Price $249.00 in a three-column grid."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span)

### Full grid span [#column_span_full]

`column_span_full()` stretches the entry across its current grid at every container size. Use it for a heading or a long description.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span_full)

### Grid start [#column_start]

Set `column_start` to reserve space before a value. This three-column infolist leaves the first column free, starts the name in the second and puts the SKU in the third.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/5]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones starts in column two, with SKU AUD-1001 in column three."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_start)

### Visual order [#column_order]

A negative `column_order` moves an entry before unordered components. A positive value moves it after them. In this function the SKU comes first in the declaration, but the name appears first visually.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/6]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones appears before SKU AUD-1001."'}

Use `Responsive` to vary the order by width. Keep the source order meaningful for keyboard and screen reader users.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_order)

## Links

### Value links [#url_with]

In a customer infolist, turn the email address into a `mailto` link. The callback receives `&Customer` and can return a URL or `None`.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/7]{meta='title="src/admin/resources/customers.rs"'}

Panel destinations use Inertia. Other links use ordinary navigation. Relative paths and the schemes `http`, `https`, `mailto` and `tel` are allowed. An absent or rejected URL leaves plain text.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.url_with)

### Separate browser tab [#open_url_in_new_tab]

Chain `open_url_in_new_tab()` on the entry to keep the View page open. In [Usage](#usage) the slug and its **Preview** action each set this option independently.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.open_url_in_new_tab)

## Pages

### Excluded operations [#hidden_on]

Import `halogen::form::Operation`. Use `hidden_on` to omit the entry and its state from Create, Edit or View. Repeat the call for additional exclusions. An order has no creation time while the user is creating it.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/8]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_on)

### Allowed operations [#visible_on]

Use `visible_on` to list the operations where an entry belongs. Each call adds another allowed operation.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_on)

## Who sees an entry

The server checks access before sending the entry and its state. Route keys and titles travel independently. Keep sensitive values out of both.

### Policy access [#visible_for]

Define a policy ability that takes only the user. Add `view_cost` to your product policy alongside the existing methods.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/9]{meta='title="src/models/product.rs"'}

Pass the method to `visible_for` on the cost entry in the product infolist. The View page and record modal omit the entry and its value for staff.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/10]{meta='title="src/admin/resources/products.rs"'}

Putting that entry in a form fails boot. Use a surrounding layout's access rule there.

```text
the `cost` entry's `visible_for`, `visible_with` and suffix action apply on the View page: put it in the resource's `infolist()`, or hide it from a form with a layout's `visible_for`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_for)

### Record visibility [#visible_with]

Use `visible_with` for a decision that depends on the record. In the order infolist, omit the shipment entry entirely until `shipped_at` has a value. Use a [placeholder](#placeholder) if the team needs to see that it hasn't shipped.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/12]{meta='title="src/admin/resources/orders.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_with)

## Actions beside a value

### Record action [#suffix_action]

Put **Mark as shipped** beside the status badge. Import the action from `crate::admin::actions` and pass its type to `suffix_action`. The button keeps its authorization, confirmation and input.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/13]{meta='title="src/admin/resources/orders.rs"'}

Register it in `record_actions` or `view_header_actions` too. Without that registration, the View request returns `500`.

```text
the `status` entry's suffix action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_action)

### URL action [#suffix_url_action]

Use `suffix_url_action` to place a [record link](../../actions/placing-actions.md#url-actions) after the value. The storefront preview in the first example has its own URL callback. The same scheme restrictions apply. Omitting the callback panics when the entry is built.

```text
the `slug` entry's suffix action `preview` has no URL: give it one with `url_with`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_url_action)

## Layouts

Arrange entries with [Section, Fieldset and Group](../layouts/section-and-fieldset.md), Grid, Flex or Tabs. A layout can set access for all the values it contains.

### Outer grid [#infolistcolumns]

`Infolist::columns` defaults to two columns. Numeric counts allow at least 14rem per column. Use `Responsive` for explicit breakpoints. This function fits name, SKU and stock across three columns when space permits.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/16]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones, SKU AUD-1001 and Stock 25 occupy a three-column grid."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.Infolist.html#method.columns)

### Lazy sections [#sectionlazy]

`Section::lazy()` requests values when the section enters view. This product infolist sends the name first. The collapsible **Search engines** section loads keyword badges and structured data under `lazyEntries.search-engines`.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/17]{meta='title="src/admin/resources/products.rs"'}

Nested lazy sections load independently. Modal infolists and repeatable items reject lazy sections at boot.

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy)

### Layout policy access [#sectionvisible_for]

Give a Section, Fieldset, Group, Grid, Flex, Tabs or individual tab a `visible_for` ability. If it denies the user, the server omits the layout and its entries' values. `assert_infolist_entry_hidden` then passes for those entries.

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_for)

### Layout record visibility [#sectionvisible_with]

Combine `visible_for` and `visible_with` when access depends on both user and product. This **Purchasing** section requires permission to read cost and a product with a cost. If either check fails, the page receives neither the cost nor the computed margin.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/18]{meta='title="src/admin/resources/products.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_with)

### Section actions [#sectionheader_actions]

Pass `InfolistActions` to `Section::header_actions`. This order infolist offers shipping beside the section heading and shows the shipment time and country below it.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/19]{meta='title="src/admin/resources/orders.rs"'}

Use `add_url` for a link with its own URL. A hidden section takes its actions with it. A typed action follows its registered visibility and disabled state. A missing registration fails the View request.

```text
the `Shipping` section's header action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

## Entries in forms

A form can display stored or computed text, icons, colors, code, key-value maps and supported custom entries. Give each entry a name distinct from the editable inputs. Form validation and saving skip these read-only values.

The order form below edits the number. On Edit, it also shows the creation time with an absolute timestamp in the tooltip.

::include[../../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/21]{meta='title="src/admin/resources/orders.rs"'}

Relationships, aggregates, repeated items and images need View loading. Form entries also reject entry-level abilities, record predicates and suffix actions.

## Testing

In a [View test](../testing/resources.md), check both the entry and its data. This test reads the same product as an admin and as staff. The admin receives the decimal cost as `"118.50"`. Staff see the price, but the cost entry and `record.cost` are absent.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/entry_basics.rs#infolists/entry-basics/22]{meta='title="tests/product_view.rs"'}

Use `assert_infolist_entry_state` for eager values. For a lazy section, request the optional prop with `reload_only` and compare the nested path with `equals`, as in the [structured data test](code-entry.md#testing).

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
