//! The samples of docs/widgets/stats.md.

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
            let revenue = Trend::of(paid(), Order::placed_at)
                .per(Interval::Day)
                .last(30)
                .sum(Order::total)
                .await?;

            Ok(StatsOverviewWidget::new([
                Stat::of(paid())
                    .label("Revenue")
                    .compare_previous(Order::placed_at, 30)
                    .sum(Order::total)
                    .await?
                    .money("USD")
                    .icon(Icon::DollarSign)
                    .chart_color(Color::Success)
                    .chart(revenue.iter().map(|day| day.aggregate)),
                Stat::of(paid())
                    .label("New orders")
                    .compare_previous(Order::placed_at, 30)
                    .count()
                    .await?
                    .icon(Icon::ShoppingCart),
            ]))
        }
    }
    //#endregion widgets/stats/1
}

pub mod cards {
    //#region widgets/stats/2
    use halogen::widgets::{Stat, StatsOverviewWidget};
    pub fn overview() -> StatsOverviewWidget {
        StatsOverviewWidget::new([
            Stat::new("Warehouses", 2),
            Stat::new("Carrier", "Parcelway"),
        ])
    }
    //#endregion widgets/stats/2
}

pub mod empty_overview {
    use halogen::Icon;
    use halogen::widgets::{EmptyState, StatsOverviewWidget};
    pub fn overview() -> StatsOverviewWidget {
        //#region widgets/stats/empty-state
        StatsOverviewWidget::new([]).empty_state(
            EmptyState::new("No orders yet")
                .description("What the customer spends shows here.")
                .icon(Icon::ShoppingCart)
                .action("New order", "/admin/orders/create"),
        )
        //#endregion widgets/stats/empty-state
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
                Stat::of(orders.clone()).label("Orders").count().await?,
                Stat::of(orders)
                    .label("Spent")
                    .sum(Order::total)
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

pub mod formatted_values {
    use halogen::widgets::{Formatted, Stat};
    use laravel::time::ToSpan;
    pub fn stats() -> [Stat; 2] {
        //#region widgets/stats/formatted-values
        [
            Stat::new("Product images", Formatted::bytes(1_250_000_000)),
            Stat::new("Time to ship", Formatted::duration(31.hours())),
        ]
        //#endregion widgets/stats/formatted-values
    }
}

pub mod dates {
    use halogen::widgets::{Formatted, Stat};
    use laravel::time::Timestamp;
    pub fn stats(stocktake: Timestamp, pickup: Timestamp) -> [Stat; 2] {
        //#region widgets/stats/dates
        [
            Stat::new("Last stocktake", Formatted::date(stocktake)),
            Stat::new("Next pickup", Formatted::date_time(pickup)),
        ]
        //#endregion widgets/stats/dates
    }
}

pub mod elapsed_time {
    use halogen::widgets::{Formatted, Stat};
    use laravel::time::Timestamp;
    pub fn stat(placed_at: Timestamp) -> Stat {
        //#region widgets/stats/since
        Stat::new("Last order", Formatted::since(placed_at))
        //#endregion widgets/stats/since
    }
}

pub mod counts {
    use crate::models::{Customer, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/5
                Stat::of(context.scope::<Customer>(Customer::query()))
                    .count()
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
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            //#region widgets/stats/6
            let orders = || context.scope::<Order>(Order::query());
            Ok(StatsOverviewWidget::new([
                Stat::of(orders())
                    .label("Average order")
                    .avg(Order::total)
                    .await?
                    .money("USD"),
                Stat::of(orders())
                    .label("Largest order")
                    .max(Order::total)
                    .await?
                    .money("USD"),
            ]))
            //#endregion widgets/stats/6
        }
    }
}

pub mod record_scope {
    use crate::models::{Product, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/7
                Stat::of(
                    context
                        .scope::<Product>(Product::query())
                        .filter(Product::stock.eq(0)),
                )
                .label("Out of stock")
                .count()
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
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/8
                Stat::of(context.scope::<Customer>(Customer::query()))
                    .label("New customers")
                    .compare_previous(Customer::created_at, 30)
                    .count()
                    .await?,
                //#endregion widgets/stats/8
            ]))
        }
    }
}

