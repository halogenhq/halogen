# Dashboards

Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.

## Introduction

A dashboard is a page of [widgets](index.md). Most panels have one as their home page, which your team sees after they sign in. This one shows the shop's figures above two charts:

```rs title="src/admin/dashboard.rs" preview="A dashboard with four stat cards above an area chart of revenue per week beside a doughnut of orders by status."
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
```

The dashboard is a type that implements `PanelPage` and `Dashboard`. Its `widgets` method adds each widget, and they appear in that order. An empty slug makes the dashboard the home page.

You may write a home page with a command. It also writes a widget that counts the records of your panel's first resources, so that the page isn't empty:

```sh
laravel make:halogen-dashboard Shop --home
```

The page is headed "Dashboard", unless you set another `title`. Its item is always the first one in the menu, and every user sees it. The item has the same name as the page. To give it a shorter one, use `navigation_label`.

## Adding another dashboard

A panel may have as many dashboards as you need. Give each of the others a slug, which becomes its address, and a title. The same command writes one if you leave out `--home`. In this example, the reports are at `/admin/reports`, and only admins may open them:

```rs title="src/admin/reports.rs"
use halogen::i18n::Label;
use halogen::widgets::Widgets;
use halogen::{Dashboard, Icon, PanelPage};
use laravel::auth::Access;

use crate::admin::Department;
use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
use crate::models::User;

/// The shop's results, for the admins who run it.
pub struct ReportsDashboard;

impl PanelPage for ReportsDashboard {
    type User = User;
    const SLUG: &'static str = "reports";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
    const NAVIGATION_SORT: Option<i32> = Some(3);

    fn title() -> Label {
        "Reports".into()
    }

    fn navigation_label() -> Label {
        "Sales reports".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(Department::Sales.into())
    }
}

impl Dashboard for ReportsDashboard {
    type Filters = ();

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin reads the reports.")
        })
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<RevenuePerWeek>().add::<OrdersByStatus>()
    }
}
```

The command registers the dashboard on your panel. If you wrote the file yourself, add it:

```rs title="src/admin/mod.rs"
pub fn dashboards(panel: Panel<User>) -> Panel<User> {
    panel
        .dashboard::<ShopDashboard>()
        .dashboard::<ReportsDashboard>()
}
```

If a dashboard with a slug has no title, the panel refuses to start. A title may also be a label from your [translations](../panels/languages.md).

By default, everyone who may open the panel may open its dashboards. The `authorize` method narrows that. Other users get no link in the menu, and the address answers with a 403 page.

You may answer this check with the panel's [`authorize_with`](../users/authorization.md#answering-before-the-policies) instead, for example from roles that you store. For that, the check needs a name. By default, `OWNER` is empty and the check has none. In this example, it is `ReportsDashboard::authorize`:

```rs title="src/admin/reports.rs"
const OWNER: &'static str = "ReportsDashboard";

async fn authorize(user: &User) -> laravel::Result<Access> {
    Ok(user.is_admin().into())
}
```

### Changing the menu item

A dashboard with a slug gets its own item in the menu, named after its title. You may change this item, as the reports above do:

