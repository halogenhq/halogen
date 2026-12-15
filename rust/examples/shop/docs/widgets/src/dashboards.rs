//! The samples of docs/rust/widgets/dashboards.md.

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
        const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
        const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
            Some(&Department::Sales);
        const NAVIGATION_SORT: Option<i32> = Some(3);

        fn title() -> Label {
            "Reports".into()
        }
    }

    impl Dashboard for ReportsDashboard {
        type Filters = ();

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
    //#endregion widgets/dashboards/3
}

pub mod filter_widgets {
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

pub mod filter_widgets_2 {
    //#region widgets/dashboards/5
    use halogen::form::{DateRangePicker, Form, Select};
    use halogen::i18n::Label;
    use halogen::widgets::{ChartWidget, Context, Widget, Widgets};
    use halogen::{Dashboard, PanelPage};
    use laravel::time::civil;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, User};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ReportFilters {
        pub from: Option<civil::Date>,
        pub to: Option<civil::Date>,
        pub category_id: Option<i64>,
    }
    #[derive(Widget)]
    pub struct DailyRevenue;
    impl Widget for DailyRevenue {
        type User = User;
        type Filters = ReportFilters;
        type Content = ChartWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            Ok(ChartWidget::line())
        }
    }
    #[derive(Widget)]
    pub struct StockLevels;
    impl Widget for StockLevels {
        type User = User;
        type Filters = ReportFilters;
        type Content = ChartWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            Ok(ChartWidget::line())
        }
    }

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

pub mod filter_widgets_3 {
    //#region widgets/dashboards/6
    use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
    use laravel::time::{ToSpan, civil, today};
    use serde::{Deserialize, Serialize};

    use crate::models::{Order, OrderStatus, User};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ReportFilters {
        pub from: Option<civil::Date>,
        pub to: Option<civil::Date>,
        pub category_id: Option<i64>,
    }
    impl ReportFilters {
        pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
            let to = self.to.unwrap_or_else(today);
            Ok((self.from.unwrap_or(to.checked_sub(29.days())?), to))
        }
    }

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
    impl Dashboard for ReportsDashboard {
        type Filters = ();
        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }
        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<CancelUnpaidOrders>()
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
}

pub mod add_header_actions_2 {
    use crate::models::User;
    use halogen::action::{PageAction, PageActions};
    use halogen::i18n::Label;
    use halogen::widgets::Widgets;
    use halogen::{Action, ActionDefinition, ActionResult, Dashboard, PanelPage};
    use laravel::auth::Access;
    pub struct ReportsDashboard;
    impl PanelPage for ReportsDashboard {
        type User = User;
        const SLUG: &'static str = "reports";
        fn title() -> Label {
            "Reports".into()
        }
    }
    #[derive(Action)]
    pub struct CancelUnpaidOrders;
    impl PageAction<ReportsDashboard> for CancelUnpaidOrders {
        type Input = ();
        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
        }
        async fn authorize(_: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(_: &User, _: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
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
    use halogen_react::React;

    use crate::admin::resources::OrderResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .home_url_with(|_user: &User| OrderResource::url(ResourcePage::Index))
    }
    //#endregion widgets/dashboards/9
}
