---
title: Entry basics
description: Label and arrange entries, restrict access to their values and offer actions on a record.
type: reference
related:
  - infolists
  - infolists/text-entry
  - forms/sections
  - actions/placing-actions
  - test-and-deploy/test-resources
prerequisites:
  - resources
filament: Entry
---

Every entry can explain a value, control who receives it and offer an action beside it.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/1]{meta='title="src/admin/resources/products.rs" preview="The headphones have a store link, a price of $249.00, a cost of $118.50 with a hint and stock of 25."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/products.go#infolists/entry-basics/1]{meta='title="admin/products.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Label | `label` | `Label` | Replaces the name in words with text or a catalog key. |
| Label position | `hidden_label`, `inline_label` | `HiddenLabel`, `InlineLabel` | Keeps the label for screen readers alone or places it beside the value. |
| Empty value | `placeholder` | `Placeholder` | Explains a missing value. |
| Hints | `helper_text`, `tooltip` | `HelperText`, `Tooltip` | Shows text below the value or on hover and focus. |
| Alignment | `alignment` | `Alignment` | Aligns the value horizontally. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | Spans several columns or the full row. |
| Position | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | Sets the starting column or visual order. Negative orders come first. |
| Link | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | Links the value by record, optionally in another tab. |
| Operations | `hidden_on`, `visible_on` | `HiddenOn`, `VisibleOn` | Excludes or allows only the chosen operations. |
| User | `visible_for` | `VisibleFor` | Requires a policy ability without a record. |
| Record | `visible_with` | `VisibleFunc` | Tests the record before sending the value. |
| Button | `suffix_action`, `suffix_url_action` | `SuffixAction`, `SuffixURLAction` | Offers a record action or URL action after the value. |

## Explain missing values

An empty shipment date can mean the order hasn’t shipped. Say so in the placeholder.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/2]{meta='title="src/admin/resources/products.rs" preview="An entry labelled SKU showing the headphones’ stock-keeping unit, AUD-1001."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/2]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/shipment.go#infolists/entry-basics/3]{meta='title="admin/orders.go"'}

## Arrange the grid

The infolist starts with two columns from a medium container. Set :rust[`columns`]:go[`Columns` or `ResponsiveColumns`] on the infolist, then place individual entries. Use responsive values to vary their width, start or order by container size.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/16]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones, SKU AUD-1001 and Stock 25 occupy a three-column grid."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/16]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/4]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones spans two columns beside Price $249.00 in a three-column grid."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/5]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones starts in column two, with SKU AUD-1001 in column three."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/6]{meta='title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones appears before SKU AUD-1001."'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/product_grid.go#infolists/entry-basics/6]{meta='title="admin/products.go"'}

## Restrict a group of values

Use a policy to protect cost. Use a record check to omit a shipment date until the order ships.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/9]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#infolists/entry-basics/9]{meta='title="policies/policies.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/cost.go#infolists/entry-basics/10]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entry-basics/12]{meta='title="admin/orders.go"'}

Protect a calculated margin alongside cost. If either check on the section fails, the server omits both values.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/18]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/purchasing.go#infolists/entry-basics/18]{meta='title="admin/products.go"'}

## Defer a section

:rust[`Section::lazy`]:go[`Section.Lazy`] requests the values when the section comes into view. Nested lazy sections load independently.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/17]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/search_engines.go#infolists/entry-basics/17]{meta='title="admin/products.go"'}

## Offer a link or action

Use a relative URL or the `https`, `http`, `mailto` or `tel` scheme. An unsupported scheme leaves the value unlinked.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/7]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/customers.go#infolists/entry-basics/7]{meta='title="admin/customers.go"'}

Register a record action among the resource’s :rust[`record_actions` or `view_header_actions`. A missing registration fails the View request with HTTP 500.]:go[`RecordActions` or `ViewHeaderActions`. A missing registration stops the panel at boot.]

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/status.go#infolists/entry-basics/13]{meta='title="admin/orders.go"'}

For a whole section, use :rust[`header_actions` with `InfolistActions::add` or `add_url`]:go[`HeaderActions` with `entries.HeaderAction` or `entries.HeaderURLAction`].

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/shipping.go#infolists/entry-basics/19]{meta='title="admin/orders.go"'}

## Entries in forms

A form skips entries during validation and saving. Give each a name distinct from the fields. Create has no record, so hide values that only exist after saving.

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/8]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/orders.go#infolists/entry-basics/8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/infolists/src/entry_basics.rs#infolists/entry-basics/21]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/infolists/entry-basics/admin/number_form.go#infolists/entry-basics/21]{meta='title="admin/orders.go"'}

Use an infolist for images, repeatable entries, relationships, aggregates, external loaders, entry-level access checks and suffix actions.