- `navigation_label` sets another name for the item.
- `NAVIGATION_ICON` sets its icon.
- `navigation_group` puts it in a [group](../panels/navigation.md#declare-navigation-groups).
- `NAVIGATION_SORT` sets its position, lowest first.

To leave the item out, set `SHOULD_REGISTER_NAVIGATION` to `false`. The page keeps its address, so you may still link to it.

You may also show a different icon while the page is open using `NAVIGATION_ACTIVE_ICON`, or place the item under another one using `NAVIGATION_PARENT_ITEM`.

If the dashboard belongs with other pages, you may add it to a [cluster](../panels/navigation.md#clusters) using `CLUSTER`. Its address and its menu item then move into the cluster, so leave the group out. The home page can't be in a cluster.

### Opening another page first

You don't need a home dashboard. If your team starts with the orders, you may send them there instead:

```rs title="src/admin/mod.rs"
use halogen::{Panel, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::User;

pub fn orders_home(panel: Panel<User>) -> Panel<User> {
    panel.home_url_with(|_user: &User| OrderResource::url(ResourcePage::Index))
}
```

`home_url_with` receives the user, so different people may start on different pages. In a panel with tenants, the address belongs to the current tenant.

If the address is fixed, such as another website, pass it to `home_url`. A panel can't have both a home dashboard and a home address.

### The page you get without a dashboard

If a panel has neither a home dashboard nor a home address, Halogen draws the first page itself. It follows what the panel has and what the user may open:

- **Recently opened** lists up to five records that the user opened last in this browser, with the time. A record shows only while its resource is in the menu. Each panel has its own list, and so does each tenant.
- Each page of the menu has a card, under its group and in the menu's order. A card also has a **New** button if the user may create a record there.

The page counts no records, so it costs no query of its own.

While a panel has no resource and no page of its own, the page shows the commands that write the first one and a dashboard, and the file that decides who can log in. The guide appears in every environment, and goes away once you register a resource or a page. The profile and a tenant's own pages don't count.

If a policy hides a resource from you, its card is missing. In debug mode, the page names each such resource and the policy's method to check. It doesn't name a resource that you left out of the menu, or any resource if you [build the menu yourself](../panels/navigation.md#building-the-menu-for-each-user). Without debug mode, the server sends neither.

## Arranging the widgets

Stats and tables take the whole row. Charts and custom widgets share a row: two from `42rem`, and up to three from `64rem`. Halogen divides them so that every row is full. Of five charts, two share the first row and three the second, and four make two rows of two. The widths are those of the page beside the sidebar, not of the window.

You may set the number of columns yourself using the `columns` method, and the width of a widget using `column_span`. In this example, the revenue takes two of three columns:

```rs title="src/admin/dashboard.rs" preview="A dashboard whose revenue chart is twice as wide as the doughnut of orders by status beside it."
use halogen::widgets::{Columns, ContainerSize, Responsive, Widgets};
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
use crate::models::User;

pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn columns() -> Columns {
        Responsive::new(1).from(ContainerSize::Lg, 3).into()
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<RevenuePerWeek>(|widget| widget.column_span(2))
            .add::<OrdersByStatus>()
    }
}
```

Pass a number to `columns`, such as `3`, for the most columns that the grid may have. Halogen uses fewer when they don't fit, because each column stays at least 14rem wide.

With a number of your own, each widget keeps its column, and only a widget alone in its row fills it.

For exact control, give a number for each size, as in this example, which has one column until there is room for three. The sizes measure the grid itself, not the screen.

### Changing the width with the screen

You may do the same with the width of a widget, by passing the sizes to `column_span`. In this example, the grid has four columns. The revenue takes the whole row until the grid is wide, then three columns. The order statuses don't appear on small screens at all:

```rs title="src/admin/dashboard.rs"
fn columns() -> Columns {
    4.into()
}

fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets
        .add_with::<RevenuePerWeek>(|widget| {
            widget.column_span(
                Responsive::new(ColumnSpan::Full)
                    .from(ContainerSize::Xl4, ColumnSpan::Columns(3)),
            )
        })
        .add_with::<OrdersByStatus>(|widget| widget.visible_from(ContainerSize::Md))
}
```

You import `ColumnSpan` from `halogen::schema`, and the others from `halogen::widgets`.

:::warning
The `visible_from` method only hides the widget from view, and stats and tables still load their data. To keep figures from a user, use `visible_for` instead.
:::

To take the whole row at every size, use the `column_span_full` method.

## Sharing filters between widgets

If several widgets answer the same question, you may put one set of filters above them. First, write a type for the values. In this example, the team may choose the days and a category. Without a choice, the days end today in the user's [time zone](../panels/languages.md#time-zones):

```rs title="src/admin/widgets/report_filters.rs"
use halogen::i18n::timezone;
use laravel::time::{ToSpan, civil};
use serde::{Deserialize, Serialize};

/// What the reports count, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReportFilters {
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today, unless set.
    pub to: Option<civil::Date>,
    /// The category whose products the stock figures count: every category, unless
    /// set.
    pub category_id: Option<i64>,
}

impl ReportFilters {
    /// The days that the filters name, or else the last 30.
    pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
        let to = self
            .to
            .unwrap_or_else(|| laravel::now().with_time_zone(timezone()).date());
        let from = match self.from {
            Some(from) => from.min(to),
            None => to.checked_sub(29.days())?,
        };
        Ok((from, to))
    }
}
```

Then, build the form in the `filters` method of the dashboard:

```rs title="src/admin/reports.rs" preview="A Reports dashboard with a Days range and a Category select above a bar chart of revenue per day and two stat cards."
use halogen::form::{DateRangePicker, Form, Select};
use halogen::i18n::Label;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};
use laravel::auth::Access;

use crate::models::{Category, User};

pub struct ReportsDashboard;

impl PanelPage for ReportsDashboard {
    type User = User;
    const SLUG: &'static str = "reports";

    fn title() -> Label {
        "Reports".into()
    }
}

impl Dashboard for ReportsDashboard {
    type Filters = ReportFilters;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(user.is_admin().into())
    }

    fn filters(form: Form<ReportFilters>) -> Form<ReportFilters> {
        form.columns(2).components((
            DateRangePicker::new(ReportFilters::from, ReportFilters::to)
                .label("Days"),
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
```

You may use the same [fields](../forms/index.md) as in any other form. The category select reads another model, so register the resource of that model on the panel.

Finally, read the values in each widget:

```rs title="src/admin/widgets/daily_revenue.rs"
use super::report_filters::ReportFilters;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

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
        let days = Trend::of(paid, Order::placed_at)
            .per(Interval::Day)
            .between(from, to)
            .sum(Order::total)
            .await?;
        Ok(ChartWidget::bar().trend("Revenue", &days))
    }
}
```

The other widget reads the category. If the user hasn't chosen one, it counts every product:

```rs title="src/admin/widgets/stock_levels.rs"
let mut products = context.scope::<Product>(Product::query());
if let Some(id) = context.filters().category_id {
    products = products.filter(Product::category_id.eq(id));
}
```

Each widget on this dashboard names the filters in its `Filters` type. For a dashboard without filters, use `()`.

When the user presses **Apply**, the widgets reload and the values go into the address, such as `filters[from]=2026-11-01`. Your team may share that link. If a value isn't valid, the field shows an error, and the widgets use their defaults.

Some features of a form need a record, so they don't work in filters. The panel refuses to start if a filter has:

- a `unique` rule
- a server function that runs when a field changes
- a form action
- a select that creates or edits options, or opens a table
- a condition that depends on itself, such as two fields that hide each other

### Choosing a period

Instead of two dates, you may offer a few periods in a select, such as the last 7 or 30 days. The address holds the name of the period, so a saved link always covers the days up to today. First, write an enum for the periods, and turn the choice into a first and a last day:

```rs title="src/admin/widgets/sales_filters.rs"
use halogen::i18n::timezone;
use halogen::{HasLabel, HasOptions};
use laravel::time::{ToSpan, civil};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, HasLabel, HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[label("Last 7 days")]
    Week,
    #[label("Last 30 days")]
    Month,
    #[label("Last 90 days")]
    Quarter,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SalesFilters {
    pub period: Option<Period>,
}

impl SalesFilters {
    /// The first and the last day of the period: the last 30 days, unless set.
    pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
        let days = match self.period.unwrap_or(Period::Month) {
            Period::Week => 7,
            Period::Month => 30,
            Period::Quarter => 90,
        };
        let today = laravel::now().with_time_zone(timezone()).date();
        Ok((today.checked_sub((days - 1).days())?, today))
    }
}
```

Then, show the periods in a select:

```rs title="src/admin/sales.rs"
fn filters(form: Form<SalesFilters>) -> Form<SalesFilters> {
    form.components((Select::new(SalesFilters::period)
        .enum_options()
        .label("Period")
        .placeholder("Last 30 days"),))
}
```

Finally, give the same two days to each figure. In this example, the [stat](stats.md#given-days) counts the orders of the period and compares them with as many days before, and the line shows each day:

```rs title="src/admin/widgets/sales_overview.rs"
async fn content(
    context: &Context<'_, Self>,
) -> laravel::Result<StatsOverviewWidget> {
    let (from, to) = context.filters().days()?;
    let orders = context.scope::<Order>(Order::query());
    let days = Trend::of(orders.clone(), Order::placed_at)
        .per(Interval::Day)
        .between(from, to)
        .count()
        .await?;
    let stat = Stat::of(orders)
        .label("Orders")
        .compare_between(Order::placed_at, from, to)
        .count()
        .await?
        .chart(days.iter().map(|day| day.aggregate));

    Ok(StatsOverviewWidget::new([stat]))
}
```

### Moving the filters into a dialog

If you have many filters, you may put them behind a **Filters** button by setting `HAS_FILTERS_IN_MODAL` to `true`. To remember what each user chose, set `SHOULD_PERSIST_FILTERS` to `true`. Both are off by default:

```rs title="src/admin/reports.rs" preview="A Reports dashboard with a Filters button in its header instead of the filter fields."
const HAS_FILTERS_IN_MODAL: bool = true;
const SHOULD_PERSIST_FILTERS: bool = true;
```

The button shows how many filters are set. On a phone, the filters are always behind this button.

If you remember the filters, a user who comes back sees their last choice. It's kept in their browser, for each tenant. Filters in the address always win.

## Adding buttons to the header

A dashboard may have [actions](../actions/index.md) in its header. For example, an admin may cancel the orders that nobody paid for:

```rs title="src/admin/reports.rs"
use halogen::action::PageAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::model::update;
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};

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
        let cancelled = update!(stale {
            status: OrderStatus::Cancelled
        })
        .await?;
        Ok(ActionResult::success(format!(
            "{cancelled} orders cancelled."
        )))
    }
}
```

:::warning
This action changes every order that matches, not only the ones the user may list. If your users have different [scopes](../users/authorization.md#scoping), apply the scope to the query before you update it.
:::

Then, add the action in the `header_actions` method:

```rs title="src/admin/reports.rs" preview="A Reports page with a Cancel unpaid orders button in its header, and a dialog that asks the user to confirm."
fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
    actions.add::<CancelUnpaidOrders>()
}
```

The user confirms before the action runs, because it calls `requires_confirmation`. Halogen also checks that they may open the dashboard and run the action.

## Adding widgets from the panel

Sometimes a widget comes from outside the dashboard, such as from a [plugin](../plugins/index.md). You may add it to the panel using `widget`, or `widget_with` to set options:

```rs title="src/admin/plugins/stock.rs"
pub fn stock(panel: Panel<User>) -> Panel<User> {
    panel
        .widget::<OrdersToPack>()
        .widget_with::<StockLevels>(|widget| {
            widget.visible_for(ReportPolicy::view_revenue)
        })
}
```

These widgets appear on the home dashboard, after its own. If the dashboard already has the same widget, the panel's is left out. They can't read filters. A panel without a home dashboard doesn't show them anywhere.

If you don't want one of them, you may leave it out of your dashboard using the `without` method:

```rs title="src/admin/dashboard.rs"
fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add::<ShopOverview>().without::<StockLevels>()
}
```

## Letting users arrange the dashboard

You may let each user arrange a dashboard for themselves. The header then has a **Customize** button, which lets the user drag the widgets into another order, change how wide each one is, remove the ones they don't need and add them back. Each change is saved at once. **Reset** brings back the dashboard that you declared.

With a keyboard or on a phone, the menu of each widget has the same choices.

The layout belongs to one user and one dashboard, so nobody else's page changes. In a panel with tenants, each tenant has its own. A widget that a policy hides from the user appears neither on the page nor among those to add.

Halogen keeps the layouts in your database. The installer writes the model and its migration when you pass `--dashboard-layouts`:

```sh
laravel halogen:install --dashboard-layouts
laravel migrate
```

Then turn the layouts on for your panel using `dashboard_layouts`. Pass it your model:

```rs title="src/admin/mod.rs"
pub fn dashboards(panel: Panel<User>) -> Panel<User> {
    panel
        .dashboard::<ShopDashboard>()
        .dashboard_layouts::<DashboardLayout>()
}
```

If you add a widget to your code later, it appears in the place where you declare it, for the users who have a layout too. If you rename one, its place and its width are lost.

### Offering a widget without showing it

Some widgets matter to a few people only. Use the `hidden_by_default` method to leave one out until a user adds it:

```rs title="src/admin/dashboard.rs"
fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets
        .add::<ShopOverview>()
        .add::<RevenuePerWeek>()
        .add_with::<OrdersByStatus>(|widget| widget.hidden_by_default())
}
```

The page loads no data for a widget that it leaves out. The panel doesn't start if nobody could add the widget, such as on a resource's page.

### Keeping a dashboard the same for everyone

If your team reads a dashboard together, everyone should see the same page. Set `HAS_LAYOUTS` to `false` on it:

```rs title="src/admin/reports.rs"
impl Dashboard for ReportsDashboard {
    type Filters = ();
    const HAS_LAYOUTS: bool = false;

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<RevenuePerWeek>()
    }
}
```

## Widgets on resource pages

You may also show widgets on the pages of a [resource](../resources/index.md). The `header_widgets` method puts them above the content, and `footer_widgets` puts them below. In this example, the list of products starts with the stock levels:

```rs title="src/admin/resources/products.rs" preview="Three stat cards, Active products showing 15, Low on stock showing 1 with Below 10 units, and Sold out showing 0."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{
    Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets,
};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// The active products, and how many of them are low on stock or sold out.
#[derive(Widget)]
pub struct StockLevels;

impl Widget for StockLevels {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let active = || {
            context
                .scope::<Product>(Product::query())
                .filter(Product::status.eq(ProductStatus::Active))
        };
        Ok(StatsOverviewWidget::new([
            Stat::of(active()).label("Active products").count().await?,
            Stat::of(active().filter(Product::stock.between(1, 9)))
                .label("Low on stock")
                .count()
                .await?
                .description("Below 10 units")
                .icon(Icon::TriangleExclamationPoint)
                .color(Color::Warning),
            Stat::of(active().filter(Product::stock.le(0)))
                .label("Sold out")
                .count()
                .await?
                .color(Color::Danger),
        ]))
    }
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<StockLevels>(|widget| widget.on(WidgetPage::Index))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).sortable().searchable()])
    }
}
```

By default, a widget appears on the list, the edit page and the view page. The `on` method limits it to the pages you name. Call it once for each page. The same widget can't be both above and below the content of one page.

Above a list, the charts are lower than on a dashboard, and a button hides the widgets to bring the records closer. The browser remembers each user's choice. Until someone chooses, the widgets show on a wide screen and wait behind the button on a phone.

### Showing figures for one record

On the edit and view pages, `record_key` returns the key of the record in the address. In this example, a widget shows what one customer has ordered:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{
    Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets,
};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

/// The orders a customer placed and what they spent, cancelled orders left out.
#[derive(Widget)]
pub struct CustomerOrders;

impl Widget for CustomerOrders {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let key = context.record_key().and_then(|key| key.parse::<i64>().ok());
        let Some(customer) = key else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::customer_id.eq(customer))
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        Ok(StatsOverviewWidget::new([
            Stat::of(paid()).label("Orders").count().await?,
            Stat::of(paid())
                .label("Spent")
                .sum(Order::total)
                .await?
                .money("USD"),
        ]))
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<CustomerOrders>(|widget| {
            widget.on(WidgetPage::Edit).on(WidgetPage::View)
        })
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required().max_length(255)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).sortable().searchable()])
    }
}
```

The key is text, so turn it into a number if your model uses one. If your resource uses a slug in the address, you receive the slug.

### Following the list

A widget above a list doesn't follow the search or the tab by itself. It reloads each time they change, and `table_query` tells you what the user chose. In this example, the total follows the **Pending** tab:

```rs title="src/admin/widgets/order_value.rs"
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::models::{Order, OrderStatus, User};

