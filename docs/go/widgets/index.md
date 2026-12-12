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

Dashboards collect the figures and records the team needs for a decision. Shop's home page combines revenue, order counts, customer signups and average order value with weekly revenue and order statuses.

Start with who may see what: a widget's query and visibility must match its audience, as [Decide who may use a panel](../users-and-access/panel-access.md) explains for the panel itself. Choose a stats overview for figures, a chart for a pattern and a table for records needing action.

```text
Shop dashboard
┌──────────────────────────────────────────┐
│ Revenue · Orders · Customers · Average    │
├────────────────────┬─────────────────────┤
│ Revenue per week   │ Orders by status    │
└────────────────────┴─────────────────────┘
```

## Page and content

A dashboard names the panel's user type, its URL and its filters. It lists its widgets in display order:

::include[../../../go/examples/shop/admin/dashboard.go#widgets/index/2]{meta='title="admin/dashboard.go"'}

The empty slug makes this the panel's home dashboard once the panel lists it with `Dashboards(ShopDashboard())`. Additional dashboards use distinct slugs and their own abilities. Widgets can also sit above or below a resource's List, Edit or View page, through the resource's `HeaderWidgets` and `FooterWidgets`, and on schema pages.

## Why it works this way

Each widget owns its data while the dashboard owns shared filters and layout. This separates a summary's query from the page that places it, as Filament separates dashboard pages and widget classes. A widget is a type whose `Content` method names its user and filters types, and the boot check refuses a widget whose user or filters don't match its page's, with the problem that `laravel.New` returns.

Content loads independently, so a chart query needn't delay the page. Most widgets defer their data; charts wait until visible. `Eager` includes the content in the first response. A failed content request displays an error and retry control within that widget.

Scope aggregate queries explicitly with the widget context's `Scope`. Visibility controls whether the server computes and sends the widget; responsive hiding controls only its display. These choices address different needs.

## Guides

- [Build a dashboard](dashboards.md): choose home and additional pages, layout and shared filters.

## Reference

- [Stats widgets](stats.md): labelled values, comparisons, descriptions and sparklines.
- [Chart widgets](charts.md): datasets, time buckets, grouped values and chart filters.
- [Table widgets](table-widgets.md): a resource's records and actions inside a widget.

[Add widgets to resource pages](../resources/widgets.md) explains the surrounding record and table context.

## See also

- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
