//! The samples of docs/widgets/dashboards.md.

pub mod arrange_grid {
    //#region widgets/dashboards/2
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
    //#endregion widgets/dashboards/2
}

pub mod size_widgets {
    use halogen::schema::ColumnSpan;
    use halogen::widgets::{Columns, ContainerSize, Responsive, Widgets};

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
    use crate::models::User;

    //#region widgets/dashboards/responsive-spans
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
    //#endregion widgets/dashboards/responsive-spans
}

pub mod add_authorized_reports_page {
    //#region widgets/dashboards/3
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
    //#endregion widgets/dashboards/3
}

pub mod register_dashboards {
    use halogen::Panel;

    use crate::admin::dashboard::ShopDashboard;
    use crate::models::User;

    use super::add_authorized_reports_page::ReportsDashboard;

    //#region widgets/dashboards/register
    pub fn dashboards(panel: Panel<User>) -> Panel<User> {
        panel
            .dashboard::<ShopDashboard>()
            .dashboard::<ReportsDashboard>()
    }
    //#endregion widgets/dashboards/register
}

pub mod report_filters {
    //#region widgets/dashboards/4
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
    //#endregion widgets/dashboards/4
}

pub mod stock_levels {
    use super::report_filters::ReportFilters;
    use crate::models::{Product, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

    #[derive(Widget)]
    pub struct StockLevels;

    impl Widget for StockLevels {
        type User = User;
        type Filters = ReportFilters;
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            //#region widgets/dashboards/filtered-stock
            let mut products = context.scope::<Product>(Product::query());
            if let Some(id) = context.filters().category_id {
                products = products.filter(Product::category_id.eq(id));
            }
            //#endregion widgets/dashboards/filtered-stock
            Ok(StatsOverviewWidget::new([
                Stat::of(products.clone())
                    .label("Units in stock")
                    .sum(Product::stock)
                    .await?,
                Stat::of(products.filter(Product::stock.eq(0)))
                    .label("Sold out")
                    .count()
                    .await?,
            ]))
        }
    }
}

pub mod filtered_reports {
    use super::daily_revenue::DailyRevenue;
    use super::report_filters::ReportFilters;
    use super::stock_levels::StockLevels;

    //#region widgets/dashboards/5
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
    //#endregion widgets/dashboards/5
}

pub mod sales_filters {
    //#region widgets/dashboards/period-filters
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
    //#endregion widgets/dashboards/period-filters
}

pub mod sales_dashboard {
    use super::sales_filters::SalesFilters;
    use super::sales_overview::SalesOverview;
    use halogen::form::{Form, Select};
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::models::User;

    pub struct SalesDashboard;

    impl PanelPage for SalesDashboard {
        type User = User;
        const SLUG: &'static str = "sales";

        fn title() -> Label {
            "Sales".into()
        }
    }

    impl Dashboard for SalesDashboard {
        type Filters = SalesFilters;

        //#region widgets/dashboards/period-select
        fn filters(form: Form<SalesFilters>) -> Form<SalesFilters> {
            form.components((Select::new(SalesFilters::period)
                .enum_options()
                .label("Period")
                .placeholder("Last 30 days"),))
        }
        //#endregion widgets/dashboards/period-select

        fn widgets(widgets: Widgets<User, SalesFilters>) -> Widgets<User, SalesFilters> {
            widgets.add::<SalesOverview>()
        }
    }
}

pub mod sales_overview {
    use super::sales_filters::SalesFilters;
    use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};

    use crate::models::{Order, User};

    #[derive(Widget)]
    pub struct SalesOverview;

    impl Widget for SalesOverview {
        type User = User;
        type Filters = SalesFilters;
        type Content = StatsOverviewWidget;

        //#region widgets/dashboards/period-stat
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
        //#endregion widgets/dashboards/period-stat
    }
}

