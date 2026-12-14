---
title: Dashboards and widgets
description: Combine independently loaded summaries, charts and resource tables on dashboards and record pages.
type: explanation
related:
  - widgets/write-a-widget
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - concepts/authorization
filament: Dashboard
---

Use a dashboard to put the figures people check together on one page. Shop's home dashboard starts with revenue, orders, customers and average order value. Below those cards, the team can compare weekly revenue and see how many orders are at each stage.

Choose a stats overview for a number people need at a glance. Choose a chart for a trend or a breakdown. If the next step is to open or act on individual records, use a table.

```text
Shop dashboard
┌──────────────────────────────────────────┐
│ Revenue · Orders · Customers · Average    │
├────────────────────┬─────────────────────┤
│ Revenue per week   │ Orders by status    │
└────────────────────┴─────────────────────┘
```

## Page and content

`ShopDashboard` implements `PanelPage` for the user type and path. Its `Dashboard` implementation registers the widgets in reading order. The overview loads with the page. Each chart uses its default loading behavior.

::include[../../../rust/examples/shop/src/admin/dashboard.rs#widgets/index/2]{meta='title="src/admin/dashboard.rs"'}

Register `dashboard::<ShopDashboard>()` on the panel. The empty slug gives it the panel's home URL. Give additional dashboards distinct slugs and choose who can open each one.

The same widget can appear on a schema page or beside records on List, Edit and View. Use the page context when its figures should reflect a specific record or list filter.

## Why it works this way

As in Filament, a dashboard arranges separate widgets. Each widget owns its query and content. The dashboard supplies shared filters and layout. Rust checks that the dashboard and widgets agree on user and filter types.

Most widgets fetch their data separately. Charts wait until visible. Use eager loading when a figure belongs in the initial response. If a content request fails, the user can retry that widget.

Apply [authorization](../concepts/authorization.md) before computing private figures. Scope aggregate queries with `context.scope`. A visibility ability controls what the server sends. A container width controls what the page displays.

## Guides

- [Build a dashboard](dashboards.md) for a home page, a reports page or a shared filter form.
- [Write a widget](write-a-widget.md) to compute values, check access and control refreshes.

## Reference

- [Stats widgets](stats.md) display comparisons and sparklines beside values.
- [Chart widgets](charts.md) plot datasets, time intervals and related groups.
- [Table widgets](table-widgets.md) bring resource rows and actions into the dashboard.

## See also

- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
