---
title: Entries
description: Label an entry, link it, decide who sees it and arrange it beside the others.
---

## Introduction

An entry shows one value of a record under a label. Here, two [text entries](text-entry.md) show a product's name and price:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/1]{meta='title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones beside a price of $249.00."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/products.go#infolists/entry-basics/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Infolists/Entries/ProductResource.php#infolists/entry-basics/1]{meta='title="app/Admin/ProductResource.php"'}

The methods on this page work on every kind of entry, such as an [icon](icon-entry.md), an [image](image-entry.md) or a [repeatable entry](repeatable-entry.md).

If no built-in entry fits your value, you may draw it with a [component of your own](../customization/custom-components.md).

## Changing the label

By default, Halogen makes the label from the column's name. For example, `created_at` becomes "Created at". You may write your own using :rust[`label`]:go[`Label`]:php[`label`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/2]{meta='title="src/admin/resources/products.rs" preview="An entry labelled SKU showing AUD-1001."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/2]{meta='title="app/Admin/ProductResource.php"'}

You may also pass a key from your [language files](../panels/languages.md) to translate the label.

If the value speaks for itself, you may hide the label using :rust[`hidden_label`]:go[`HiddenLabel`]:php[`hiddenLabel`]. A screen reader still announces it:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/hidden-label]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones with no label above it."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/labels.go#infolists/entries/hidden-label]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/hidden-label]{meta='title="app/Admin/ProductResource.php"'}

### Placing the label beside the value

By default, the label sits above the value. You may put both on one line using :rust[`inline_label`]:go[`InlineLabel`]:php[`inlineLabel`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/inline-label]{meta='title="src/admin/resources/products.rs" preview="Price and Stock side by side, with $249.00 and 25 on the same line as their labels."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/labels.go#infolists/entries/inline-label]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/inline-label]{meta='title="app/Admin/ProductResource.php"'}

Inline labels all have the same width, so the values line up. On a narrow page, the label moves back above.

## Explaining a value

By default, an empty value shows a dash. If the gap means something, you may say so using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]. Here, the order is still waiting to ship:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/3]{meta='title="src/admin/resources/orders.rs" preview="Shipped at showing Not shipped yet in muted text."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/shipment.go#infolists/entry-basics/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/3]{meta='title="app/Admin/OrderResource.php"'}

To add a line of help below the value, use :rust[`helper_text`]:go[`HelperText`]:php[`helperText`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/helper-text]{meta='title="src/admin/resources/products.rs" preview="A stock of 25 with Reordered below 10 units underneath."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/labels.go#infolists/entries/helper-text]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/helper-text]{meta='title="app/Admin/ProductResource.php"'}

If only some people need the explanation, use :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`]. The text appears when someone hovers over the value or focuses it:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/tooltip]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/labels.go#infolists/entries/tooltip]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/tooltip]{meta='title="app/Admin/ProductResource.php"'}

If the explanation depends on the record, return it from :rust[`tooltip_with`]:go[`TooltipFunc`]:php[`tooltipUsing`]. Here, an order without a note has no tooltip:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/tooltip-of-record]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/labels.go#infolists/entries/tooltip-of-record]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/tooltip-of-record]{meta='title="app/Admin/OrderResource.php"'}

## Linking a value

You may turn a value into a link using :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`]. Your function receives the record and returns the address:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/7]{meta='title="src/admin/resources/customers.rs" preview="An email address, ethan.carter@example.com, shown as a link."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/customers.go#infolists/entry-basics/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/7]{meta='title="app/Admin/CustomerResource.php"'}

If a record has nowhere to link to, return :rust[`None`]:go[an empty string]:php[`null`].

The address may be a path in your application or start with `https`, `http`, `mailto` or `tel`. With any other scheme, the value appears without a link. A path inside the panel opens without reloading the page.

To open the link in another tab, add :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/new-tab]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/links.go#infolists/entries/new-tab]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/new-tab]{meta='title="app/Admin/ProductResource.php"'}

## Adding a button beside a value

