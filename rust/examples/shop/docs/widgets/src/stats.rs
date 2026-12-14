//! The samples of docs/rust/widgets/stats.md.

pub mod usage {
    //#region widgets/stats/1
    use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
    use halogen::{Color, Icon};

    use crate::models::{Order, OrderStatus, User};

    /// The last 30 days' revenue and orders, against the 30 days before.
    #[derive(Widget)]
    pub struct ShopOverview;

    impl Widget for ShopOverview {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let paid = || {
                context
                    .scope::<Order>(Order::query())
                    .filter(Order::status.ne(OrderStatus::Cancelled))
            };
            let revenue = Trend::sum(paid(), Order::placed_at, Order::total)
                .per(Interval::Day)
                .last(30)
                .await?;

            Ok(StatsOverviewWidget::new([
                Stat::sum(Order::total)
                    .query(paid())
                    .label("Revenue")
                    .compare_previous(Order::placed_at, 30)
                    .await?
                    .money("USD")
                    .icon(Icon::DollarSign)
                    .chart_color(Color::Success)
                    .chart(revenue.iter().map(|day| day.aggregate)),
                Stat::count::<Order>()
                    .query(paid())
                    .label("New orders")
                    .compare_previous(Order::placed_at, 30)
                    .await?
                    .icon(Icon::ShoppingCart),
            ]))
        }
    }
    //#endregion widgets/stats/1
}

pub mod cards {
    use halogen::widgets::{Stat, StatsOverviewWidget};
    pub fn overview() -> StatsOverviewWidget {
        //#region widgets/stats/2
        StatsOverviewWidget::new([
            Stat::new("Warehouses", 2),
            Stat::new("Carrier", "Parcelway"),
        ])
        //#endregion widgets/stats/2
    }
}

pub mod empty_content {
    //#region widgets/stats/3
    use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
    use halogen::{Icon, ResourcePage};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

    /// What the customer whose page shows it has spent.
    #[derive(Widget)]
    pub struct CustomerSpend;

    impl Widget for CustomerSpend {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let Some(key) = context.record_key() else {
                return Ok(StatsOverviewWidget::new([]));
            };
            let customer_id: i64 = key.parse()?;
            let orders = context
                .scope::<Order>(Order::query())
                .filter(Order::customer_id.eq(customer_id));
            if orders.clone().count().await? == 0 {
                return Ok(StatsOverviewWidget::new([]).empty_state(
                    EmptyState::new("No orders yet")
                        .description("What the customer spends shows here.")
                        .icon(Icon::ShoppingCart)
                        .action("New order", OrderResource::url(ResourcePage::Create)?),
                ));
            }
            Ok(StatsOverviewWidget::new([
                Stat::count::<Order>()
                    .query(orders.clone())
                    .label("Orders")
                    .await?,
                Stat::sum(Order::total)
                    .query(orders)
                    .label("Spent")
                    .await?
                    .money("USD"),
            ]))
        }
    }
    //#endregion widgets/stats/3
}

pub mod supplied_values {
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/4
        Stat::new("Carrier", "Parcelway")
        //#endregion widgets/stats/4
    }
}

pub mod counts {
    use crate::models::{Customer, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/5
                Stat::count::<Customer>()
                    .query(context.scope::<Customer>(Customer::query()))
                    .await?,
                //#endregion widgets/stats/5
            ]))
        }
    }
}

pub mod numeric_aggregates {
    use crate::models::{Order, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let orders = || context.scope::<Order>(Order::query());
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/6
                Stat::avg(Order::total)
                    .query(orders())
                    .label("Average order")
                    .await?
                    .money("USD"),
                Stat::max(Order::total)
                    .query(orders())
                    .label("Largest order")
                    .await?
                    .money("USD"),
                //#endregion widgets/stats/6
            ]))
        }
    }
}

pub mod record_scope {
    use crate::models::{Product, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/7
                Stat::count::<Product>()
                    .query(
                        context
                            .scope::<Product>(Product::query())
                            .filter(Product::stock.eq(0)),
                    )
                    .label("Out of stock")
                    .await?,
                //#endregion widgets/stats/7
            ]))
        }
    }
}

pub mod period_comparisons {
    use crate::models::{Customer, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/8
                Stat::count::<Customer>()
                    .query(context.scope::<Customer>(Customer::query()))
                    .label("New customers")
                    .compare_previous(Customer::created_at, 30)
                    .await?,
                //#endregion widgets/stats/8
            ]))
        }
    }
}

pub mod money {
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/9
        Stat::new("Shipping, this month", 1250.5).money("USD")
        //#endregion widgets/stats/9
    }
}

pub mod icons {
    use halogen::Icon;
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/10
        Stat::new("Customers", 60).icon(Icon::Users)
        //#endregion widgets/stats/10
    }
}

pub mod descriptions {
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/11
        Stat::new("Returns", 4).description("Last 30 days")
        //#endregion widgets/stats/11
    }
}

pub mod sparklines {
    use crate::models::{Order, User};
    use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            //#region widgets/stats/12
            let orders = context.scope::<Order>(Order::query());
            let days = Trend::count(orders.clone(), Order::placed_at)
                .per(Interval::Day)
                .last(30)
                .await?;
            let stat = Stat::count::<Order>()
                .query(orders)
                .await?
                .chart(days.iter().map(|day| day.aggregate));
            //#endregion widgets/stats/12
            Ok(StatsOverviewWidget::new([stat]))
        }
    }
}

pub mod colors {
    use halogen::Color;
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/13
        Stat::new("Returns", 4)
            .description("Up from 1")
            .color(Color::Danger)
        //#endregion widgets/stats/13
    }
}

pub mod links {
    //#region widgets/stats/14
    use halogen::widgets::Stat;

    pub fn stat() -> Stat {
        Stat::new("Pending", 12).url("/admin/orders?tab=pending")
    }
    //#endregion widgets/stats/14
}

pub mod links_2 {
    use crate::admin::resources::{OrderResource, ProductResource};
    use crate::models::Product;
    use halogen::widgets::{ListUrl, Stat};
    fn stats() -> laravel::Result<[Stat; 2]> {
        Ok([
            //#region widgets/stats/15
            Stat::new("Pending", 12)
                .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
            Stat::new("Archived", 3).url(
                ListUrl::<ProductResource>::new()
                    .filter(Product::status, "archived")
                    .url()?,
            ),
            //#endregion widgets/stats/15
        ])
    }
}
