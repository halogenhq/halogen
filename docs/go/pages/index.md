---
title: "Pages"
description: Choose schema pages, custom pages, dashboards or record pages for work outside a resource's standard workflow.
type: explanation
related:
  - pages/schema-pages
  - pages/custom-pages
  - widgets/dashboards
  - resources/record-pages
  - testing/pages-and-widgets
prerequisites:
  - panels
  - concepts/schema-and-renderers
---

Pages give store staff a screen shaped around their task. Choose the kind by who owns its data and how its content is drawn.

## Choose the page kind

| Kind | Use it for | Data and rendering |
|---|---|---|
| Schema page | Store settings, a low-stock report | `halogen.NewPage` mounts and submits typed input; the renderer draws fields, entries, tables and widgets |
| Custom page | A scanning station | `halogen.NewCustomPage` returns typed props and runs typed handlers; your component draws the content |
| Dashboard | Revenue and fulfillment summaries | `NewDashboard` places widgets under shared dashboard filters |
| Record page | Additional work on one order | The resource loads and authorizes the record before the page runs |

The List, Create, Edit and View pages stay part of the resource's declaration. A schema page doesn't replace them when staff need ordinary record operations.

## Why it works this way

Filament uses pages for tasks beyond a resource's standard screens. Halogen separates schema pages from custom pages: a settings form needs no component code, and a task-specific interface keeps typed server props and authenticated handlers.

Both live inside the panel shell. A schema page's ability, or a custom page's `Authorize`, guards direct requests and the sidebar item. Header actions run their own authorization. Hiding an item neither grants nor revokes access to the page.

The [panel](../panels/index.md) registers them with `Pages`, `CustomPages` and `Dashboards`. A record page goes in its resource's `RecordSubNavigation`. [The schema and the renderer](../concepts/schema-and-renderers.md) describes the boundary that lets a renderer draw their content.

## Guides

- [Build a page from fields, tables and widgets](schema-pages.md)
- [Integrate a custom page](custom-pages.md)

## Reference

- [Dashboards](../../widgets/dashboards.md)
- [Record pages](../../resources/record-pages.md)
- [Panel configuration](../panels/configuration.md)

A schema page can mount a single settings row, and its `SubmitFunc` saves it. A custom page owns its component and its handlers. Keep every query of either kind in the user's scope: counts, initial props and a handler's lookups alike.

## See also

- How-to: [Place actions on pages](../actions/placing-actions.md)
- How-to: [Draw a custom page](../../shared/custom-pages.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
