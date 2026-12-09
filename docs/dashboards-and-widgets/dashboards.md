---
title: Build a dashboard
description: Put widgets on the panel's home page, add dashboards with their own navigation item and policy, and give them filters that the widgets read.
type: how-to
related:
  - dashboards-and-widgets/write-a-widget
  - dashboards-and-widgets/stats
  - dashboards-and-widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: Dashboard
---

Give the panel a home page of widgets, add dashboards for one part of the team, and let users narrow every widget on a dashboard to the days or the category they care about.

Before you start: [Dashboards and widgets](index.md) explains how a dashboard and its widgets fit together, and [Write a widget](write-a-widget.md) shows how to make the widgets it lists.

## Show widgets on the home page

`halogen:install` writes a home dashboard without widgets, `AdminDashboard`, into `src/admin/dashboard.rs` and registers it on the panel with `.dashboard::<dashboard::AdminDashboard>()`, so every panel starts with a home page. Shop names its own `ShopDashboard`. List the widgets in `fn widgets`, in the order they show:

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

`add` takes a widget as it is, and `add_with` sets its options, here `eager()`, which sends the figures with the page rather than right after it. [Write a widget](write-a-widget.md#place-and-load-a-widget) lists every option. A widget listed twice panics as the panel is built, with ``the widget `shop-overview` is added twice``.

The dashboard whose `SLUG` is empty is the home page, at the panel's own path, `/admin`. It heads the navigation as the **Dashboard** item, and the panel's logo and the link home on an error page lead to it. Its heading and browser tab read "Dashboard" in the user's language unless `const TITLE` names it otherwise. In a panel with [tenants](../panels/tenancy.md), it is each tenant's own path, such as `/admin/{tenant}`.

## Lay out the grid

The widgets fill a grid of two columns, which sit side by side once each keeps 14 rem of the dashboard's width. A stats overview and a table span every column unless set, and a chart or a custom widget one. `fn columns()` returns another layout, a count or one that follows the dashboard's width:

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

`Columns`, `Responsive` and `ContainerSize` are in `halogen::widgets`. A widget's `column_span(2)` or `column_span_full()` widens it, and `visible_from(ContainerSize::Lg)` leaves it out of a narrower grid, such as a phone's.

## Add another dashboard

A dashboard with a slug of its own lives at `/admin/{slug}`, with its own item in the navigation. Shop's admins read the shop's results on a Reports dashboard in the Sales group, which the staff don't see:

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

Register it beside the home page with `.dashboard::<ReportsDashboard>()`. A panel has as many dashboards as it needs.

`Dashboard`'s constants place its item:

- `TITLE` is the heading and the browser tab's title. A dashboard with a slug must have one, and the panel fails to boot without it.
- `NAVIGATION_LABEL` labels the item, with the title unless set. `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT` place it as a resource's do (see [Organize the navigation](../panels/navigation.md)).
- `SHOULD_REGISTER_NAVIGATION = false` keeps the item out of the navigation, and the URL goes on working.

`fn authorize` decides who may open the dashboard, usually through a policy method. Without it, everyone the panel lets in may. A user whom it refuses sees neither its navigation item nor its entry in the command palette, and its URL answers them `403` with the refusal's message, here "Only an admin reads the reports.". A dashboard joins no [cluster](../panels/clusters.md).

## Filter the widgets

A dashboard's filters are a form above its widgets, such as a range of days, and every widget on the dashboard reads them. Declare them as a struct that derives `halogen::Input`, as an action's input does:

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

Name the struct as the dashboard's `type Filters`, and lay its fields out in `fn filters`, as a [schema page](../panels/schema-pages.md) lays out its form:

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
# pub struct DailyRevenue;
# impl Widget for DailyRevenue {
#     type User = User;
#     type Filters = ReportFilters;
#     type Content = ChartWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
#         Ok(ChartWidget::line())
#     }
# }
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

A widget reads the filters with `context.filters()`. This chart sums the revenue of each day that the filters name:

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

`StockLevels`, a [stats overview](stats.md) of the products in stock, reads `context.filters().category_id` the same way, and counts every category's products when it is `None`.

What Halogen guarantees about the filters:

- **They travel in the query string**, as `filters[from]=2026-11-01`, so a filtered dashboard is a link to share.
- **They're validated before any widget runs.** On each request, the fields' rules check the values and fill in their defaults. Invalid filters show their errors on the form, and the widgets read the defaults instead.
- **The compiler matches widgets to filters.** A dashboard lists only widgets whose own `type Filters` is its struct, so each widget reads the filters that the dashboard sets. A widget whose filters are `()` goes on a dashboard without filters, a schema page or a resource's page. Dashboards that share a struct can share their widgets.
- **A relationship select offers what the user may see.** The **Category** select lists the categories of the category resource's query scope and policy, as a resource's form does, from the dashboard's own `/admin/reports/fields/{field}/options`. The form shows the chosen category's name from the first paint.

The filters run on no table and reach only the dashboard's widgets, so the panel fails to boot on what only a resource's or a schema page's form can do: a relationship select whose model has no resource in the panel or can't be told, a `unique` rule, an `after_state_updated`, a form action that runs on the server, or fields that read one another in a cycle.

## Remember the filters, or tuck them away

Two constants change how the filters behave:

- `const SHOULD_PERSIST_FILTERS: bool = true;` makes the browser remember the filters that each user applied last, for each tenant in a panel with tenants. A visit without filters in its query string, such as one from the navigation, returns to them. A link that sets filters shows its own, and clearing the filters forgets them, as does logging out.
- `const HAS_FILTERS_IN_MODAL: bool = true;` puts the form in a modal behind a **Filters** button in the dashboard's header, which counts the filters in force, rather than above the widgets.

## Add actions to the header

`fn header_actions` lists [page actions](../actions/placing-actions.md) beside the dashboard's heading. Shop's admins cancel the orders that waited a week without payment from the Reports dashboard:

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

Then list it in the dashboard's `impl Dashboard`:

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

Each action runs at `POST /admin/reports/actions/{action}`, under the dashboard's `authorize` as well as its own. Two header actions that share a [key binding](../actions/key-bindings.md), or an action with an empty label, fail the boot.

## Send the panel's home elsewhere

Some teams start their day in a list rather than on a dashboard. A panel without a home dashboard sends its users where `home_url_using` says, and the logo and the error pages lead there too. The navigation then has no **Dashboard** item:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .home_url_using(|_user: &User| OrderResource::url(ResourcePage::Index))
}
# fn main() {}
```

The closure gets the user, so each user can land somewhere different, and its typed URL follows the request's tenant. `home_url("https://shop.example")` gives one URL for every user instead, such as the store's own site. A panel with neither a home dashboard nor a home URL shows its users links to the pages they may open.

## Troubleshooting

### The panel fails to boot: "has no title"

```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `TITLE`
```

A dashboard with a slug needs `const TITLE: Option<&'static str> = Some("Reports");`.

### The panel fails to boot: "both claim the panel's own path"

```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Keep one: give the dashboard a `SLUG`, or remove `home_url` or `home_url_using`.

### The panel fails to boot: "placed on a resource's page with `on`"

```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

`on(WidgetPage::Index)` is for a resource's header and footer widgets. Remove it from the dashboard's `add_with`.

### A widget doesn't compile in the dashboard's `fn widgets`

A widget's `type Filters` must be the dashboard's. A widget written for a dashboard without filters has `type Filters = ()`, and a dashboard with `ReportFilters` can't list it. Give the widget the dashboard's filters type, even if it ignores them.

## See also

- Guide: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Guide: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