/// The value of the orders in the open tab.
#[derive(Widget)]
pub struct OrderValue;

impl Widget for OrderValue {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let mut orders = context.scope::<Order>(Order::query());
        let tab = context.table_query().and_then(|query| query.tab.as_deref());
        if tab == Some("pending") {
            orders = orders.filter(Order::status.eq(OrderStatus::Pending));
        }
        Ok(StatsOverviewWidget::new([Stat::of(orders)
            .label("Order value")
            .sum(Order::total)
            .await?
            .money("USD")]))
    }
}
```

You also receive the search, the filters and the sort. On a [nested resource](../resources/nested-resources.md), the scope already keeps to the records of the parent.

If a widget may be on several pages, `context.page()` tells you which one it is on. On a dashboard, it returns `None`.

### Setting options on a resource

The [options of a widget](index.md#available-methods) work here too. In this example, users who may create products see the stock levels, which reload every minute:

```rs title="src/admin/resources/products.rs"
use std::time::Duration;

fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add_with::<StockLevels>(|widget| {
        widget
            .on(WidgetPage::Index)
            .visible_for(ProductPolicy::create)
            .poll(Duration::from_secs(60))
    })
}
```

## Table widgets

If your team has to act on the records, show them in a table. A table widget uses the table of a resource, so you don't declare the columns again. You create one with `TableWidget::new` and the resource. In this example, the team packs the oldest orders first:

```rs title="src/admin/widgets/orders_to_pack.rs" preview="A table headed To pack with six processing orders, oldest first, each with a Mark as shipped button and a menu."
use halogen::table::SortDirection;
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// The paid orders that wait to be packed, oldest first, with the list's row actions.
#[derive(Widget)]
pub struct OrdersToPack;

