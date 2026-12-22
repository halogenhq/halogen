---
title: Layout components
description: Arrange fields by available width and place explanatory content alongside inputs.
type: reference
related:
  - forms/sections
  - forms/field-basics
  - forms/expressions
---

Choose a grid for aligned fields, a flexible row for a sidebar or a [section](sections.md) for a named group.

## Compose a form [#compose]

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-1]{meta='title="src/admin/resources/products.rs" preview="A product form with Details, Pricing & inventory and Media sections, and Status and Organization sections showing Active, Featured on and the Headphones category."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Contents | `components`, `schema` | `form.New`, `Schema` | Put components in the form or inside a layout. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | Choose a count or change it with container width. |
| Labels | `inline_label` | `InlineLabel` | Place labels beside inputs when space permits. |
| Width | `max_width` | `MaxWidth` | Limit the form's width. |
| Navigation | `table_of_contents` | `TableOfContents` | Link to sections above the form. |
| Visibility | `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | `HiddenOn`, `VisibleWhen`, `HiddenWhen`, `VisibleFor` | Select by operation, expression or policy. |
| Infolist visibility | `visible_with` | `VisibleFunc` | Test the record before showing a layout on View. |

For component placement, see [Field basics](field-basics.md) and [Setter grammar](setters.md).

<details>
<summary>Responsive columns, tabs, labels, width and navigation</summary>

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-2]{meta='title="src/admin/resources/orders.rs" preview="Number 10263, Total $378.00 and Shipping country United States share three columns above full-width Notes."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-3]{meta='title="src/admin/resources/customers.rs" preview="A grid of Ethan Carter’s Name, Email, Phone and Country inputs, four side by side in one row."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-4]{meta='title="src/admin/resources/orders.rs" preview="Order and Shipping tabs with cart and truck icons, the Order tab open on the number #10263 and the customer Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels set to the left of their inputs, holding Ethan Carter’s email and phone."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-6]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-6]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-7]{meta='title="src/admin/resources/products.rs" preview="A product form headed by links to its Details and Inventory sections, above the name and the SKU AUD-1001 in those sections."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-7]{meta='title="admin/products.go"'}

</details>

## Grid and Flex [#grid-and-flex]

`Grid` gives its children a separate set of columns.

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-1]{meta='title="src/admin/resources/products.rs" preview="A product’s form with its name, slug and category, and a Pricing & inventory section that lays its price, SKU and stock out in three columns."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Grid | `Grid::new` | `NewGrid` | Align fields within a parent cell. |
| Row | `Flex::new`, `from` | `NewFlex`, `From` | Place children side by side from a chosen container size. |
| Sidebar | `without_grow` | `WithoutGrow` | Keep a section or group at its own width while siblings expand. |

### Container sizes

Measure the space available to the component. A form in a modal can use fewer columns than the same form on a full page. Set a base value first, then override it at larger sizes.

<details>
<summary>Span parent columns and switch to a row</summary>

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-2]{meta='preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-2]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-3]{meta='preview="A customer form with Name across the full row and Email and Phone side by side below it, for Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/customers.go#forms/layout/grid-and-flex-3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-4]{meta='preview="A product form with a Details section of name and slug, a Status section with Featured on and an Organization section showing the Headphones category."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-4]{meta='title="admin/products.go"'}

</details>

## FusedGroup [#fused-group]

`FusedGroup` joins inputs under one visible label. Each retains its accessible name and validation. The controls stack when they can't fit together.

::include[../../rust/examples/shop/docs/layouts/src/layout/fused_group.rs#forms/layout/fused-group-1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with two addresses, Home and Office, each with its postal code and city fused into one control under one label."'}

::include[../../go/examples/shop/docs/forms/layout/fused-group/admin/customers.go#forms/layout/fused-group-1]{meta='title="admin/customers.go"'}

## Content components [#content]

Use a callout to explain the decision beside a field.

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-1]{meta='title="src/admin/resources/orders.rs" preview="An order form with a shipping-address warning for United States deliveries and a muted reminder that the total includes shipping."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/orders.go#forms/layout/content-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Callout | `Callout::new`, `description`, `status`, `icon`, `color` | `NewCallout`, `Description`, `Status`, `Icon`, `Color` | Set a heading, explanation and visual emphasis. |
| Actions | `control_actions`, `footer_actions` | `ControlActions`, `FooterActions` | Place actions beside the heading or below the text. |
| Empty state | `EmptyState::new`, `description`, `icon` | `NewEmptyState`, `Description`, `Icon` | Explain missing content. |
| Text | `prime::Text::new`, `color` | `NewText`, `Color` | Insert styled text. |
| Icon | `prime::Icon::new`, `label`, `color` | `NewIcon`, `Label`, `Color` | Give a meaningful icon an accessible label. |
| Image | `prime::Image::new`, `decorative`, `width`, `height` | `NewImage`, `NewDecorativeImage`, `Width`, `Height` | Supply alternate text or mark an image decorative and size it in pixels. |
| List | `prime::UnorderedList::new` | `NewUnorderedList` | Present several points together. |

<details>
<summary>Callout styling and actions</summary>

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-2]{meta='preview="A callout headed Check the shipping address."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-3]{meta='preview="A Gift order callout with a reminder to leave the price off the packing slip."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-4]{meta='preview="An amber warning callout headed Check the shipping address."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-5]{meta='preview="A Gift order callout with a gift icon before its heading."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-6]{meta='preview="A green Gift order callout."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-6]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-7]{meta='preview="A Gift order callout with a Copy number button below its heading."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-8]{meta='preview="A Gift order callout with a Copy number button at the end of the heading row."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-8]{meta='title="admin/orders.go"'}

</details>

<details>
<summary>Empty states, text, icons and lists</summary>

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-9]{meta='preview="An empty Addresses repeater with an Add to Addresses button above a No address yet panel with a map pin icon."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/customers.go#forms/layout/content-9]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-10]{meta='preview="A line of blue text saying refunds go back to the card the customer paid with."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-10]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-11]

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-12]{meta='preview="A bulleted list of two packing steps: check every item against the packing slip, then seal the parcel and print the label."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-12]{meta='title="admin/orders.go"'}

</details>
