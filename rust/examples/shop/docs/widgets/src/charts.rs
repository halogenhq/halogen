//! The samples of docs/rust/widgets/charts.md.

pub mod chart_kinds {
    use halogen::widgets::{ChartWidget, Dataset};
    pub fn chart() -> ChartWidget {
        //#region widgets/charts/2
        ChartWidget::bar()
            .labels(["Mon", "Tue", "Wed"])
            .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
        //#endregion widgets/charts/2
    }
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
    use halogen::widgets::ChartWidget;

    fn chart() -> ChartWidget {
        ChartWidget::bar().y_axis(NumberFormat {
            currency: Some("USD".into()),
            compact: true,
            ..NumberFormat::default()
        })
    }
    //#endregion widgets/charts/9
}

pub mod drawing_size_lines {
    use halogen::widgets::ChartWidget;
    fn chart() -> ChartWidget {
        //#region widgets/charts/10
        ChartWidget::line().max_height(240)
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
