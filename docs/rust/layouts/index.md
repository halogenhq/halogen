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
| Named card with description and optional actions | `Section` |
| Related fields with a legend | `Fieldset` |
| Unframed grouping or visibility boundary | `Group` |
| Columns that adapt to available space | `Grid` |
| Main content beside an aside | `Flex` |
| Several inputs sharing a visible label and box | `FusedGroup` |
| Parts opened in any order | `Tabs` |
| Sequential validation and a final submit | `Wizard` |
| Notices and display content among inputs | Content components |

Use the same model-bound fields inside a layout that you would place directly in a form. Infolists can reuse the layout components that accept entries; a wizard belongs to an editable form.

## Container boundaries

Column counts and spans respond to the containing form or card, including one inside a modal. They don't infer their space from the window. `ContainerSize` and `Responsive` give explicit thresholds; numeric column counts fit columns using the standard size steps.

The surrounding panel's content limit can reduce the width available to every layout. Set that limit in [panel layout](../../panels/branding.md#layout), then arrange the content within it.

## Why it works this way

Filament's familiar Section, Grid and Tabs names describe the grouping. Halogen carries those groups as schema data and lets the renderer fit them to the actual container. The same form can therefore appear on a resource page or inside an action modal without a second declaration.

A visibility restriction also reaches the group's fields on the server. Collapsing a section or switching tabs only changes presentation; hidden or denied fields follow their own write restrictions.

## Guides

- [Compose sections, columns and tabs](compose.md)

## Reference

- [Section, Fieldset and Group](section-and-fieldset.md)
- [Grid, Flex and container sizes](grid-and-flex.md)
- [FusedGroup](fused-group.md)
- [Tabs](tabs.md)
- [Wizard](wizard.md)
- [Content components](content.md)


## See also

- Explanation: [Forms and typed input](../forms/index.md)
- Reference: [Field basics](../forms/field-basics.md)
- Testing: [Test forms](../testing/forms.md)
