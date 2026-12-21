---
title: "Tabs"
description: Group fields or entries behind tabs with URL selection, badges, visibility and validation-error feedback.
type: reference
related:
  - layouts/wizard
  - layouts/section-and-fieldset
  - layouts/compose
  - tables/saved-views
prerequisites:
  - forms
filament: Tabs
---

Use `Tabs` to let users switch between groups of fields or entries in any order. A failed save opens a tab with errors and marks the error count on its label.

## Usage

`ProductResource::form` opens on **Details**, where users choose a category and edit the description. **Pricing** groups the price, the SKU and the stock. **Specifications** uses `KeyValue` for pairs of names and values.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form in three tabs, Details, Pricing and Specifications, open on Details with its name, slug, category and description."'}

**Binds to:** the model of the form or the infolist around it. Each tab here edits the same `Product`, whose name titles the record and fills the table's searchable column.

**Compiles only on:** children that are components of the form or the infolist around the tabs, over its model.

Changing tabs keeps the unsaved values in the form. On a resource page, `?tab=pricing` opens **Pricing** directly. Use a [wizard](wizard.md) when moving forward needs a validated step.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Tabs](#tab) | `tab` | `Tab` | Append a tab. |
| [Vertical navigation](#vertical) | `vertical` | None | Place labels beside content. |
| [Initial selection](#active_tab) | `active_tab` | One-based `usize` | Choose the fallback tab. |
| [Container](#without_container) | `without_container` | None | Omit the surrounding box. |
| [Remembered selection](#persist_tab) | `persist_tab` | None | Remember the open tab. |
| [Inline labels](#inline_label) | `inline_label` | None | Inherit side labels. |
| [Tab label](#tabnew) | `Tab::new` | Text | Name a tab and its key. |
| [Tab content](#tabschema) | `Tab::schema` | Components | Append child content. |
| [Tab columns](#tabcolumns) | `Tab::columns` | A count or `Responsive` counts | Choose a child grid. |
| [Tab icon](#tabicon) | `Tab::icon` | `Icon` | Identify the tab. |
| [Badge](#tabbadge) | `Tab::badge` | Text, or a catalog's key | Show a badge. |
| [Badge color](#tabbadge_color) | `Tab::badge_color` | `Color` | Color the badge. |
| [Relationship count](#tabbadge_count) | `Tab::badge_count` | Typed relation | Count selected items. |
| [Placement](#placement) | `column_span`, `column_span_full`, `column_start`, `column_order` | Fixed or responsive values | Place the tab group. |
| [Visibility](#visibility) | `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | Operation, expression or ability | Restrict tabs and fields. |

See [Field basics](../forms/field-basics.md) for each input's own options and [Section visibility](section-and-fieldset.md#visibility) for the restrictions that children inherit.

## Navigation and appearance

### Tabs [#tab]

Call `Tabs::tab` once per group, in display order. A tab with no visible content drops out of the list.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.tab).

### Vertical navigation [#vertical]

`Tabs::vertical` lists **Details** and **Pricing** beside their content from the window's medium breakpoint up. A narrower screen shows them in a horizontal strip that scrolls.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/2]

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.vertical).

### Initial selection [#active_tab]

`Tabs::active_tab` counts positions from one. This product form opens on **Pricing** when the URL names no tab. A position with no tab, or one that the user may not see, falls back to the first visible tab.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/3]{meta='preview="Details and Pricing tabs open on Pricing, with Price 249.00."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.active_tab).

### Container [#without_container]

When a section already frames the product's fields, `Tabs::without_container` leaves out the box around the tabs.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/4]{meta='preview="Details and Pricing tabs without a surrounding box, open on the Name input holding Aria Wireless Headphones."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.without_container).

### Remembered selection [#persist_tab]

`Tabs::persist_tab` has the browser remember the user's tab for their next visit. A link with a `tab` query value takes precedence.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.persist_tab).

### Inline labels [#inline_label]

`Tabs::inline_label` applies to the fields of every tab. In **Details**, the name's label moves beside the input once the field has 24rem.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/5]{meta='preview="Details and Pricing tabs with the Name label beside Aria Wireless Headphones."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.inline_label).

## Individual tabs

### Tab label [#tabnew]

Pass a distinct label to `Tab::new`. Its key in the URL is the label in kebab case, so **Product details** is `product-details`.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.new).

### Tab content [#tabschema]

`Tab::schema` appends the fields or entries. Switching to **Details** keeps a price that the user typed in **Pricing**.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.schema).

### Tab columns [#tabcolumns]

`Tab::columns` gives **Pricing** a grid of its own, where each field spans one column unless it sets `column_span`. A count fits as many columns as keep 14rem each, and `Responsive` sets the count by [container size](grid-and-flex.md#container-sizes). A tab without a count uses the form's grid.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.columns).

### Tab icon [#tabicon]

`Tab::icon` puts an icon before the label, such as `Icon::Tag` on **Pricing**. The label still names the tab for screen readers.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.icon).

### Badge [#tabbadge]

`Tab::badge` adds text after the label. The product form marks **Details** as **Public** without changing its key.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/6]{meta='preview="A Details tab with a Public badge above the product Name input."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge).

### Badge color [#tabbadge_color]

The badge is gray unless you set its color. `Tab::badge_color(Color::Success)` makes **Public** green.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/7]{meta='preview="A Details tab with a green Public badge above the product Name input."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_color).

### Relationship count [#tabbadge_count]

In a `Form<Order>`, give `Tab::badge_count` and `Repeater::has_many` the same `Order::items` relation. Each item's `Form<OrderItem>` holds a product, a quantity and a unit price.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/8]{meta='preview="An Items tab with a badge of 2 above the order’s two item forms."'}

The badge counts the items as the user adds or removes them, before any save. Changing one item's quantity leaves the count alone. Only a form's tab takes `badge_count`, over a relation of the form's model.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_count).

## Restrictions

### Placement [#placement]

Place the whole group with `column_span`, `column_start` and `column_order`, each a fixed value or a `Responsive` one. `column_span_full` takes the whole row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.column_span).

### Visibility [#visibility]

Apply an operation, an expression or an ability to `Tabs` or to one `Tab`. In this order form, `Tab::visible_for` checks `User::is_admin` before it shows **Totals**.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/9]

The staff see **Order** alone. The server leaves the denied total out of the page and never writes it from their input, so an order that they create takes the default.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.visible_for).

## Testing

`a_product_needs_a_name` submits an empty name as an admin. It addresses the product by its slug and expects a `422` with an error on `name`.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/tabs.rs#layouts/tabs/10]{meta='title="tests/products.rs"'}

In a browser, submit the form from **Pricing** with an empty name. Check that **Details** opens and that the name field takes the focus.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Wizard](wizard.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
