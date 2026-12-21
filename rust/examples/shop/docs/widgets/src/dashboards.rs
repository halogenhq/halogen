//! The samples of docs/widgets/dashboards.md.

pub mod arrange_grid {
    use halogen::widgets::{Columns, ContainerSize, Responsive};
    struct ShopDashboard;
    impl ShopDashboard {
        //#region widgets/dashboards/2
        fn columns() -> Columns {
            Responsive::new(1).from(ContainerSize::Xl3, 3).into()
        }
        //#endregion widgets/dashboards/2
    }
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

pub mod report_filters {
    //#region widgets/dashboards/4
    use laravel::time::{ToSpan, civil, today};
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
            let to = self.to.unwrap_or_else(today);
            let from = match self.from {
                Some(from) => from.min(to),
                None => to.checked_sub(29.days())?,
            };
            Ok((from, to))
        }
    }
    //#endregion widgets/dashboards/4
}

pub mod filtered_reports {
    use super::daily_revenue::DailyRevenue;
    use super::report_filters::ReportFilters;
    use crate::models::Product;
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
            let mut products = context.scope::<Product>(Product::query());
            if let Some(id) = context.filters().category_id {
                products = products.filter(Product::category_id.eq(id));
            }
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

    //#region widgets/dashboards/5
    use halogen::form::{DateRangePicker, Form, Select};
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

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
    //#region widgets/dashboards/7
    use halogen::action::{PageAction, PageActions};
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Action, ActionDefinition, ActionResult, Dashboard, Icon, PanelPage};
    use laravel::auth::Access;
    use laravel::model::update;
    use laravel::time::ToSpan;

    use crate::models::{Order, OrderStatus, User};

    pub struct ReportsDashboard;
    impl PanelPage for ReportsDashboard {
        type User = User;
        const SLUG: &'static str = "reports";
        fn title() -> Label {
            "Reports".into()
        }
    }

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

    impl Dashboard for ReportsDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }

        //#region widgets/dashboards/8
        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<CancelUnpaidOrders>()
        }
        //#endregion widgets/dashboards/8
    }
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
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).sortable().searchable(),))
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
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }
    //#endregion widgets/dashboards/widgets-2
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
    fn table() -> TableWidget<OrderResource> {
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
            .query_with(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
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
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/dashboards/table-widgets-7
        TableWidget::<OrderResource>::new()
            .default_sort(Order::placed_at, SortDirection::Desc)
            .limit(5)
        //#endregion widgets/dashboards/table-widgets-7
    }
}