pub mod ranges {
    use crate::models::{Customer, User};
    use halogen::widgets::{Context, Stat, StatRange, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/ranges
                Stat::of(context.scope::<Customer>(Customer::query()))
                    .label("New customers")
                    .compare_previous(Customer::created_at, 30)
                    .ranges(
                        context,
                        [
                            StatRange::days(7),
                            StatRange::days(30),
                            StatRange::days(90),
                            StatRange::MonthToDate,
                            StatRange::YearToDate,
                        ],
                    )
                    .count()
                    .await?,
                //#endregion widgets/stats/ranges
            ]))
        }
    }
}

pub mod given_days {
    use crate::models::{Customer, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    use laravel::time::civil;
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            //#region widgets/stats/given-days
            let first = civil::date(2026, 11, 20);
            let last = civil::date(2026, 11, 30);

            let stat = Stat::of(context.scope::<Customer>(Customer::query()))
                .label("New customers during the sale")
                .compare_between(Customer::created_at, first, last)
                .count()
                .await?;
            //#endregion widgets/stats/given-days
            Ok(StatsOverviewWidget::new([stat]))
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

pub mod locales {
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/locale
        Stat::new("Shipping, Germany", 1250.5)
            .money("EUR")
            .locale("de-DE")
        //#endregion widgets/stats/locale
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

pub mod description_icons {
    use halogen::widgets::Stat;
    use halogen::{Color, Icon};
    pub fn stat() -> Stat {
        //#region widgets/stats/description-icon
        Stat::new("Orders", 318)
            .description("12 more than last month")
            .description_icon(Icon::TrendingUp)
            .description_color(Color::Success)
        //#endregion widgets/stats/description-icon
    }
}

pub mod description_values {
    use halogen::widgets::{Formatted, Stat};
    use laravel::time::Timestamp;
    pub fn stat(placed_at: Timestamp) -> Stat {
        //#region widgets/stats/description-values
        Stat::new("Orders today", 18)
            .description("The last one at :placed")
            .description_value("placed", Formatted::time(placed_at))
        //#endregion widgets/stats/description-values
    }
}

pub mod targets {
    use crate::models::{Order, User};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([
                //#region widgets/stats/targets
                Stat::of(context.scope::<Order>(Order::query()))
                    .label("Revenue, last 30 days")
                    .compare_previous(Order::placed_at, 30)
                    .sum(Order::total)
                    .await?
                    .money("USD")
                    .target(25_000),
                //#endregion widgets/stats/targets
            ]))
        }
    }
}

pub mod target_colors {
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/target-colors
        Stat::new("Shelves in use", 88)
            .target(100)
            .lower_is_better()
        //#endregion widgets/stats/target-colors
    }
}

pub mod thresholds {
    use halogen::Color;
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/thresholds
        Stat::new("Packed today", 34)
            .target(60)
            .color(Color::Danger)
            .thresholds([(50, Color::Warning), (90, Color::Success)])
        //#endregion widgets/stats/thresholds
    }
}

pub mod sparkline_points {
    use halogen::Color;
    use halogen::widgets::Stat;
    pub fn stat() -> Stat {
        //#region widgets/stats/sparkline
        Stat::new("Orders, last 7 days", 318)
            .chart([38.0, 41.0, 36.0, 44.0, 52.0, 49.0, 58.0])
            .chart_color(Color::Success)
        //#endregion widgets/stats/sparkline
    }
}

pub mod sparklines {
    use crate::models::{Order, User};
    use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
    #[derive(Widget)]
    pub struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            //#region widgets/stats/12
            let orders = context.scope::<Order>(Order::query());
            let days = Trend::of(orders.clone(), Order::placed_at)
                .per(Interval::Day)
                .last(30)
                .count()
                .await?;
            let stat = Stat::of(orders)
                .count()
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
    fn stats() -> laravel::Result<[Stat; 3]> {
        Ok([
            //#region widgets/stats/15
            Stat::new("Pending", 12)
                .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
            Stat::new("Archived", 3).url(
                ListUrl::<ProductResource>::new()
                    .filter(Product::status, "archived")
                    .url()?,
            ),
            Stat::new("Low on stock", 4).url(
                ListUrl::<ProductResource>::new()
                    .filter_named("low_stock", "true")
                    .url()?,
            ),
            //#endregion widgets/stats/15
        ])
    }
}
