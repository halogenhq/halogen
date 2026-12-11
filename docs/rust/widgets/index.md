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

Start with [authorization](../concepts/authorization.md): a widget's query and visibility must match its audience. Choose a stats overview for figures, a chart for a pattern and a table for records needing action.

```text
Shop dashboard
┌──────────────────────────────────────────┐
│ Revenue · Orders · Customers · Average    │
├────────────────────┬─────────────────────┤
│ Revenue per week   │ Orders by status    │
└────────────────────┴─────────────────────┘
```

## Page and content

A dashboard identifies the panel user, URL and filters. It registers widget types in display order:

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

The empty slug makes this the panel's home dashboard after registration with `dashboard::<ShopDashboard>()`. Additional dashboards use distinct slugs and their own authorization. Widgets can also sit above or below a resource's List, Edit or View page and on schema pages.

## Why it works this way

Each widget owns its data while the dashboard owns shared filters and layout. This separates a summary's query from the page that places it, as Filament separates dashboard pages and widget classes. Rust checks that each widget's user and filters match its page.

Content loads independently, so a chart query needn't delay the page. Most widgets defer their data; charts wait until visible. Eager registration includes content in the first response. A failed content request displays an error and retry control within that widget.

Scope aggregate queries explicitly with `context.scope`. Visibility controls whether the server computes and sends the widget; responsive hiding controls only its display. These choices address different needs.

## Guides

- [Build a dashboard](dashboards.md): choose home and additional pages, layout and shared filters.
- [Write a widget](write-a-widget.md): compute scoped data and configure loading, caching and refreshes.

## Reference

- [Stats widgets](stats.md): labelled values, comparisons, descriptions and sparklines.
- [Chart widgets](charts.md): datasets, time buckets, grouped values and chart filters.
- [Table widgets](table-widgets.md): a resource's records and actions inside a widget.

[Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers visibility and content assertions. [Resource widgets](../resources/widgets.md) explains the surrounding record and table context.


## See also

- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
