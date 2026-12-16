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

The products resource's form opens on **Details**, where users choose a category and edit the description. **Pricing** groups price, SKU and stock. **Specifications** uses `KeyValue` for pairs of names and values.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/products.go#layouts/tabs/1]{meta='title="admin/products.go"'}

**Binds to:** nothing of its own. Each tab holds fields or entries over the model of the form or the infolist around it, here the same `models.Product` in all three.

**Checked at boot:** each component inside, as the form checks it anywhere. The error names the tab, such as `the "Pricing" tab`.

Changing tabs keeps unsaved values in the form. On a resource page, `?tab=pricing` opens **Pricing** directly. Use a [wizard](wizard.md) if moving forward requires validation.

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

See [Field basics](../forms/field-basics.md) for individual inputs and [Apply visibility to a group](compose.md#apply-visibility-to-a-group) for the restrictions that children inherit.

## Navigation and appearance

### Tabs [#tab]

Call `Tabs.Tab` once per group in display order. Tabs with no visible content drop out of the list.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.Tab).

### Vertical navigation [#vertical]

`Vertical` puts **Details** and **Pricing** beside their content at the medium viewport breakpoint. Narrow screens keep a horizontal strip users can scroll.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/2]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.Vertical).

### Initial selection [#active_tab]

`ActiveTab` counts positions starting at one. This product form opens on **Pricing** when the URL names no tab. A missing or inaccessible position falls back to the first visible tab.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/3]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.ActiveTab).

### Container [#without_container]

If a section already frames the product fields, use `WithoutContainer` to leave out the box around the tabs.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/4]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.WithoutContainer).

### Remembered selection [#persist_tab]

`PersistTab` remembers the user's choice in the browser. A link with an explicit `tab` query value takes precedence.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.PersistTab).

### Inline labels [#inline_label]

`InlineLabel` applies to both tabs. In **Details**, the name label moves beside the input once the field has 24rem.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/5]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.InlineLabel).

## Individual tabs

### Tab label [#tabnew]

Pass a distinct label to `NewTab`. Halogen splits its words and joins them in kebab case for the URL key. **Product details** becomes `product-details`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewTab).

### Tab content [#tabschema]

`Tab.Schema` appends the fields or entries. Switching to **Details** keeps any price the user entered in **Pricing**.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Schema).

### Tab columns [#tabcolumns]

`Tab.Columns` gives **Pricing** its own grid with one column per field by default, and `ResponsiveColumns` sets the count for each [container size](grid-and-flex.md#container-sizes). Tabs without a column count inherit the form's grid.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Columns).

### Tab icon [#tabicon]

`Tab.Icon` puts an icon before the label, such as `schema.IconTag` for **Pricing**. The label still names the tab for screen readers.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Icon).

### Badge [#tabbadge]

`Tab.Badge` adds text after the label. The product form marks **Details** as **Public** without changing its URL key.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/6]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.Badge).

### Badge color [#tabbadge_color]

The badge starts gray. Pass `schema.ColorSuccess` to `BadgeColor` for a green **Public** badge.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/forms.go#layouts/tabs/7]{meta='title="admin/products.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.BadgeColor).

### Relationship count [#tabbadge_count]

Give `BadgeCount` the same relationship pointer as the field inside the tab. On a **Tags** tab that holds `form.NewBelongsToManyCheckboxList(&p.Tags, "name")`, `BadgeCount(&p.Tags)` shows how many tags the product has. The badge follows the boxes as the user ticks or clears them, before any save.

A pointer to anything but a relationship's field stops the boot.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.BadgeCount).

## Restrictions

### Placement [#placement]

Place the entire group with `ColumnSpan`, `ColumnStart` and `ColumnOrder`. `ResponsiveColumnSpan` varies the span by container size, and `ColumnSpanFull` takes the whole row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tabs.ColumnSpan).

### Visibility [#visibility]

Apply an operation, expression or ability to `Tabs` or a single `Tab`. In this order form, `SeeTotals` allows admins alone, and `VisibleFor` runs it before showing **Totals**.

::include[../../../go/examples/shop/docs/layouts/tabs/admin/orders.go#layouts/tabs/9]{meta='title="admin/orders.go"'}

Staff see **Order** only. The server omits the denied total and prevents staff from writing it, so an order that they create takes the default.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Tab.VisibleFor).

## Testing

`TestAProductNeedsAName` submits an empty name as an admin. It addresses the product by slug and checks for a 422 response with an error on `name`.

::include[../../../go/examples/shop/docs/layouts/tabs/tests/products_test.go#layouts/tabs/10]{meta='title="tests/products_test.go"'}

In a browser, submit the form from **Pricing** with an empty name. Check that **Details** opens and the name field receives focus.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
