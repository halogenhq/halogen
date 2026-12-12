---
title: Build a dashboard
description: Register home and additional dashboards with shared filters, responsive grids and authorized header actions.
type: how-to
related:
  - widgets/write-a-widget
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Dashboard
---

Give related widgets a page where the team can filter and read their data together.

Before you start, read [Dashboards and widgets](index.md) and define the content with [Write a widget](write-a-widget.md).

## Set the home page

Implement `PanelPage` and `Dashboard`, then list the widget types:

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

Register `dashboard::<ShopDashboard>()` on the panel. The empty `SLUG` places it at `/admin`, or at the current tenant's panel path. The logo, the **Dashboard** item and the home links lead there. `TITLE` replaces the translated home heading. Replace the installer's dashboard registration when you register your own.

`add` registers a widget with its default loading, and `add_with` configures its registration. Registering one widget twice panics while the panel is built.

## Arrange the grid

The default fits two columns when each has at least 14 rem. A stats overview and a table span the grid; a chart and a custom widget take one column. Override `columns` for explicit responsive counts:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Columns, ContainerSize, Responsive};
# struct ShopDashboard;
# impl ShopDashboard {
fn columns() -> Columns {
    Responsive::new(1).at(ContainerSize::Xl3, 3).into()
}
# }
# fn main() {}
```

Each widget's registration can set `column_span`, `column_span_full` or `visible_from`. The width of the dashboard's container, rather than the browser's alone, decides the layout.

## Add an authorized reports page

A slug and a title make an additional dashboard:

```rust,standalone_crate {title="src/admin/reports.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, HasLabel, Icon, PanelPage};
use laravel::auth::Access;

use crate::admin::Department;
use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
use crate::models::User;

/// The shop's results, for the admins who run it.
pub struct ReportsDashboard;

impl PanelPage for ReportsDashboard {
    type User = User;
    const SLUG: &'static str = "reports";
}

impl Dashboard for ReportsDashboard {
    type Filters = ();

    const TITLE: Option<&'static str> = Some("Reports");
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
        Some(&Department::Sales);
    const NAVIGATION_SORT: Option<i32> = Some(3);

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin reads the reports."),
        })
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<RevenuePerWeek>().add::<OrdersByStatus>()
    }
}
# fn main() {}
```

Register it beside the home dashboard. **Reports** opens at `/admin/reports`. The navigation constants choose its label, icon, group and sort order, and `SHOULD_REGISTER_NAVIGATION = false` keeps its routes without an item.

A dashboard with a slug may join a [cluster](../panels/clusters.md) with the `CLUSTER` constant of its `PanelPage`, beside its `SLUG`, as `const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<InsightsCluster>())`. It then opens at `/admin/insights/reports`, its item moves from the sidebar to the cluster's sub-navigation, and its page starts its breadcrumbs with the cluster's. The cluster's item holds the navigation group, so a dashboard in a cluster leaves `NAVIGATION_GROUP` unset. The home dashboard lives at the panel's own path and joins no cluster.

Without `authorize`, every panel user may open the dashboard. A denial hides its item and its entry in the command palette, and a direct visit answers `403`. A header action's request checks the dashboard's authorization again.

## Filter the widgets

Declare the shared filter values as a serializable input struct:

```rust,standalone_crate {title="src/admin/reports.rs"}
# use app::*;
use laravel::time::{ToSpan, civil, today};
use serde::{Deserialize, Serialize};

/// What the reports count, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReportFilters {
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today, unless set.
    pub to: Option<civil::Date>,
    /// The category whose products the stock figures count: every category, unless set.
    pub category_id: Option<i64>,
}

