---
title: Dashboards and widgets
description: Build panel dashboards from independently loaded widgets that show figures, charts and resource tables.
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

A dashboard brings the figures and records your team needs onto one panel page. Shop uses its home dashboard to show revenue, order totals, customer signups and average order value, followed by weekly revenue and orders by status. Widgets can also appear above or below resource pages and schema pages.

```text
Shop dashboard
┌──────────────────────────────────────────┐
│ Revenue · Orders · Customers · Average    │
├────────────────────┬─────────────────────┤
│ Revenue per week   │ Orders by status    │
└────────────────────┴─────────────────────┘
```

## A dashboard in one type

`PanelPage` identifies the dashboard's user model and URL slug. `Dashboard` supplies its widgets, in display order:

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

Register it with `.dashboard::<ShopDashboard>()` on the panel. The empty slug makes it the home page at `/admin`. Give another dashboard its own slug, title and authorization to provide a separate page for part of the team.

## Widgets and their data

A widget implements `Widget`. Its `Content` selects a stats overview, chart, resource table or custom component. Its `content` function computes the data in Rust. The context supplies the user and the dashboard's validated filters, or the surrounding resource page's table query or record key.

Use `context.scope::<Order>(Order::query())` to apply the orders resource's query scope, including tenant ownership. Scope an aggregate's query explicitly; an aggregate does not infer the viewer's scope.

Halogen checks widget visibility before computing content. Each allowed widget receives a separate page prop. Most widgets load after the page; charts wait until they scroll into view. `eager()` includes data in the initial response, as Shop does for its figures. A failure stays within the affected widget, which offers a retry.

The dashboard controls the grid and shared filters. Each widget controls its content, while registration options control placement, authorization, caching and refreshes. The compiler requires every widget's filters type to match its dashboard's.

## Guides

- [Build a dashboard](dashboards.md): register pages, arrange the grid and add shared filters.
- [Write a widget](write-a-widget.md): compute data, restrict visibility and configure loading.
- [Add widgets to a resource's pages](../resources/widgets.md): place widgets around a list or record.
- [Test pages, dashboards and widgets](../testing/pages-and-widgets.md): assert visibility and data.

## Reference

- [Stats widgets](stats.md): labelled figures, comparisons and sparklines.
- [Chart widgets](charts.md): datasets, trends, partitions and chart filters.
- [Table widgets](table-widgets.md): a resource's scoped table.

Custom content uses a [custom widget component](../extending/custom-components.md) registered by an asset module.