pub mod filter_options {
    use super::report_filters::ReportFilters;
    use halogen::form::Form;
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};
    use laravel::auth::Access;

    use crate::models::User;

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

        //#region widgets/dashboards/filters-in-modal
        const HAS_FILTERS_IN_MODAL: bool = true;
        const SHOULD_PERSIST_FILTERS: bool = true;
        //#endregion widgets/dashboards/filters-in-modal

        async fn authorize(user: &User) -> laravel::Result<Access> {
            super::filtered_reports::ReportsDashboard::authorize(user).await
        }

        fn filters(form: Form<ReportFilters>) -> Form<ReportFilters> {
            super::filtered_reports::ReportsDashboard::filters(form)
        }

        fn widgets(
            widgets: Widgets<User, ReportFilters>,
        ) -> Widgets<User, ReportFilters> {
            super::filtered_reports::ReportsDashboard::widgets(widgets)
        }
    }
}

pub mod daily_revenue {
    //#region widgets/dashboards/6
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
    //#endregion widgets/dashboards/6
}

pub mod add_header_actions {
    use halogen::action::PageActions;
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    pub struct ReportsDashboard;

    impl PanelPage for ReportsDashboard {
        type User = User;
        const SLUG: &'static str = "reports";

        fn title() -> Label {
            "Reports".into()
        }
    }

    //#region widgets/dashboards/7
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
    //#endregion widgets/dashboards/7

    use crate::admin::widgets::RevenuePerWeek;

    impl Dashboard for ReportsDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add::<RevenuePerWeek>()
        }

        //#region widgets/dashboards/owner
        const OWNER: &'static str = "ReportsDashboard";

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(user.is_admin().into())
        }
        //#endregion widgets/dashboards/owner

        //#region widgets/dashboards/8
        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<CancelUnpaidOrders>()
        }
        //#endregion widgets/dashboards/8
    }
}

pub mod panel_widgets {
    use halogen::Panel;
    use halogen::widgets::Widgets;

    use crate::admin::widgets::ShopOverview;
    use crate::models::User;
    use crate::policies::ReportPolicy;

    use super::orders_to_pack::OrdersToPack;
    use super::register_list_summary::StockLevels;

    //#region widgets/dashboards/panel-widget
    pub fn stock(panel: Panel<User>) -> Panel<User> {
        panel
            .widget::<OrdersToPack>()
            .widget_with::<StockLevels>(|widget| {
                widget.visible_for(ReportPolicy::view_revenue)
            })
    }
    //#endregion widgets/dashboards/panel-widget

    //#region widgets/dashboards/without-panel-widget
    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<ShopOverview>().without::<StockLevels>()
    }
    //#endregion widgets/dashboards/without-panel-widget
}

pub mod let_users_arrange {
    use halogen::Panel;
    use halogen::widgets::Widgets;
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    use crate::admin::dashboard::ShopDashboard;
    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
    use crate::models::User;

    // As `halogen:install --dashboard-layouts` writes it.
    #[model(table = "dashboard_layouts")]
    #[derive(halogen::DashboardLayoutStore)]
    pub struct DashboardLayout {
        pub id: Ulid,
        pub user_id: i64,
        pub panel: String,
        pub dashboard: String,
        pub widgets: halogen::json::Value,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    //#region widgets/dashboards/layouts
    pub fn dashboards(panel: Panel<User>) -> Panel<User> {
        panel
            .dashboard::<ShopDashboard>()
            .dashboard_layouts::<DashboardLayout>()
    }
    //#endregion widgets/dashboards/layouts

    //#region widgets/dashboards/hidden-by-default
    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add::<ShopOverview>()
            .add::<RevenuePerWeek>()
            .add_with::<OrdersByStatus>(|widget| widget.hidden_by_default())
    }
    //#endregion widgets/dashboards/hidden-by-default
}

pub mod keep_one_layout {
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::User;

    pub struct ReportsDashboard;

    impl PanelPage for ReportsDashboard {
        type User = User;
        const SLUG: &'static str = "reports";