impl Widget for OrdersToPack {
    type User = User;
    type Filters = ();
    type Content = TableWidget<OrderResource>;

    const HEADING: Option<&'static str> = Some("To pack");

    async fn content(
        _context: &Context<'_, Self>,
    ) -> laravel::Result<TableWidget<OrderResource>> {
        Ok(TableWidget::new()
            .tab("processing")
            .default_sort(Order::placed_at, SortDirection::Asc)
            .record_actions())
    }
}
```

The table keeps the scope of its resource, and only appears for users who may list the records.

The `record_actions` method adds the actions of each row. Without it, the table is for reading only. The buttons above the list, the bulk actions and the inline editing of cells don't come along.

**Open the list** above the table leads to the resource's list, with the tab, the search, the sort and the filters that the widget shows. It isn't there if the list can't show the same records, because the widget [changes the query](#choosing-the-records) or the resource has no list of its own.

Clicking a row opens the record's edit page, or its view page if the user may only view it. If the resource's table [sends its rows to another address](../tables/layout.md#choosing-what-a-click-does), the widget does the same.

After an action runs, the widget reloads and stays on the same page, sort and search. The badges in the menu are updated too.

To show the records by date instead, [put the resource's calendar on the dashboard](../tables/calendar.md#putting-a-calendar-on-a-dashboard).

### Choosing the columns

A widget often has less room than the list. The `columns` method chooses the columns, in the order you want them:

```rs title="src/admin/widgets/recent_orders.rs" preview="A table of orders with three columns, the order number, the total and the date."
TableWidget::<OrderResource>::new().columns((
    Order::number,
    Order::total,
    Order::placed_at,
))
```

### Choosing the records

To show only some of the records, change the query using the `scope` method. The user can't leave this selection. It needs a model, so a resource on a [custom data source](../resources/custom-data-sources.md) uses a filter instead:

```rs title="src/admin/widgets/large_orders.rs"
// The large orders, which the team checks before they ship.
TableWidget::<OrderResource>::new()
    .scope(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
```

If the selection is only a starting point, open one of the [tabs](../tables/tabs-and-saved-views.md) of the list instead, using the `tab` method:

```rs title="src/admin/widgets/pending_orders.rs"
TableWidget::<OrderResource>::new().tab("pending")
```

Or, set a [filter](../tables/filters.md) using `filter`, which takes its name and a value:

```rs title="src/admin/widgets/archived_products.rs"
TableWidget::<ProductResource>::new().filter("status", "archived")
```

The user may choose another tab. When they change or clear a filter, all the filters that you set here are replaced.

### Sorting the records

The table starts with the sort of the list. You may choose another using the `default_sort` method. The column must be sortable:

```rs title="src/admin/widgets/largest_orders.rs"
TableWidget::<OrderResource>::new()
    .default_sort(Order::total, SortDirection::Desc)
```

### Limiting the rows

You may set the number of rows on each page using the `per_page` method. A size that the resource doesn't offer joins the others, but it can't be larger than the table's [selection limit](../tables/sorting-and-pagination.md#limiting-bulk-selection):

```rs title="src/admin/widgets/orders.rs"
TableWidget::<OrderResource>::new().per_page(10)
```

For a short list, such as the last five orders, use the `limit` method:

```rs title="src/admin/widgets/latest_orders.rs" preview="A table headed Latest orders with the five newest orders and no pager."
TableWidget::<OrderResource>::new()
    .default_sort(Order::placed_at, SortDirection::Desc)
    .limit(5)
```

There is no pager below it. If the table has a summary, it still covers every matching record, not only the rows you see.

To keep the size of the page and only remove the pager, use the `without_pagination` method:

```rs title="src/admin/widgets/orders.rs"
TableWidget::<OrderResource>::new().without_pagination()
```

### Leaving out the search

A short list rarely needs a search. To remove the search box and the searches of the columns, use the `without_search` method:

```rs title="src/admin/widgets/last_orders.rs"
TableWidget::<OrderResource>::new()
    .limit(5)
    .without_search()
```

### Several tables on one page

Each table has its own search, sort, filters and page in the address, such as `orders-to-pack[page]=2`. Two tables on one dashboard don't change each other, and a shared link opens both as they were.

## Available methods

### Dashboard

These methods describe the page.

| Option | Method | Does |
|---|---|---|
| Registration | `Panel::dashboard` | Adds a dashboard to the panel. |
| Address | `SLUG` | Sets the slug. An empty one is the home page. |
| Title | `title` | Names the page. |
| Widgets | `widgets` | Lists the widgets, in order. |
| Access | `authorize` | Decides who may open the page. |
| Name of the check | `OWNER` | Lets `authorize_with` answer the check. |

| Menu name | `navigation_label` | Sets another name in the menu. |
| Menu icon | `NAVIGATION_ICON` | Sets the icon. |
| Open icon | `NAVIGATION_ACTIVE_ICON` | Sets the icon while the page is open. |
| Menu group | `navigation_group` | Puts the item in a group. |
| Menu parent | `NAVIGATION_PARENT_ITEM` | Places the item under another. |
| Menu position | `NAVIGATION_SORT` | Orders the item, lowest first. |
| No menu item | `SHOULD_REGISTER_NAVIGATION` | Leaves the item out and keeps the page. |
| Cluster | `CLUSTER` | Moves the page into a cluster. |
| Columns | `columns` | Sets the columns of the grid. |
| Filters | `Filters`, `filters` | Adds a form that all widgets read. |
| Filters in a dialog | `HAS_FILTERS_IN_MODAL` | Moves the form behind a button. |
| Remembered filters | `SHOULD_PERSIST_FILTERS` | Restores the user's last filters. |
| Header | `header_actions` | Adds actions to the header. |
| Without a panel's widget | `Widgets::without` | Leaves out a widget that the panel adds. |
| Panel's widgets | `Panel::widget`, `widget_with` | Adds widgets to the home dashboard. |

| Layouts of the users | `Panel::dashboard_layouts` | Lets each user arrange the dashboards. |
| One layout for all | `HAS_LAYOUTS` | Keeps the dashboard as you declared it. |
| Home address | `Panel::home_url`, `home_url_with` | Opens another page first. |

### Placing a widget

These methods set where a widget goes and how wide it is.

| Option | Method | Does |
|---|---|---|
| Width | `column_span` | Sets the columns the widget takes. |
| Whole row | `column_span_full` | Takes the row at every size. |
| Left out | `hidden_by_default` | Leaves the widget out until a user adds it. |
| Small screens | `visible_from` | Hides the widget until the grid is wide enough. |
| Resource pages | `header_widgets`, `footer_widgets` | Shows widgets above or below the content. |
| Chosen pages | `on` | Limits the widget to some of the pages. |

### Table widget

These methods choose what a table widget shows.

| Option | Method | Does |
|---|---|---|
| Table | `TableWidget::new` | Shows the table of a resource. |
| Row actions | `record_actions` | Adds the actions of each row. |
| Columns | `columns` | Chooses the columns and their order. |
| Records | `scope` | Narrows the records for good. |
| Tab | `tab` | Opens a tab to start with. |
| Filter | `filter` | Sets a filter to start with. |
| Sort | `default_sort` | Sets the sort to start with. |
| Page size | `per_page` | Sets the rows on each page. |
| Limit | `limit` | Shows the first rows, without a pager. |
| No search | `without_search` | Removes the search box and the searches of the columns. |
| No pager | `without_pagination` | Shows the first page, without a pager. |
