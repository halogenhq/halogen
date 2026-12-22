//! The samples of docs/widgets/index.md.

pub mod compute_scoped_content {
    //#region widgets/index/write-a-widget-2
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
                Stat::of(with_status(OrderStatus::Pending))
                    .label("Pending")
                    .count()
                    .await?
                    .icon(Icon::Clock)
                    .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
                Stat::of(with_status(OrderStatus::Processing))
                    .label("Processing")
                    .count()
                    .await?
                    .icon(Icon::Package)
                    .url(ListUrl::<OrderResource>::new().tab("processing").url()?),
            ]))
        }
    }
    //#endregion widgets/index/write-a-widget-2
}

pub mod personal_heading {
    use crate::models::User;
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct OrdersToShip;
    impl Widget for OrdersToShip {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                Stat::new("Pending", 7),
                Stat::new("Processing", 6),
            ]))
        }
        //#region widgets/index/write-a-widget-3
        const DESCRIPTION: Option<&'static str> =
            Some("Orders that haven't left the warehouse.");

        fn heading(context: &Context<'_, Self>) -> Option<String> {
            Some(format!("To ship, {}", context.user().name))
        }
        //#endregion widgets/index/write-a-widget-3
    }
}

pub mod declare_stable_name {
    use crate::models::User;
    use halogen::widgets::{Context, StatsOverviewWidget};
    //#region widgets/index/write-a-widget-4
    use halogen::widgets::Widget;

    #[derive(Widget)]
    #[widget(name = "orders-to-ship")]
    pub struct ShippingQueue;
    //#endregion widgets/index/write-a-widget-4
    impl Widget for ShippingQueue {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
    }
}

pub mod restrict_audience {
    //#region widgets/index/write-a-widget-6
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
    //#endregion widgets/index/write-a-widget-6
}

pub mod keep_content_current {
    use super::compute_scoped_content::OrdersToShip;

    //#region widgets/index/write-a-widget-7
    use std::time::Duration;

    use halogen::widgets::Widgets;

    use crate::models::{Order, User};

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<OrdersToShip>(|widget| {
            widget.live::<Order>().poll(Duration::from_secs(60))
        })
    }
    //#endregion widgets/index/write-a-widget-7
}

pub mod cache_expensive_queries {
    //#region widgets/index/write-a-widget-8
    use halogen::widgets::Widgets;
    use laravel::time::ToSpan;

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::User;

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<RevenuePerWeek>(|widget| widget.cache(10.minutes(), 1.hour()))
    }
    //#endregion widgets/index/write-a-widget-8
}

pub mod reserve_space {
    //#region widgets/index/placeholder-height
    use halogen::widgets::Widgets;

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::User;

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<RevenuePerWeek>(|widget| widget.placeholder_height(400))
    }
    //#endregion widgets/index/placeholder-height
}

pub mod custom_display {
    //#region widgets/index/custom-widget
    use halogen::widgets::{Context, CustomWidget, Widget};
    use serde::Serialize;

    use crate::models::{Order, OrderStatus, User};

    /// What the `PackingLine` component receives.
    #[derive(Serialize)]
    pub struct PackingLineData {
        pending: u64,
        processing: u64,
    }

    impl CustomWidget for PackingLineData {
        const COMPONENT: &'static str = "PackingLine";
        const WHEN_VISIBLE: bool = true;
    }

    #[derive(Widget)]
    pub struct PackingLine;

    impl Widget for PackingLine {
        type User = User;
        type Filters = ();
        type Content = PackingLineData;

        const HEADING: Option<&'static str> = Some("Packing line");

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<PackingLineData> {
            let with_status = |status: OrderStatus| {
                context
                    .scope::<Order>(Order::query())
                    .filter(Order::status.eq(status))
            };
            Ok(PackingLineData {
                pending: with_status(OrderStatus::Pending).count().await?,
                processing: with_status(OrderStatus::Processing).count().await?,
            })
        }
    }
    //#endregion widgets/index/custom-widget
}