You may offer a [record action](../actions/index.md) next to the value it changes. Pass the action's :rust[type]:go[type]:php[class] to :rust[`suffix_action`]:go[`SuffixAction`]:php[`suffixAction`]. Here, your team can ship an order right beside its status:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/13]{meta='title="src/admin/resources/orders.rs" preview="A View page for order 10316 with a truck button beside its amber Pending badge."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/status.go#infolists/entry-basics/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Infolists/OrderResource.php#infolists/entry-basics/13]{meta='title="app/Admin/OrderResource.php"'}

An action with an icon appears as an icon button, and one without appears as a link. It follows the same rules as an action at the top of the page. For example, if the action hides itself on this record, the button disappears.

:::warning
Add the action to the resource's :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] or :rust[`view_header_actions`]:go[`ViewHeaderActions`]:php[`viewHeaderActions`] as well. :rust[If you leave it out, the View page fails with a 500 error that names the action.]:go[If you leave it out, the panel fails to start and names the action.]:php[If you leave it out, the panel doesn't start and names the action.]
:::

If the button should open a page, create it with :rust[`UrlAction::new`]:go[`action.NewURLAction`]:php[`UrlAction::make`] and pass it to :rust[`suffix_url_action`]:go[`SuffixURLAction`]:php[`suffixAction`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/suffix-url-action]{meta='title="src/admin/resources/products.rs" preview="A View page with a button that opens another page beside the name Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/links.go#infolists/entries/suffix-url-action]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/suffix-url-action]{meta='title="app/Admin/ProductResource.php"'}

### Adding a button to a section

If an action concerns several entries, you may put it beside the heading of their [section](../forms/sections.md) using :rust[`header_actions`]:go[`HeaderActions`]:php[`headerActions`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/19]{meta='title="src/admin/resources/orders.rs" preview="A Shipping section with a Mark as shipped button beside its heading, above Not shipped yet beside Ships to France."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/shipping.go#infolists/entry-basics/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Infolists/Shipping/OrderResource.php#infolists/entry-basics/19]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Start the list of buttons with `InfolistActions::new`. Its `add` method takes one of the resource's record actions. To open a page from the heading, use `add_url`:
:::

:::go
`entries.HeaderAction` takes one of the resource's record actions. To open a page from the heading, use `entries.HeaderURLAction`:
:::

:::php
Pass the classes of the resource's record actions in an array. To open a page from the heading, add a `UrlAction`:
:::

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/header-url-action]{meta='title="src/admin/resources/orders.rs" preview="A Customer section with an Open customer button beside its heading, above Ships to France."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/links.go#infolists/entries/header-url-action]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/header-url-action]{meta='title="app/Admin/OrderResource.php"'}

## Arranging entries in columns

By default, an infolist has up to four columns, as many as keep `14rem` each: one on a phone, two from `28rem`, three from `42rem` and four from `56rem`. A short value, such as a text, an icon, an image or a progress bar, takes one column.

These take the full row, because they may be long:

- [rich text, a list or clamped text](text-entry.md)
- [code and key-value pairs](code-and-key-value-entries.md)
- [repeated records](repeatable-entry.md)
- a [section](../forms/sections.md)

You may set the number of columns using :rust[`columns`]:go[`Columns`]:php[`columns`]. Here, three short values share a row:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/16]{meta='title="src/admin/resources/products.rs" preview="Name, SKU and Stock side by side in three columns."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/16]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/16]{meta='title="app/Admin/ProductResource.php"'}

To let an entry take several columns, use :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`]. In this example, the name takes two and leaves one for the price:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/4]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones across two columns with its price in the third."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/4]{meta='title="app/Admin/ProductResource.php"'}

Inside a [grid, a group or a fieldset](../forms/layout.md), every entry takes one column by default. You may give it the whole row using :rust[`column_span_full`]:go[`ColumnSpanFull`]:php[`columnSpanFull`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/column-span-full]{meta='title="src/admin/resources/orders.rs" preview="Number and Total side by side above Notes across the full width."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entries/column-span-full]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/column-span-full]{meta='title="app/Admin/OrderResource.php"'}

### Changing the layout with the width

You may choose different numbers for narrow and wide containers. :rust[Pass a responsive value to `columns` and `column_span`.]:go[Use `ResponsiveColumns` and `ResponsiveColumnSpan`.]:php[Pass an array of widths to `columns` and `columnSpan`.] Here, the entries stack until the container is 32rem wide:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/responsive]{meta='title="src/admin/resources/products.rs" preview="The name across two columns beside the price, and one above the other in a narrow container."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entries/responsive]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/responsive]{meta='title="app/Admin/ProductResource.php"'}

### Choosing a starting column and order

You may leave a gap before an entry using :rust[`column_start`]:go[`ColumnStart`]:php[`columnStart`], which counts the columns from one. This example leaves the first column empty:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/5]{meta='title="src/admin/resources/products.rs" preview="Name in the second column and SKU in the third, with a gap before them."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/5]{meta='title="app/Admin/ProductResource.php"'}

To move an entry on screen without moving its code, use :rust[`column_order`]:go[`ColumnOrder`]:php[`columnOrder`]. Negative numbers come before the entries without an order, and positive numbers come after them:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/6]{meta='title="src/admin/resources/products.rs" preview="Name appears before SKU, which the code lists first."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/6]{meta='title="app/Admin/ProductResource.php"'}

Both methods take a responsive value too.

### Aligning a value

By default, a value starts at the same edge as its label. You may move it to the center or the end of its column using :rust[`alignment`]:go[`Alignment`]:php[`alignment`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/alignment]{meta='title="src/admin/resources/orders.rs" preview="A total of $378.00 at the right edge below its label at the left."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entries/alignment]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/alignment]{meta='title="app/Admin/OrderResource.php"'}

## Deciding who sees a value

Some values are only for part of your team. For example, only admins may know what the shop pays its supplier. You may write that rule as an [ability](../users/authorization.md) on the product's policy:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/9]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#infolists/entry-basics/9]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/app/Policies/ProductPolicy.php#infolists/entry-basics/9]{meta='title="app/Policies/ProductPolicy.php"'}

Then pass the ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. It must be an ability that takes only the user, without a record:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/cost.go#infolists/entry-basics/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/10]{meta='title="app/Admin/ProductResource.php"'}

The server checks the ability before it sends the page. A user without it receives neither the entry nor its value.

### Checking the record

If the answer depends on the record, use :rust[`visible_with`]:go[`VisibleFunc`]:php[`visibleUsing`]. Here, the entry only appears once the order has shipped:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entry-basics/12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/12]{meta='title="app/Admin/OrderResource.php"'}

The function runs on the server, so a hidden value never reaches the browser. The [HTTP API](../ai-and-api/http-api.md) leaves the value out of the record too.

:::warning
Tables and exports don't run this function. To keep a value from a user there as well, use :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].
:::

:::rust
Halogen leaves out the related records that the user may not see, such as those outside the related resource's `query`. Read a relationship using `try_loaded` in your function. The page fails if you read a record that isn't there.
:::

:::go
Halogen leaves out the related records that the user may not see, such as those outside the related resource's `Scope`. Expect a nil or empty relationship in your function. The page fails if you read a record that isn't there.
:::

:::php
Halogen leaves out the related records that the user may not see, such as those outside the related resource's `query`. Expect `null` or an empty relationship in your function, as in `$order->customer?->name`. The page fails if you read a record that isn't there.
:::

### Hiding a whole section

You may use both methods on a section or another layout. If either check fails, the server leaves out everything inside. Here, the margin gives away the cost, so one section protects them both:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/18]{meta='title="src/admin/resources/products.rs" preview="A Purchasing section with a cost of $118.50 and a margin of $130.50."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/purchasing.go#infolists/entry-basics/18]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/18]{meta='title="app/Admin/ProductResource.php"'}

## Loading a section later

A long page may hold values that few people read. You may load them only when someone scrolls to their section, using :rust[`lazy`]:go[`Lazy`]:php[`lazy`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/17]{meta='title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones above a Search engines section with gray bars in place of its entries."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/search_engines.go#infolists/entry-basics/17]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entry-basics/17]{meta='title="app/Admin/ProductResource.php"'}

While the entries load, the section shows gray bars in their place. If a lazy section holds another one, each loads by itself.:php[ If you translate the heading with `__()`, name the section yourself, as in `key('search-engines')`.]

## Using an entry in a form

You may put an entry between the fields of a [form](../forms/index.md). The form shows it, but doesn't validate or save it. Here, your team sees when the order was placed while they edit its number:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/21]{meta='title="src/admin/resources/orders.rs" preview="An edit page with an order number of 10263 above Placed, Nov 14, 2026, 9:30 AM."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/number_form.go#infolists/entry-basics/21]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Infolists/Placed/OrderResource.php#infolists/entry-basics/21]{meta='title="app/Admin/OrderResource.php"'}

The create page has no record to read, so an entry shows its placeholder there. That's why the example leaves the entry out of that page using :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`].

If it's shorter to say where the entry belongs, use :rust[`visible_on`]:go[`VisibleOn`]:php[`visibleOn`]:

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entries/visible-on]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entries/visible-on]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/infolists/entries.php#infolists/entries/visible-on]{meta='title="app/Admin/OrderResource.php"'}

