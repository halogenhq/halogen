---
title: "Tabs"
description: Group fields or entries behind tabs with URL selection, badges, visibility and validation-error feedback.
type: reference
related:
  - layouts/wizard
  - layouts/section-and-fieldset
  - layouts/compose
  - tables/tabs
prerequisites:
  - forms
filament: Tabs
---

Use `Tabs` to let users switch between groups of fields or entries in any order. A failed save opens a tab with errors and marks the error count on its label.

## Usage

`ProductResource::form` opens on **Details**, where users choose a category and edit the description. **Pricing** groups price, SKU and stock. **Specifications** uses `KeyValue` for pairs of names and values.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form in three tabs, Details, Pricing and Specifications, open on Details with its name, slug, category and description."'}

**Binds to:** The enclosing form or infolist's model. Each tab here edits the same `Product`. Its name identifies the record and supplies the searchable table column.

**Compiles only on:** Children that match the enclosing form or infolist component trait and model.

Changing tabs keeps unsaved values in the form. On a resource page, `?tab=pricing` opens **Pricing** directly. Use a [wizard](wizard.md) if moving forward requires validation.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Tabs](#tab) | `tab` | `Tab` | Append a tab. |
| [Vertical navigation](#vertical) | `vertical` | Flag | Place labels beside content. |
| [Initial selection](#active_tab) | `active_tab` | One-based `usize` | Choose the fallback tab. |
| [Container](#without_container) | `without_container` | Flag | Omit the surrounding box. |
| [Remembered selection](#persist_tab) | `persist_tab` | Flag | Remember the open tab. |
| [Inline labels](#inline_label) | `inline_label` | Flag | Inherit side labels. |
| [Tab label](#tabnew) | `Tab::new` | Text | Name a tab and its key. |
| [Tab content](#tabschema) | `Tab::schema` | Components | Append child content. |
| [Tab columns](#tabcolumns) | `Tab::columns` | Columns | Choose a child grid. |
| [Tab icon](#tabicon) | `Tab::icon` | `Icon` | Identify the tab. |
| [Badge](#tabbadge) | `Tab::badge` | Text | Show a badge. |
| [Badge color](#tabbadge_color) | `Tab::badge_color` | `Color` | Color the badge. |
| [Relationship count](#tabbadge_count) | `Tab::badge_count` | Typed relation | Count selected items. |
| [Placement](#placement) | `column_span / column_span_full / column_start / column_order` | Responsive values | Place the tab group. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Restrict tabs and fields. |

See [Field basics](../forms/field-basics.md) for individual inputs and [Section visibility](section-and-fieldset.md#visibility) for inherited restrictions.

## Navigation and appearance

### Tabs [#tab]

Call `Tabs::tab` once per group in display order. Tabs with no visible content drop out of the list.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.tab).

### Vertical navigation [#vertical]

`Tabs::vertical` puts **Details** and **Pricing** beside their content at the medium viewport breakpoint. Narrow screens keep a horizontal strip users can scroll.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/2]

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.vertical).

### Initial selection [#active_tab]

`Tabs::active_tab` counts positions starting at one. This product form opens on **Pricing** when the URL names no tab. A missing or inaccessible position falls back to the first visible tab.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/3]{meta='preview="Details and Pricing tabs open on Pricing, with Price 249.00."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.active_tab).

### Container [#without_container]

If a section already frames the product fields, use `Tabs::without_container` to leave out the box around the tabs.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/4]{meta='preview="Details and Pricing tabs without a surrounding box, open on the Name input holding Aria Wireless Headphones."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.without_container).

### Remembered selection [#persist_tab]

`Tabs::persist_tab` remembers the user's choice in the browser. A link with an explicit `tab` query value takes precedence.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.persist_tab).

### Inline labels [#inline_label]

`Tabs::inline_label` applies to both tabs. In **Details**, the name label moves beside the input once the field has 24rem.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/5]{meta='preview="Details and Pricing tabs with the Name label beside Aria Wireless Headphones."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.inline_label).

## Individual tabs

### Tab label [#tabnew]

Pass a distinct label to `Tab::new`. Halogen splits its words and joins them in kebab case for the URL key. **Product details** becomes `product-details`.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.new).

### Tab content [#tabschema]

`Tab::schema` appends the fields or entries. Switching to **Details** keeps any price the user entered in **Pricing**.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.schema).

### Tab columns [#tabcolumns]

`Tab::columns` gives **Pricing** its own grid with one column per field by default. Tabs without a column count inherit the form's grid.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.columns).

### Tab icon [#tabicon]

`Tab::icon` puts an icon before the label, such as `Icon::Tag` for **Pricing**. The label still names the tab for screen readers.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.icon).

### Badge [#tabbadge]

`Tab::badge` adds text after the label. The product form marks **Details** as **Public** without changing its URL key.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/6]{meta='preview="A Details tab with a Public badge above the product Name input."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge).

### Badge color [#tabbadge_color]

The badge starts gray. Pass `Color::Success` to `Tab::badge_color` for a green **Public** badge.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/7]{meta='preview="A Details tab with a green Public badge above the product Name input."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_color).

### Relationship count [#tabbadge_count]

In a `Form<Order>`, give `Tab::badge_count` and `Repeater::has_many` the same `Order::items` relation. Each `Form<OrderItem>` holds a product, quantity and unit price.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/8]{meta='preview="An Items tab with a badge of 2 above the order’s two item forms."'}

The badge counts rows as the user adds or removes them. Changing the quantity in one row leaves the count alone.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_count).

## Restrictions

### Placement [#placement]

Place the entire group with `column_span`, `column_start` and `column_order`. Pass responsive values to vary the layout or use `column_span_full` for the whole row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.column_span).

### Visibility [#visibility]

Apply an operation, expression or ability to `Tabs` or a single `Tab`. In this order form, `Tab::visible_for` checks `User::is_admin` before showing **Totals**.

::include[../../../rust/examples/shop/docs/layouts/src/tabs.rs#layouts/tabs/9]

Staff see **Order** only. The server omits the denied total and prevents staff from writing it, so an order that they create takes the default.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.visible_for).

## Testing

`a_product_needs_a_name` submits an empty name as an admin. It addresses the product by slug and checks for a 422 response with an error on `name`.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/tabs.rs#layouts/tabs/10]{meta='title="tests/products.rs"'}

In a browser, submit the form from **Pricing** with an empty name. Check that **Details** opens and the name field receives focus.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