impl ReportFilters {
    /// The days that the filters name, or else the last 30.
    pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
        let to = self.to.unwrap_or_else(today);
        let from = match self.from {
            Some(from) => from.min(to),
            None => to.checked_sub(29.days())?,
        };
        Ok((from, to))
    }
}
# fn main() {}
```

Set `type Filters = ReportFilters` and return its fields from `filters`:

```rust,standalone_crate {title="src/admin/reports.rs"}
# use app::*;
# use halogen::widgets::{Context, ChartWidget, Widget};
# use laravel::time::civil;
# use serde::{Deserialize, Serialize};
use halogen::form::{DateRangePicker, Form, Select};
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::{Category, User};
# #[derive(halogen::Input, Serialize, Deserialize)]
# pub struct ReportFilters {
#     pub from: Option<civil::Date>,
#     pub to: Option<civil::Date>,
#     pub category_id: Option<i64>,
# }
# #[derive(Widget)]
# pub struct DailyRevenue;
# impl Widget for DailyRevenue {
#     type User = User;
#     type Filters = ReportFilters;
#     type Content = ChartWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
#         Ok(ChartWidget::line())
#     }
# }
# #[derive(Widget)]
# pub struct StockLevels;
# impl Widget for StockLevels {
#     type User = User;
#     type Filters = ReportFilters;
#     type Content = ChartWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
#         Ok(ChartWidget::line())
#     }
# }

pub struct ReportsDashboard;

impl PanelPage for ReportsDashboard {
    type User = User;
    const SLUG: &'static str = "reports";
}

impl Dashboard for ReportsDashboard {
    type Filters = ReportFilters;

    const TITLE: Option<&'static str> = Some("Reports");

    fn filters(form: Form<ReportFilters>) -> Form<ReportFilters> {
        form.columns(2).components((
            DateRangePicker::new(ReportFilters::from, ReportFilters::to).label("Days"),
            Select::relationship(ReportFilters::category_id, Category::name)
                .label("Category")
                .placeholder("Every category"),
        ))
    }

    fn widgets(
        widgets: Widgets<User, ReportFilters>,
    ) -> Widgets<User, ReportFilters> {
        widgets.add::<DailyRevenue>().add::<StockLevels>()
    }
}
# fn main() {}
```

Each widget on this dashboard takes the same filters type and reads the validated values through `context.filters()`:

```rust,standalone_crate {title="src/admin/widgets/daily_revenue.rs"}
# use app::*;
# use laravel::time::{ToSpan, civil, today};
# use serde::{Deserialize, Serialize};
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};
# #[derive(halogen::Input, Serialize, Deserialize)]
# pub struct ReportFilters {
#     pub from: Option<civil::Date>,
#     pub to: Option<civil::Date>,
#     pub category_id: Option<i64>,
# }
# impl ReportFilters {
#     pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
#         let to = self.to.unwrap_or_else(today);
#         Ok((self.from.unwrap_or(to.checked_sub(29.days())?), to))
#     }
# }

/// The revenue of each day that the reports' filters name.
#[derive(Widget)]
pub struct DailyRevenue;

impl Widget for DailyRevenue {
    type User = User;
    type Filters = ReportFilters;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue per day");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let (from, to) = context.filters().days()?;
        let paid = context
            .scope::<Order>(Order::query())
            .filter(Order::status.ne(OrderStatus::Cancelled));
        let days = Trend::sum(paid, Order::placed_at, Order::total)
            .per(Interval::Day)
            .between(from, to)
            .await?;
        Ok(ChartWidget::bar().trend("Revenue", &days))
    }
}
# fn main() {}
```

The filters travel in the query string as `filters[from]=2026-11-01`. An invalid value shows its error in the form, and the widgets take the default values. A relationship's options follow the related resource's policy and scope, through this dashboard's own option routes.

The boot refuses what the filters can't do: `unique`, live server callbacks, server form actions, conditions that read one another in a cycle and a relationship whose resource the panel lacks. Use `Filters = ()` for a dashboard without shared filters.

Set `SHOULD_PERSIST_FILTERS = true` to remember the filters for each user and tenant. Filters in the URL take precedence, and clearing the filters or logging out forgets them. `HAS_FILTERS_IN_MODAL = true` moves the form into a modal that **Filters** opens, with a count of the active filters.

## Add header actions

Implement a page action for the dashboard. This action cancels the pending orders older than seven days:

```rust,standalone_crate {title="src/admin/reports.rs"}
# use app::*;
# use halogen::widgets::Widgets;
# use halogen::{Dashboard, PanelPage};
use halogen::action::{PageAction, PageActions};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::model::update;
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};
# pub struct ReportsDashboard;
# impl PanelPage for ReportsDashboard {
#     type User = User;
#     const SLUG: &'static str = "reports";
# }
# impl Dashboard for ReportsDashboard {
#     type Filters = ();
#     const TITLE: Option<&'static str> = Some("Reports");
#     fn widgets(widgets: Widgets<User>) -> Widgets<User> {
#         widgets
#     }
#     fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
#         actions.add::<CancelUnpaidOrders>()
#     }
# }

