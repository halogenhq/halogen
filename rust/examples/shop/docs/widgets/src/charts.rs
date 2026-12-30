//! The samples of docs/widgets/charts.md.

pub mod chart_kinds {
    //#region widgets/charts/2
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        ChartWidget::bar()
            .labels(["Mon", "Tue", "Wed"])
            .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
    }
    //#endregion widgets/charts/2
}

pub mod chart_kinds_3 {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/4
        // Each product: its price, and the units sold last month.
        ChartWidget::scatter()
            .dataset(Dataset::points("Products", [(49.0, 120.0), (199.0, 31.0)]))
        //#endregion widgets/charts/4
    }
}

pub mod category_data {
    use halogen::Color;
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/5
        ChartWidget::line()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]).color(Color::Primary))
            .dataset(Dataset::new("Returns", [9.0, 12.0, 11.0]).color(Color::Danger))
        //#endregion widgets/charts/5
    }
}

pub mod chart_types {
    use halogen::schema::ChartType;
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart(chart_type: ChartType) -> ChartWidget {
        //#region widgets/charts/chart-type
        ChartWidget::new(chart_type)
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
        //#endregion widgets/charts/chart-type
    }
}

pub mod areas {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/area
        ChartWidget::area()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
        //#endregion widgets/charts/area
    }
}

pub mod slices {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/slices
        ChartWidget::pie()
            .labels(["Standard", "Express", "Pickup"])
            .dataset(Dataset::new("Orders", [182.0, 74.0, 45.0]))
        //#endregion widgets/charts/slices
    }
}

pub mod polar_areas {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/polar-area
        ChartWidget::polar_area()
            .labels(["Standard", "Express", "Pickup"])
            .dataset(Dataset::new("Orders", [182.0, 74.0, 45.0]))
        //#endregion widgets/charts/polar-area
    }
}

pub mod radars {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/radar
        ChartWidget::radar()
            .labels(["Price", "Quality", "Delivery", "Packaging", "Support"])
            .dataset(Dataset::new("This year", [4.1, 4.6, 3.8, 4.4, 4.7]))
            .dataset(Dataset::new("Last year", [4.3, 4.2, 3.1, 4.0, 4.5]))
        //#endregion widgets/charts/radar
    }
}

pub mod bubbles {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/bubbles
        // Each category: its average price, the units sold and the products in it.
        ChartWidget::bubble().dataset(Dataset::bubbles(
            "Categories",
            [(49.0, 120.0, 6.0), (89.0, 74.0, 3.0), (199.0, 31.0, 9.0)],
        ))
        //#endregion widgets/charts/bubbles
    }
}

pub mod stacked {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/stacked
        ChartWidget::bar()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Standard", [141.0, 158.0, 182.0]))
            .dataset(Dataset::new("Express", [69.0, 86.0, 119.0]))
            .stacked()
        //#endregion widgets/charts/stacked
    }
}

pub mod horizontal {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/horizontal
        ChartWidget::bar()
            .labels([
                "Aria Wireless Headphones",
                "Ceramic Travel Mug",
                "Felt Desk Mat",
            ])
            .dataset(Dataset::new("Units", [120.0, 96.0, 71.0]))
            .horizontal()
        //#endregion widgets/charts/horizontal
    }
}

pub mod curves {
    use halogen::widgets::{ChartWidget, Curve, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/curve
        ChartWidget::line()
            .labels(["Mon", "Tue", "Wed", "Thu", "Fri"])
            .dataset(Dataset::new(
                "Visitors",
                [320.0, 410.0, 380.0, 520.0, 470.0],
            ))
            .curve(Curve::Smooth)
        //#endregion widgets/charts/curve
    }
}

pub mod locales {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/locale
        ChartWidget::bar()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Umsatz", [12500.0, 9800.0, 14300.0]))
            .locale("de-DE")
        //#endregion widgets/charts/locale
    }
}

pub mod collapsible {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/collapsible
        ChartWidget::bar()
            .labels(["Mon", "Tue", "Wed"])
            .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
            .collapsible()
        //#endregion widgets/charts/collapsible
    }
}

pub mod trends {
    use crate::models::{Customer, User};
    use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/6
            let customers = context.scope::<Customer>(Customer::query());
            let months = Trend::of(customers, Customer::created_at)
                .per(Interval::Month)
                .last(12)
                .count()
                .await?;
            Ok(ChartWidget::bar().trend("New customers", &months))
            //#endregion widgets/charts/6
        }
    }
}

pub mod trends_2 {
    use crate::models::{Customer, User};
    use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/7
            let mut chart = ChartWidget::bar().stacked();
            for country in ["Germany", "France"] {
                let customers = context
                    .scope::<Customer>(Customer::query())
                    .filter(Customer::country.eq(country));
                let weeks = Trend::of(customers, Customer::created_at)
                    .per(Interval::Week)
                    .last(8)
                    .count()
                    .await?;
                chart = chart.trend(country, &weeks);
            }
            Ok(chart)
            //#endregion widgets/charts/7
        }
    }
}

pub mod trend_dates {
    use crate::models::{Order, User};
    use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
    use laravel::time::{Weekday, civil};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/between
            // The weeks of the winter sale, each from Sunday to Saturday.
            let orders = context.scope::<Order>(Order::query());
            let weeks = Trend::of(orders, Order::placed_at)
                .per(Interval::Week)
                .first_day_of_week(Weekday::Sunday)
                .between(civil::date(2026, 11, 29), civil::date(2026, 12, 26))
                .count()
                .await?;
            Ok(ChartWidget::bar().trend("Orders", &weeks))
            //#endregion widgets/charts/between
        }
    }
}

