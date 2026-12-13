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

Pages let you give store staff a screen shaped around their task. Choose the kind by who owns its data and how its content is drawn.

## Choose the page kind

| Kind | Use it for | Data and rendering |
|---|---|---|
| Schema page | Store settings, a low-stock report | You mount and submit typed input with `halogen.NewPage`; the renderer draws fields, entries, tables and widgets |
| Custom page | A scanning station | You return typed props and register handlers with `halogen.NewCustomPage`; your component draws the content |
| Dashboard | Revenue and fulfillment summaries | Widgets and shared dashboard filters, with `halogen.NewDashboard` |
| Record page | Additional work on one order | A resource loads and authorizes the record before the page runs |

Resource List, Create, Edit and View pages remain part of the resource declaration. A schema page isn't a substitute for those workflows when users need ordinary record operations.

## Why it works this way

Filament uses pages for tasks beyond a resource's standard screens. Halogen separates schema pages from custom pages so ordinary settings forms need no component code, while task-specific interfaces retain typed server props and authenticated handlers.

Both live inside the panel shell. A page's ability controls direct requests and its navigation item. Header actions also run their own authorization. Hiding an item cannot grant or revoke page access.

The [panel](../panels/index.md) registers the pages, with `Pages`, `CustomPages` and `Dashboards`. The [schema and renderer explanation](../concepts/schema-and-renderers.md) describes the shared boundary that lets a renderer draw their content.

## Guides

- [Integrate a custom page](custom-pages.md)

## Reference

- [Build a dashboard](../widgets/dashboards.md)
- [Panel configuration](../panels/configuration.md)

A schema page can mount a single settings row, but it owns the submit function. A custom page owns its component and request handlers. Keep access-scoped queries in either kind, including counts, initial props and handler lookups.

## See also

- How-to: [Integrate a custom page](custom-pages.md)
- How-to: [Draw a custom page](../../shared/custom-pages.md)
- Explanation: [Testing a panel](../testing/index.md)