/// Cancels the orders still pending a week after they were placed.
#[derive(Action)]
pub struct CancelUnpaidOrders;

impl PageAction<ReportsDashboard> for CancelUnpaidOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Cancel unpaid orders")
            .icon(Icon::CircleX)
            .requires_confirmation()
            .modal_description("Orders still pending after 7 days are cancelled.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(user.is_admin().into())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let week_ago = laravel::now() - 7.days();
        let stale = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending))
            .filter(Order::placed_at.lt(&week_ago));
        let cancelled = update!(stale { status: OrderStatus::Cancelled }).await?;
        Ok(ActionResult::success(format!("{cancelled} orders cancelled.")))
    }
}
# fn main() {}
```

Register it on the dashboard:

```rust,standalone_crate {title="src/admin/reports.rs"}
# use app::*;
# use halogen::action::{PageAction, PageActions};
# use halogen::widgets::Widgets;
# use halogen::{Action, ActionDefinition, ActionResult, Dashboard, PanelPage};
# use laravel::auth::Access;
# use crate::models::User;
# pub struct ReportsDashboard;
# impl PanelPage for ReportsDashboard {
#     type User = User;
#     const SLUG: &'static str = "reports";
# }
# #[derive(Action)]
# pub struct CancelUnpaidOrders;
# impl PageAction<ReportsDashboard> for CancelUnpaidOrders {
#     type Input = ();
#     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
#         definition
#     }
#     async fn authorize(_: &User) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_: &User, _: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
# impl Dashboard for ReportsDashboard {
#     type Filters = ();
#     const TITLE: Option<&'static str> = Some("Reports");
#     fn widgets(widgets: Widgets<User>) -> Widgets<User> {
#         widgets
#     }
fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
    actions.add::<CancelUnpaidOrders>()
}
# }
# fn main() {}
```

A request to `/admin/reports/actions/{action}` needs both the dashboard's authorization and the action's. An empty label and two actions on one key binding fail the boot.

## Choose another home destination

To open the orders list, leave out the dashboard with the empty slug and set a home URL:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .home_url_with(|_user: &User| OrderResource::url(ResourcePage::Index))
}
# fn main() {}
```

`home_url_with` receives the acting user, and a typed resource URL follows the request's tenant. Use `home_url` for a fixed destination. Without a home dashboard or a home URL, the panel's home offers links to the pages the user may open.

## Troubleshooting

### Missing title

```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `TITLE`
```

Set `TITLE` on every dashboard with a slug.

### Conflicting home destinations

```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Choose the home dashboard or a home URL, and give an additional dashboard a slug.

### The home dashboard in a cluster

```text
- ShopDashboard is the home dashboard and joins the cluster `Insights`, but the home dashboard lives at the panel's own path: give it a slug or leave the cluster
```

Give the dashboard a slug to keep it in the cluster, or remove its `CLUSTER`.

### Resource placement on a dashboard

```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Remove `on` from the dashboard's widget registrations. It chooses among a resource's pages, and a dashboard shows every widget it registers.

A widget whose `Filters` differs from the dashboard's fails to compile. Give each widget the dashboard's filters type, the widgets that don't read the filters included.

## See also

- How-to: [Group resources in a cluster](../panels/clusters.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