pub mod enum_partitions {
    use crate::models::{Order, User};
    use halogen::widgets::{ChartWidget, Context, Partition, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/options
            let orders = context.scope::<Order>(Order::query());
            let methods = Partition::of(orders, Order::shipping_method)
                .count()
                .await?;
            Ok(ChartWidget::pie().partition("Orders", &methods))
            //#endregion widgets/charts/options
        }
    }
}

pub mod trend_links {
    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};
    use halogen::widgets::{ChartWidget, Context, ListUrl, Trend, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/trend-links
            let orders = context.scope::<Order>(Order::query());
            let days = Trend::of(orders, Order::placed_at)
                .last(14)
                .url_with(|days| {
                    ListUrl::<OrderResource>::new().filter(Order::placed_at, days)
                })
                .count()
                .await?;
            Ok(ChartWidget::bar().trend("Orders", &days))
            //#endregion widgets/charts/trend-links
        }
    }
}

pub mod partition_links {
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};
    use halogen::widgets::{ChartWidget, Context, ListUrl, Partition, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/partition-links
            let products = context.scope::<Product>(Product::query());
            let statuses = Partition::of(products, Product::status)
                .url_with(|status| {
                    ListUrl::<ProductResource>::new().filter(Product::status, status)
                })
                .count()
                .await?;
            Ok(ChartWidget::pie().partition("Products", &statuses))
            //#endregion widgets/charts/partition-links
        }
    }
}

pub mod dataset_links {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::{ChartWidget, Dataset, ListUrl};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/dataset-links
        ChartWidget::bar().labels(["Pending", "Lost"]).dataset(
            Dataset::new("Orders", [12.0, 3.0])
                .urls([Some(ListUrl::<OrderResource>::new().tab("pending")), None]),
        )
        //#endregion widgets/charts/dataset-links
    }
}

pub mod boolean_partitions {
    use crate::models::{Order, User};
    use halogen::widgets::{ChartWidget, Context, Partition, Widget};
    #[derive(Widget)]
    struct W;
    impl Widget for W {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;
        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            //#region widgets/charts/booleans
            let orders = context.scope::<Order>(Order::query());
            let wrapped = Partition::of(orders, Order::gift_wrap).count().await?;
            Ok(ChartWidget::pie().partition("Gift wrap", &wrapped))
            //#endregion widgets/charts/booleans
        }
    }
}

pub mod partitions {
    //#region widgets/charts/8
    use halogen::widgets::{ChartWidget, Context, Partition, Widget};

    use crate::models::{OrderItem, Product, User};

    /// The units of each product that the shop has sold.
    #[derive(Widget)]
    pub struct UnitsByProduct;

    impl Widget for UnitsByProduct {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;

        const HEADING: Option<&'static str> = Some("Units sold");

        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            let items = context.scope::<OrderItem>(OrderItem::query());
            let products = Partition::of(items, OrderItem::product_id)
                .labels(Product::name)
                .sum(OrderItem::quantity)
                .await?;
            Ok(ChartWidget::bar()
                .horizontal()
                .partition("Units", &products))
        }
    }
    //#endregion widgets/charts/8
}

pub mod value_formatting {
    //#region widgets/charts/9
    use halogen::schema::NumberFormat;
    use halogen::widgets::{ChartWidget, Dataset};

    pub fn chart() -> ChartWidget {
        ChartWidget::bar()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Revenue", [12500.0, 9800.0, 14300.0]))
            .y_axis(NumberFormat {
                currency: Some("USD".into()),
                compact: true,
                ..NumberFormat::default()
            })
    }
    //#endregion widgets/charts/9
}

pub mod drawing_size_lines {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/10
        ChartWidget::line()
            .labels(["Oct", "Nov", "Dec"])
            .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
            .max_height(140)
        //#endregion widgets/charts/10
    }
}

pub mod empty_content {
    use halogen::Icon;
    use halogen::widgets::{ChartWidget, EmptyState};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/11
        ChartWidget::bar().empty_state(
            EmptyState::new("Nothing sold yet")
                .description("Units show here once an order holds the product.")
                .icon(Icon::Package),
        )
        //#endregion widgets/charts/11
    }
}

pub mod chart_filters {
    //#region widgets/charts/12
    use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
    use serde::{Deserialize, Serialize};

    use crate::models::{Order, User};

    /// The revenue of each week of the last quarter, or each month of the last year.
    #[derive(Widget)]
    pub struct Revenue;

    /// How far back the revenue goes.
    #[derive(
        Clone,
        Copy,
        Default,
        Serialize,
        Deserialize,
        halogen::HasLabel,
        halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum Period {
        #[default]
        #[label("Last 13 weeks")]
        Quarter,
        #[label("Last 12 months")]
        Year,
    }

    impl Widget for Revenue {
        type User = User;
        type Filters = ();
        type Content = ChartWidget;

        const HEADING: Option<&'static str> = Some("Revenue");

        async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
            let period = context.chart_filter::<Period>();
            let orders = context.scope::<Order>(Order::query());
            let revenue = Trend::of(orders, Order::placed_at);
            let buckets = match period {
                Period::Quarter => revenue.per(Interval::Week).last(13),
                Period::Year => revenue.per(Interval::Month).last(12),
            }
            .sum(Order::total)
            .await?;
            Ok(ChartWidget::line()
                .trend("Revenue", &buckets)
                .filter(&period))
        }
    }
    //#endregion widgets/charts/12
}