        fn title() -> Label {
            "Reports".into()
        }
    }

    //#region widgets/dashboards/without-layouts
    impl Dashboard for ReportsDashboard {
        type Filters = ();
        const HAS_LAYOUTS: bool = false;

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add::<RevenuePerWeek>()
        }
    }
    //#endregion widgets/dashboards/without-layouts
}

pub mod choose_another_home_destination {
    //#region widgets/dashboards/9
    use halogen::{Panel, ResourcePage};

    use crate::admin::resources::OrderResource;
    use crate::models::User;

    pub fn orders_home(panel: Panel<User>) -> Panel<User> {
        panel.home_url_with(|_user: &User| OrderResource::url(ResourcePage::Index))
    }
    //#endregion widgets/dashboards/9
}

pub mod register_list_summary {
    //#region widgets/dashboards/widgets-1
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
    //#endregion widgets/dashboards/widgets-1
}

pub mod compute_record_specific_figures {
    //#region widgets/dashboards/widgets-2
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
    //#endregion widgets/dashboards/widgets-2
}

pub mod follow_the_list {
    //#region widgets/dashboards/table-query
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
    //#endregion widgets/dashboards/table-query
}

pub mod set_audience_refreshes {
    use super::register_list_summary::StockLevels;
    use crate::models::{ProductPolicy, User};
    use halogen::widgets::{WidgetPage, Widgets};

    //#region widgets/dashboards/widgets-3
    use std::time::Duration;

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<StockLevels>(|widget| {
            widget
                .on(WidgetPage::Index)
                .visible_for(ProductPolicy::create)
                .poll(Duration::from_secs(60))
        })
    }
    //#endregion widgets/dashboards/widgets-3
}

pub mod orders_to_pack {
    //#region widgets/dashboards/table-widgets-1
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
    //#endregion widgets/dashboards/table-widgets-1
}

pub mod columns {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::widgets::TableWidget;
    pub fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-2
        TableWidget::<OrderResource>::new().columns((
            Order::number,
            Order::total,
            Order::placed_at,
        ))
        //#endregion widgets/dashboards/table-widgets-2
    }
}

pub mod query_narrowing {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::widgets::TableWidget;
    use laravel::numeric::Decimal;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-3
        // The large orders, which the team checks before they ship.
        TableWidget::<OrderResource>::new()
            .scope(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
        //#endregion widgets/dashboards/table-widgets-3
    }
}

pub mod tab_defaults {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-4
        TableWidget::<OrderResource>::new().tab("pending")
        //#endregion widgets/dashboards/table-widgets-4
    }
}

pub mod sort_defaults {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-5
        TableWidget::<OrderResource>::new()
            .default_sort(Order::total, SortDirection::Desc)
        //#endregion widgets/dashboards/table-widgets-5
    }
}

pub mod page_size {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-6
        TableWidget::<OrderResource>::new().per_page(10)
        //#endregion widgets/dashboards/table-widgets-6
    }
}

pub mod record_limits {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    pub fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-7
        TableWidget::<OrderResource>::new()
            .default_sort(Order::placed_at, SortDirection::Desc)
            .limit(5)
        //#endregion widgets/dashboards/table-widgets-7
    }
}

pub mod filter_defaults {
    use crate::admin::resources::ProductResource;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<ProductResource> {
        //#region widgets/dashboards/table-filter
        TableWidget::<ProductResource>::new().filter("status", "archived")
        //#endregion widgets/dashboards/table-filter
    }
}

pub mod last_orders {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::TableWidget;
    pub fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/without-search
        TableWidget::<OrderResource>::new()
            .limit(5)
            .without_search()
        //#endregion widgets/dashboards/without-search
    }
}

pub mod first_page {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/without-pagination
        TableWidget::<OrderResource>::new().without_pagination()
        //#endregion widgets/dashboards/without-pagination
    }
}
