---
title: Build a dashboard
description: Register home and additional dashboards, arrange widgets, and add shared filters and header actions.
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

Build a dashboard where your panel's users can read related widgets and filter their data together.

Before you start: read [Dashboards and widgets](index.md) for the page model and [Write a widget](write-a-widget.md) for widget definitions.

## Show widgets on the home page

List widgets in `Dashboard::widgets`. This home dashboard uses Shop's overview and two charts:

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

Register it on the panel with `.dashboard::<ShopDashboard>()`. `halogen:install` supplies an empty `AdminDashboard` in `src/admin/dashboard.rs` and registers it for you; replace that registration when using `ShopDashboard`.

An empty `SLUG` places the dashboard at the panel's path, `/admin`, or its [tenant path](../panels/tenancy.md), such as `/admin/{tenant}`. The navigation's **Dashboard** item, logo and error pages' home link lead there. `TITLE` sets the heading and browser title; without it, the home dashboard uses the translated **Dashboard** label.

`add` uses a widget's defaults. `add_with` configures [placement and loading](write-a-widget.md#place-and-load-a-widget), including `eager()` to include data in the initial response. Register each widget once: a duplicate panics while the panel is built.

## Lay out the grid

The default grid fits two columns when each has at least 14 rem of space. Stats overviews and tables span the full grid; charts and custom widgets occupy one column. Override `Dashboard::columns` for another layout:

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

`Columns`, `Responsive` and `ContainerSize` come from `halogen::widgets`. A widget's `column_span(2)` or `column_span_full()` sets its span. `visible_from(ContainerSize::Lg)` hides it below that container width.

## Add another dashboard

Give a dashboard a nonempty slug and a title. This Reports page appears in the Sales navigation group and admits admins:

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

Register it with `.dashboard::<ReportsDashboard>()` beside the home dashboard. It opens at `/admin/reports` and has its own navigation item. A panel can register several dashboards.

`NAVIGATION_LABEL` overrides the item's title. `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT` control its position as described in [Organize the navigation](../panels/navigation.md). `SHOULD_REGISTER_NAVIGATION = false` hides an additional dashboard's item while keeping its URL. Dashboards do not belong to [clusters](../panels/clusters.md).

`authorize` permits every panel user unless implemented. A denial removes the dashboard from navigation and the command palette; a direct visit returns `403` with the denial message. Halogen checks authorization for header actions as well.

## Filter the widgets

Define shared filters as a struct deriving `halogen::Input`, `Serialize` and `Deserialize`. This struct describes a date range and an optional category:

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

Set `Dashboard::Filters` to that struct and build its form in `filters`, using the same fields as a [schema page](../panels/schema-pages.md):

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

Every widget registered here must use `type Filters = ReportFilters`. Read the values through `context.filters()` in its `content` function:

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

The example's `DailyRevenue` uses the dates. A stock widget can use `category_id` to restrict its [stats overview](stats.md) to one category, treating `None` as all categories.

Filters travel in the URL as `filters[from]=2026-11-01`. Halogen validates them and applies field defaults before computing widgets. Invalid input produces form errors and gives widgets the defaults. Dashboards using the same filters type can share widgets. Widgets with `Filters = ()` belong to dashboards without filters, resource pages or schema pages.

A relationship select uses the related resource's policy and query scope. Its options load through the dashboard's `/admin/reports/fields/{field}/options` route, and the initial response includes the selected record's label.

The boot check rejects filters that require a resource table or unsupported server behavior: `unique`, `after_state_updated`, server form actions, cyclic field dependencies, or a relationship whose model cannot be identified or has no resource in the panel.

## Remember the filters, or tuck them away

Set `SHOULD_PERSIST_FILTERS = true` to remember applied filters per user and tenant. Visits without URL filters restore them; a URL containing filters takes precedence. Clearing filters or logging out clears the remembered values.

Set `HAS_FILTERS_IN_MODAL = true` to open the form from the header's **Filters** button. The button shows the active filter count. Otherwise the form sits above the widgets.

## Add actions to the header

Implement a [page action](../actions/placing-actions.md) for the dashboard. This action cancels orders that have remained pending for seven days:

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

Register it in `Dashboard::header_actions`:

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

Actions run at `POST /admin/reports/actions/{action}` under both the dashboard's authorization and their own. The boot check rejects empty action labels and duplicate [key bindings](../actions/key-bindings.md).

## Send the panel's home elsewhere

For a panel that opens on the orders list, omit a home dashboard and supply `home_url_with`:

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

The closure receives the user, and the typed resource URL follows the request's tenant. `home_url("https://shop.example")` supplies a fixed destination instead. The logo and error pages use that destination, and navigation has no **Dashboard** item. Without either a home dashboard or a home URL, the panel shows links to pages the user may open.

## Troubleshooting

### The panel fails to boot: "has no title"

```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `TITLE`
```

A nonempty slug requires a title. Set `const TITLE: Option<&'static str> = Some("Reports");`.

### The panel fails to boot: "both claim the panel's own path"

```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Choose one home destination. Give the dashboard a slug, or remove `home_url` or `home_url_with`.

### The panel fails to boot: "placed on a resource's page with `on`"

```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Remove `on(WidgetPage::Index)` from the dashboard's widget options. `on` selects resource pages; a dashboard displays every widget it registers.

### A widget doesn't compile in the dashboard's `fn widgets`

Match the widget's `Filters` associated type to the dashboard's, even when the widget does not read any filters.

## See also

- Guide: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Guide: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
