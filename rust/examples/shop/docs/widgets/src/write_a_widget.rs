//! The samples of docs/rust/widgets/write-a-widget.md.

pub mod compute_scoped_content {
    //#region widgets/write-a-widget/2
    use halogen::Icon;
    use halogen::widgets::{Context, ListUrl, Stat, StatsOverviewWidget, Widget};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    /// The orders that wait to leave the warehouse, each figure a link to its tab of the
    /// list.
    #[derive(Widget)]
    pub struct OrdersToShip;

    impl Widget for OrdersToShip {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        const HEADING: Option<&'static str> = Some("To ship");

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let with_status = |status: OrderStatus| {
                context
                    .scope::<Order>(Order::query())
                    .filter(Order::status.eq(status))
            };
            Ok(StatsOverviewWidget::new([
                Stat::count::<Order>()
                    .query(with_status(OrderStatus::Pending))
                    .label("Pending")
                    .await?
                    .icon(Icon::Clock)
                    .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
                Stat::count::<Order>()
                    .query(with_status(OrderStatus::Processing))
                    .label("Processing")
                    .await?
                    .icon(Icon::Package)
                    .url(ListUrl::<OrderResource>::new().tab("processing").url()?),
            ]))
        }
    }
    //#endregion widgets/write-a-widget/2
}

pub mod compute_scoped_content_2 {
    use crate::models::User;
    use halogen::widgets::{Context, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct OrdersToShip;
    impl Widget for OrdersToShip {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
        //#region widgets/write-a-widget/3
        fn heading(context: &Context<'_, Self>) -> Option<String> {
            Some(format!("To ship, {}", context.user().name))
        }
        //#endregion widgets/write-a-widget/3
    }
}

pub mod declare_stable_name {
    use crate::models::User;
    use halogen::widgets::{Context, StatsOverviewWidget};
    //#region widgets/write-a-widget/4
    use halogen::widgets::Widget;

    #[derive(Widget)]
    #[widget(name = "orders-to-ship")]
    pub struct ShippingQueue;
    //#endregion widgets/write-a-widget/4
    impl Widget for ShippingQueue {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
    }
}

pub mod restrict_audience_2 {
    //#region widgets/write-a-widget/6
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
    use crate::models::User;
    use crate::policies::ReportPolicy;

    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
                .add_with::<ShopOverview>(|widget| {
                    widget.eager().visible_for(ReportPolicy::view_revenue)
                })
                .add_with::<RevenuePerWeek>(|widget| {
                    widget.visible_for(ReportPolicy::view_revenue)
                })
                .add::<OrdersByStatus>()
        }
    }
    //#endregion widgets/write-a-widget/6
}

pub mod keep_content_current {
    //#region widgets/write-a-widget/7
    use std::time::Duration;

    use halogen::widgets::{Context, StatsOverviewWidget, Widget, Widgets};

    use crate::models::{Order, User};

    #[derive(Widget)]
    pub struct OrdersToShip;
    impl Widget for OrdersToShip {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<OrdersToShip>(|widget| {
            widget.live::<Order>().poll(Duration::from_secs(60))
        })
    }
    //#endregion widgets/write-a-widget/7
}

pub mod cache_expensive_queries {
    //#region widgets/write-a-widget/8
    use halogen::widgets::Widgets;
    use laravel::time::ToSpan;

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::User;

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<RevenuePerWeek>(|widget| widget.cache(10.minutes(), 1.hour()))
    }
    //#endregion widgets/write-a-widget/8
}

pub mod place_content_beside_records {
    //#region widgets/write-a-widget/9
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::{WidgetPage, Widgets};

    use crate::admin::widgets::OrdersByStatus;
    use crate::models::{Order, OrderPolicy, User};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
        fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<OrdersByStatus>(|widget| widget.on(WidgetPage::Index))
        }
    }
    //#endregion widgets/write-a-widget/9
}
