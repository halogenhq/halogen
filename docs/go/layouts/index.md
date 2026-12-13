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

Layout components arrange fields and entries without creating stored values. Use them to keep a long order form understandable inside a page, modal, filter or schema page.

## Choose the grouping

| Need | Component |
|---|---|
| Named card with description and optional actions | `form.NewSection` |
| Related fields with a legend | `form.NewFieldset` |
| Unframed grouping or visibility boundary | `form.NewGroup` |
| Columns that adapt to available space | `form.NewGrid` |
| Main content beside an aside | `form.NewFlex` |
| Several inputs sharing a visible label and box | `form.NewFusedGroup` |
| Parts opened in any order | `form.NewTabs` |
| Sequential validation and a final submit | `form.NewWizard` |
| Notices and display content among inputs | Content components, such as `form.NewCallout` |

Use the same fields inside a layout, over the probe's fields, that you would place directly in a form. Infolists reuse the layout components that accept entries, as `entries.New(form.NewSection("Order").Schema(...))` does; a wizard belongs to an editable form.

## Container boundaries

Column counts and spans respond to the containing form or card, including one inside a modal. They don't infer their space from the window. `schema.ContainerSize` and `schema.Responsive` give explicit thresholds; numeric column counts fit columns using the standard size steps.

The surrounding panel's content limit can reduce the width available to every layout. Set that limit in [Set content widths and navigation layout](../panels/layout.md), then arrange the content within it.

## Why it works this way

Filament's familiar Section, Grid and Tabs names describe the grouping. Halogen carries those groups as schema data and lets the renderer fit them to the actual container. The same form can therefore appear on a resource page or inside an action modal without a second declaration.

A visibility restriction also reaches the group's fields on the server. Collapsing a section or switching tabs only changes presentation; hidden or denied fields follow their own write restrictions.

## Guides

- [Compose sections, columns and tabs](compose.md)

## Reference

- [Grid, Flex and container sizes](grid-and-flex.md)
- [FusedGroup](fused-group.md)

## See also

- Explanation: [Forms](../forms/index.md)
- Reference: [Field basics](../forms/field-basics.md)
- Testing: [Test forms](../testing/forms.md)
