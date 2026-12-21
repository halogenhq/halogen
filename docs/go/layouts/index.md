---
title: "Layout components"
description: Choose layout components to group, arrange and reveal fields or entries within their available container width.
type: explanation
related:
  - layouts/compose
  - layouts/section-and-fieldset
  - layouts/grid-and-flex
  - testing/forms
prerequisites:
  - forms
---

Layout components arrange fields and entries without creating stored values. Use them to keep a long order form readable on a page, in a modal, in a filter form or on a schema page.

## Choose the grouping

| Need | Component |
|---|---|
| Named card with description and optional actions | `form.NewSection` |
| Related fields with a legend | `form.NewFieldset` |
| Unframed grouping or visibility boundary | `form.NewGroup` |
| Columns that adapt to available space | `form.NewGrid` |
| Main content beside an aside | `form.NewFlex` |
| Several inputs sharing a visible label and box | `form.NewFusedGroup` |
| Parts opened in any order | [`form.NewTabs`](tabs.md) |
| Sequential validation and a final submit | [`form.NewWizard`](wizard.md) |
| Notices and display content among inputs | [Content components](content.md), such as `form.NewCallout` |

A layout holds the same fields, over the probe's fields, that you would place directly in a form. An infolist reuses the layouts that accept entries, as `entries.New(form.NewSection("Order").Schema(...))` does. A wizard belongs to an editable form.

## Container boundaries

Column counts and spans respond to the containing form or card, including one inside a modal. They don't infer their space from the window. `schema.ContainerSize` and `schema.Responsive` give explicit thresholds, and a numeric column count fits its columns to the standard size steps.

The panel's content limit caps the width available to every layout. Set that limit in [Set content widths and navigation layout](../../panels/branding.md#layout), then arrange the content within it.

## Why it works this way

Filament's Section, Grid and Tabs names describe the grouping. Halogen carries those groups as schema data and lets the renderer fit them to the actual container. The same form shows on a resource page or inside an action modal without a second declaration.

A visibility restriction on a layout reaches its fields on the server. Collapsing a section or switching tabs changes the presentation alone, and a hidden or denied field follows its own write restrictions.

## Guides

- [Compose sections, columns and tabs](compose.md)

## Reference

- [Grid, Flex and container sizes](grid-and-flex.md)
- [FusedGroup](fused-group.md)
- [Tabs](tabs.md)
- [Wizard](wizard.md)
- [Content components](content.md)

## See also

- Explanation: [Forms](../forms/index.md)
- Reference: [Field basics](../forms/field-basics.md)
- Testing: [Test forms](../testing/forms.md)
