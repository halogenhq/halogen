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

The products resource's form opens on **Details**, where users choose a category and edit the description. **Pricing** groups the price, the SKU and the stock. **Specifications** uses `KeyValue` for pairs of names and values.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/products.go#layouts/tabs/1]{meta='title="admin/products.go"'}

**Binds to:** nothing of its own. Each tab holds fields or entries over the model of the form or the infolist around it, here the same `models.Product` in all three.

**Checked at boot:** each component inside, as the form checks it anywhere. The error names the tab, such as `the "Pricing" tab`.

Changing tabs keeps the unsaved values in the form. On a resource page, `?tab=pricing` opens **Pricing** directly. Use a [wizard](wizard.md) when moving forward needs a validated step.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Tabs](#tab) | `Tab` | `*form.Tab` | Append a tab. |
| [Vertical navigation](#vertical) | `Vertical` | None | Place labels beside content. |
| [Initial selection](#active_tab) | `ActiveTab` | One-based `int` | Choose the fallback tab. |
| [Container](#without_container) | `WithoutContainer` | None | Omit the surrounding box. |
| [Remembered selection](#persist_tab) | `PersistTab` | None | Remember the open tab. |
| [Inline labels](#inline_label) | `InlineLabel` | None | Inherit side labels. |
| [Tab label](#tabnew) | `NewTab` | `string` | Name a tab and its key. |
| [Tab content](#tabschema) | `Tab.Schema` | `...form.Component` | Append child content. |
| [Tab columns](#tabcolumns) | `Tab.Columns`, `Tab.ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Choose a child grid. |
| [Tab icon](#tabicon) | `Tab.Icon` | `schema.Icon` | Identify the tab. |
| [Badge](#tabbadge) | `Tab.Badge` | Text, or a catalog's label | Show a badge. |
| [Badge color](#tabbadge_color) | `Tab.BadgeColor` | `schema.Color` | Color the badge. |
| [Relationship count](#tabbadge_count) | `Tab.BadgeCount` | Pointer to a relationship's field | Count selected items. |
| [Placement](#placement) | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `int` or responsive values | Place the tab group. |
| [Visibility](#visibility) | `HiddenOn`, `VisibleWhen`, `HiddenWhen`, `VisibleFor` | Operation, expression or ability | Restrict tabs and fields. |

See [Field basics](../forms/field-basics.md) for each input's own options and [Apply visibility to a group](compose.md#apply-visibility-to-a-group) for the restrictions that children inherit.

## Navigation and appearance

### Tabs [#tab]

Call `Tabs.Tab` once per group, in display order. A tab with no visible content drops out of the list.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.Tab).

### Vertical navigation [#vertical]

`Vertical` lists **Details** and **Pricing** beside their content from the window's medium breakpoint up. A narrower screen shows them in a horizontal strip that scrolls.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/2]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.Vertical).

### Initial selection [#active_tab]

`ActiveTab` counts positions from one. This product form opens on **Pricing** when the URL names no tab. A position with no tab, or one that the user may not see, falls back to the first visible tab.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/3]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.ActiveTab).

### Container [#without_container]

When a section already frames the product's fields, `WithoutContainer` leaves out the box around the tabs.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/4]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.WithoutContainer).

### Remembered selection [#persist_tab]

`PersistTab` has the browser remember the user's tab for their next visit. A link with a `tab` query value takes precedence.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.PersistTab).

### Inline labels [#inline_label]

`InlineLabel` applies to the fields of every tab. In **Details**, the name's label moves beside the input once the field has 24rem.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/5]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.InlineLabel).

## Individual tabs

### Tab label [#tabnew]

Pass a distinct label to `NewTab`. Its key in the URL is the label's slug, so **Product details** is `product-details`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewTab).

### Tab content [#tabschema]

`Tab.Schema` appends the fields or entries. Switching to **Details** keeps a price that the user typed in **Pricing**.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Schema).

### Tab columns [#tabcolumns]

`Tab.Columns` gives **Pricing** a grid of its own, where each field spans one column unless it sets `ColumnSpan`. `ResponsiveColumns` sets the count by [container size](grid-and-flex.md#container-sizes). A tab without a count uses the form's grid.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Columns).

### Tab icon [#tabicon]

`Tab.Icon` puts an icon before the label, such as `schema.IconTag` on **Pricing**. The label still names the tab for screen readers.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Icon).

### Badge [#tabbadge]

`Tab.Badge` adds text after the label, in words or with a catalog's label. The product form marks **Details** as **Public** without changing its key.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/6]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Badge).

### Badge color [#tabbadge_color]

The badge is gray unless you set its color. `BadgeColor(schema.ColorSuccess)` makes **Public** green.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/7]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.BadgeColor).

### Relationship count [#tabbadge_count]

Give `BadgeCount` the same relationship pointer as the field inside the tab. On an order's **Items** tab, `BadgeCount(&o.Items)` and `form.NewHasManyRepeater(&o.Items)` share the relationship, and each item's form holds a product, a quantity and a unit price.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/items.go#layouts/tabs/8]{meta='title="admin/orders.go"'}

The badge counts the items as the user adds or removes them, before any save. Changing one item's quantity leaves the count alone. Over a `form.NewBelongsToManyCheckboxList`, it follows the boxes as the user ticks or clears them.

A pointer to anything but a relationship's field fails the boot, with an error that names the tab's badge count.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.BadgeCount).

## Restrictions

### Placement [#placement]

Place the whole group with `ColumnSpan`, `ColumnStart` and `ColumnOrder`. `ResponsiveColumnSpan` sets the span by container size, and `ColumnSpanFull` takes the whole row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.ColumnSpan).

### Visibility [#visibility]

Apply an operation, an expression or an ability to `Tabs` or to one `Tab`. In this order form, `SeeTotals` allows the admins alone, and `VisibleFor` runs it before it shows **Totals**.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/orders.go#layouts/tabs/9]{meta='title="admin/orders.go"'}

The staff see **Order** alone. The server leaves the denied total out of the page and never writes it from their input, so an order that they create takes the default.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.VisibleFor).

## Testing

`TestAProductNeedsAName` submits an empty name as an admin. It addresses the product by its slug and expects a `422` with an error on `name`.

::include[../../../go/examples/shop/docs/layouts/tabs/tests/products_test.go#layouts/tabs/10]{meta='title="tests/products_test.go"'}

In a browser, submit the form from **Pricing** with an empty name. Check that **Details** opens and that the name field takes the focus.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Wizard](wizard.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