:rust[Call either method once for each page.]:go[You may pass several pages to either method.]:php[You may pass several pages to either method.]

If you calculate the value, give the entry a name that no field of the form uses.

A form only takes an entry that shows the record's own value:

:::rust
- a [text entry](text-entry.md) with a stored or calculated value
- an [icon entry](icon-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

The compiler rejects images, files, sparklines, repeatable entries, related records and loaded values in a form. An entry with a suffix action, `icon_with`, `visible_for` or `visible_with` needs an infolist too. If a form holds one of those, the panel fails to start.
:::

:::go
- a [text entry](text-entry.md) with a stored or calculated value, or with the value of a [plugin](text-entry.md#loading-a-value-from-another-service)
- an [icon entry](icon-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

Images, files, sparklines, repeatable entries, related records and loaded values need an infolist. So does an entry with a suffix action, `IconFunc`, `VisibleFor` or `VisibleFunc`. If a form holds one of these, the panel fails to start.
:::

:::php
- a [text entry](text-entry.md) with a stored or calculated value
- an [icon](icon-entry.md), [image](image-entry.md) or [file entry](file-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

Related records, counts, sums and trends need an infolist. So does an entry with a suffix action, `iconUsing` or `visibleUsing`. If a form holds one of these, the panel doesn't start.
:::

To hide an entry of a form from some users, call :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] on the section around it.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Label | `label`, `hidden_label`, `inline_label` | `Label`, `HiddenLabel`, `InlineLabel` | `label`, `hiddenLabel`, `inlineLabel` | Change, hide or move the label. |
| Empty value | `placeholder` | `Placeholder` | `placeholder` | Say what a missing value means. |
| Help | `helper_text`, `tooltip`, `tooltip_with` | `HelperText`, `Tooltip`, `TooltipFunc` | `helperText`, `tooltip`, `tooltipUsing` | Explain the value below it or on hover and focus. |
| Alignment | `alignment` | `Alignment` | `alignment` | Place the value at the start, center or end. |
| Link | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | `urlUsing`, `openUrlInNewTab` | Link the value and open another tab. |
| Button | `suffix_action`, `suffix_url_action` | `SuffixAction`, `SuffixURLAction` | `suffixAction` | Offer an action or a page after the value. |
| Section buttons | `header_actions`, `InfolistActions::new`, `InfolistActions::add`, `InfolistActions::add_url` | `HeaderActions`, `HeaderAction`, `HeaderURLAction` | `headerActions` | Put buttons beside a section's heading. |
| Columns | `columns` on the infolist | `Columns`, `ResponsiveColumns` | `columns` on the infolist | Set the number of columns. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | `columnSpan`, `columnSpanFull` | Take several columns or the full row. |
| Position | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | `columnStart`, `columnOrder` | Set a starting column or the order on screen. |
| Access | `visible_for` | `VisibleFor` | `visibleFor` | Require an ability to receive the value. |
| Record | `visible_with` | `VisibleFunc` | `visibleUsing` | Check the record before sending the value. |
| Pages | `hidden_on`, `visible_on` | `HiddenOn`, `VisibleOn` | `hiddenOn`, `visibleOn` | Leave the entry out of a form's page or keep it to one. |
| Loading | `lazy` on a section | `Lazy` on a section | `lazy` on a section | Load the values when the section comes into view. |
