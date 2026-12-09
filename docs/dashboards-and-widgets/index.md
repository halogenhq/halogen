---
title: Dashboards and widgets
description: Dashboards are panel pages of widgets, stats, charts and tables, each authorized for its user and loaded on its own after the page.
type: concept
related:
  - dashboards-and-widgets/dashboards
  - dashboards-and-widgets/write-a-widget
  - dashboards-and-widgets/stats
  - dashboards-and-widgets/charts
prerequisites:
  - core-concepts/authorization
filament: Dashboard
---

A dashboard is a page of widgets: figures, charts and tables that tell the panel's users how things stand before they open a list. Shop opens on one. Its team sees the last 30 days' revenue, orders, new customers and average order, the revenue of each of the last 16 weeks, and how the month's orders stand by status. The same widgets can sit above or below a resource's pages, or on a schema page.

## A dashboard in one type

A dashboard is a type of your application that implements two traits: `PanelPage`, which gives its user model and its slug, and `Dashboard`, which lists its widgets. This is Shop's home page:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>()
            .add::<OrdersByStatus>()
    }
}
# fn main() {}
```

`.dashboard::<ShopDashboard>()` registers it on the panel. Its slug is empty, so it is the panel's home page at `/admin`. A dashboard with a slug of its own lives at `/admin/{slug}`, with its own item in the navigation and its own policy.

## Widgets are types too

Each widget is a type that implements `Widget`. Its `Content` says what it shows, and its `content` function builds that from a `Context`, which holds the user, the dashboard's filters and the page it shows on:

| Content | Shows |
|---|---|
| [`StatsOverviewWidget`](stats.md) | Figures side by side, each with an optional trend line and comparison |
| [`ChartWidget`](charts.md) | A line, bar, area, pie, doughnut, polar area, radar, scatter or bubble chart |
| [`TableWidget<R>`](table-widgets.md) | A resource's own table, with its search, sort, filters and pages |
| A [`CustomWidget`](../extending/custom-components.md) | A component of your own asset module |

A widget computes its figures in Rust, from your models' queries. `context.scope::<Order>(Order::query())` narrows a query to the orders that the user may list on the orders resource, so a widget counts what its user may see and nothing more.

## Each widget loads on its own

The panel checks each widget's `can_view` before any of its queries runs. A user it refuses neither sees the widget nor receives its data.

The page renders first. Each widget's data is then a page prop of its own, which the browser asks for right after the page, or, for a chart, once it scrolls into view. A slow widget holds no other up, and a widget whose query fails shows its error in its own place while the rest of the page renders. `eager()` sends a widget's data with the page instead, as Shop does for its overview of figures. A widget can also cache its data, reload on a timer, or reload as another user writes the records it counts.

## Why it works this way

Filament renders each widget as a Livewire component, which can lazy-load and poll on its own. Halogen keeps that independence through Inertia: each widget is a deferred prop, and a reload asks for that widget's prop alone. Widgets are Rust types rather than classes found by convention, so the compiler checks that a dashboard's widgets read its filters' type, and a widget listed twice fails as the panel is built rather than at the first visit.

## Guides

- [Build a dashboard](dashboards.md): the home page, more dashboards, and filters that the widgets read.
- [Write a widget](write-a-widget.md): `make:halogen-widget`, who sees it, when it loads and how it reloads.
- [Add widgets to a resource's pages](../resources/widgets.md): header and footer widgets on a list or a record.
- [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

## Reference

- [Stats widgets](stats.md): `StatsOverviewWidget`, `Stat` and its aggregates.
- [Chart widgets](charts.md): `ChartWidget`, `Trend`, `Partition`, and a chart's filter.
- [Table widgets](table-widgets.md): `TableWidget`.
