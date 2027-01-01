//! The preview scenes of docs/widgets, and of the widgets that docs/plugins and
//! docs/tables/calendar.md and planner.md add.

mod common;

use std::marker::PhantomData;
use std::process::ExitCode;

use app::admin::resources::{CategoryResource, OrderResource};
use app::admin::widgets::OrdersByStatus;
use app::models::{DatabaseNotification, User};
use app::policies::AdminPolicy;
use common::{Parts, Scene, run, widget_scene};
use halogen::i18n::Label;
use halogen::schema::NumberFormat;
use halogen::testing::prelude::*;
use halogen::widgets::{
    ChartWidget, Context, Curve, Interval, TableWidget, TrendValue, Widget, WidgetName,
    Widgets,
};
use halogen::{Dashboard, Panel, PanelPage};
use halogen_react::React;
use laravel::testing::prelude::*;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan, civil};
use serde_json::{Value, json};
use tables::calendar::put_a_calendar_on_a_dashboard::Sales;
use tables::calendar::show_sales_on_a_calendar::ProductResource;
use tables::planner::put_a_planner_on_a_dashboard::SalesByCategory;
use tables::planner::show_sales_by_category;
use widgets::{charts, dashboards, index, stats};

fn main() -> ExitCode {
    run(
        |region| {
            region.starts_with("widgets/")
                || region == "extending/build-a-plugin/reference-9"
                || region == "tables/calendar/widget"
                || region == "tables/planner/widget"
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "widgets/charts/2",
            widget_scene(charts::chart_kinds::chart()),
        ),
        (
            "widgets/charts/4",
            widget_scene(charts::chart_kinds_3::chart()),
        ),
        (
            "widgets/charts/5",
            widget_scene(charts::category_data::chart()),
        ),
        (
            "widgets/charts/9",
            widget_scene(charts::value_formatting::chart()),
        ),
        (
            "widgets/charts/10",
            widget_scene(charts::drawing_size_lines::chart()),
        ),
        (
            "widgets/charts/11",
            widget_scene(charts::empty_content::chart()),
        ),
        ("widgets/charts/area", widget_scene(charts::areas::chart())),
        (
            "widgets/charts/slices",
            widget_scene(charts::slices::chart()),
        ),
        (
            "widgets/charts/polar-area",
            widget_scene(charts::polar_areas::chart()),
        ),
        (
            "widgets/charts/radar",
            widget_scene(charts::radars::chart()),
        ),
        (
            "widgets/charts/bubbles",
            widget_scene(charts::bubbles::chart()),
        ),
        (
            "widgets/charts/stacked",
            widget_scene(charts::stacked::chart()),
        ),
        (
            "widgets/charts/horizontal",
            widget_scene(charts::horizontal::chart()),
        ),
        (
            "widgets/charts/curve",
            widget_scene(charts::curves::chart()),
        ),
        (
            "widgets/charts/locale",
            widget_scene(charts::locales::chart()),
        ),
        (
            "widgets/charts/collapsible",
            widget_scene(charts::collapsible::chart()),
        ),
        ("widgets/charts/1", widget_scene(revenue_per_week())),
        ("widgets/charts/6", widget_scene(new_customers())),
        ("widgets/charts/7", widget_scene(customers_by_country())),
        ("widgets/charts/12", widget_scene(revenue_by_period())),
        ("widgets/stats/2", widget_scene(stats::cards::overview())),
        (
            "widgets/stats/4",
            widget_scene(stats::supplied_values::stat()),
        ),
        ("widgets/stats/9", widget_scene(stats::money::stat())),
        ("widgets/stats/10", widget_scene(stats::icons::stat())),
        (
            "widgets/stats/11",
            widget_scene(stats::descriptions::stat()),
        ),
        ("widgets/stats/13", widget_scene(stats::colors::stat())),
        ("widgets/stats/14", widget_scene(stats::links::stat())),
        (
            "widgets/stats/formatted-values",
            widget_scene(stats::formatted_values::stats()),
        ),
        (
            "widgets/stats/dates",
            widget_scene(stats::dates::stats(
                moment("2026-12-01T09:00:00Z"),
                moment("2026-12-23T15:30:00Z"),
            )),
        ),
        (
            "widgets/stats/since",
            widget_scene(stats::elapsed_time::stat(moment("2026-12-19T08:45:00Z"))),
        ),
        ("widgets/stats/locale", widget_scene(stats::locales::stat())),
        (
            "widgets/stats/description-icon",
            widget_scene(stats::description_icons::stat()),
        ),
        (
            "widgets/stats/description-values",
            widget_scene(stats::description_values::stat(moment(
                "2026-12-22T08:45:00Z",
            ))),
        ),
        (
            "widgets/stats/sparkline",
            widget_scene(stats::sparkline_points::stat()),
        ),
        (
            "widgets/stats/target-colors",
            widget_scene(stats::target_colors::stat()),
        ),
        (
            "widgets/stats/thresholds",
            widget_scene(stats::thresholds::stat()),
        ),
        (
            "widgets/stats/empty-state",
            widget_scene(stats::empty_overview::overview()),
        ),
        (
            "widgets/index/write-a-widget-2",
            seeded::<index::compute_scoped_content::OrdersToShip>(),
        ),
        (
            "widgets/index/write-a-widget-3",
            seeded::<index::personal_heading::OrdersToShip>(),
        ),
        (
            "widgets/dashboards/widgets-1",
            seeded::<dashboards::register_list_summary::StockLevels>(),
        ),
        (
            "extending/build-a-plugin/reference-9",
            seeded::<extending::build_a_plugin::widgets::OutOfStock>(),
        ),
        ("widgets/stats/5", seeded::<stats::counts::W>()),
        ("widgets/stats/6", seeded::<stats::numeric_aggregates::W>()),
        ("widgets/stats/7", seeded::<stats::record_scope::W>()),
        ("widgets/stats/8", seeded::<stats::period_comparisons::W>()),
        ("widgets/stats/ranges", seeded::<stats::ranges::W>()),
        ("widgets/stats/targets", seeded::<stats::targets::W>()),
        ("widgets/charts/3", seeded::<OrdersByStatus>()),
        (
            "widgets/charts/8",
            seeded::<charts::partitions::UnitsByProduct>(),
        ),
        (
            "widgets/dashboards/table-widgets-1",
            table::<dashboards::orders_to_pack::OrdersToPack>(),
        ),
        ("widgets/dashboards/table-widgets-2", table::<Summary>()),
        ("widgets/dashboards/table-widgets-7", table::<Latest>()),
        ("tables/calendar/widget", calendar()),
        ("tables/planner/widget", planner()),
        (
            "widgets/dashboards/1",
            dashboard::<app::admin::dashboard::ShopDashboard>(),
        ),
        (
            "widgets/dashboards/2",
            dashboard::<dashboards::arrange_grid::ShopDashboard>(),
        ),
        (
            "widgets/dashboards/5",
            dashboard::<dashboards::filtered_reports::ReportsDashboard>(),
        ),
        (
            "widgets/dashboards/filters-in-modal",
            dashboard::<dashboards::filter_options::ReportsDashboard>(),
        ),
        (
            "widgets/dashboards/8",
            header_actions::<dashboards::add_header_actions::ReportsDashboard>(),
        ),
    ]
}

fn moment(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// The buckets that a scene draws, the last of them still open. A trend's labels follow the
/// clock, so the four charts below draw these as their samples draw the query's.
fn buckets<const N: usize>(
    first: civil::Date,
    interval: Interval,
    values: [f64; N],
) -> Vec<TrendValue> {
    values
        .into_iter()
        .zip(0..)
        .map(|(aggregate, bucket)| {
            let start = match interval {
                Interval::Month => first + bucket.months(),
                _ => first + bucket.weeks(),
            }
            .to_zoned_datetime(TimeZone::UTC)
            .expect("a day in UTC");
            let mut value = TrendValue::new(start, interval, aggregate);
            value.partial = bucket == N as i64 - 1;
            value
        })
        .collect()
}

fn revenue_per_week() -> ChartWidget {
    let weeks = buckets(
        civil::date(2026, 8, 31),
        Interval::Week,
        [
            2180.0, 2253.0, 2513.0, 3338.0, 3010.0, 3317.0, 2984.0, 3252.0, 4100.0,
            3798.0, 3733.0, 3954.0, 5127.0, 4041.0, 4552.0, 3120.0,
        ],
    );
    ChartWidget::area()
        .trend("Revenue", &weeks)
        .curve(Curve::Smooth)
        .y_axis(NumberFormat {
            currency: Some("USD".into()),
            decimal_places: Some(0),
            ..Default::default()
        })
}

fn new_customers() -> ChartWidget {
    let months = buckets(
        civil::date(2026, 1, 1),
        Interval::Month,
        [3.0, 2.0, 4.0, 4.0, 5.0, 4.0, 6.0, 5.0, 7.0, 6.0, 8.0, 5.0],
    );
    ChartWidget::bar().trend("New customers", &months)
}

fn customers_by_country() -> ChartWidget {
    let weeks = |values| buckets(civil::date(2026, 10, 26), Interval::Week, values);
    ChartWidget::bar()
        .stacked()
        .trend("Germany", &weeks([3.0, 2.0, 4.0, 3.0, 5.0, 4.0, 6.0, 2.0]))
        .trend("France", &weeks([1.0, 2.0, 2.0, 4.0, 3.0, 3.0, 4.0, 1.0]))
}

fn revenue_by_period() -> ChartWidget {
    let weeks = buckets(
        civil::date(2026, 9, 21),
        Interval::Week,
        [
            3338.0, 3010.0, 3317.0, 2984.0, 3252.0, 4100.0, 3798.0, 3733.0, 3954.0,
            5127.0, 4041.0, 4552.0, 3120.0,
        ],
    );
    ChartWidget::line()
        .trend("Revenue", &weeks)
        .filter(&charts::chart_filters::Period::Quarter)
}

/// A dashboard of Shop's panel that shows `W` alone.
struct Shown<W>(PhantomData<fn() -> W>);

impl<W: Widget<User = User, Filters = ()>> PanelPage for Shown<W> {
    type User = User;
    const SLUG: &'static str = "preview";

    fn title() -> Label {
        "Preview".into()
    }
}

impl<W: Widget<User = User, Filters = ()>> Dashboard for Shown<W> {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<W>()
    }
}

/// What the page of `Shown<W>` receives of `W` at the query string `query`.
async fn content<W>(app: &Application, admin: &User, query: &str) -> Value
where
    W: Widget<User = User, Filters = ()>,
{
    let prop = format!("widget:{}", <W as WidgetName>::NAME);
    app.get(format!("/admin/preview?{query}"))
        .acting_as(admin)
        .await
        .assert_halogen()
        .reload_only(&[&prop])
        .await
        .prop(&prop)
        .cloned()
        .unwrap_or(Value::Null)
}

/// A widget that reads Shop's seed, whose figures don't follow the clock.
fn seeded<W: Widget<User = User, Filters = ()>>() -> Scene {
    answered(
        app::admin::panel().dashboard::<Shown<W>>(),
        async |app, admin| {
            let mut data = content::<W>(app, admin, "").await;
            from_the_root(&mut data);
            [("data".to_owned(), json!({ "preview": data }))]
                .into_iter()
                .collect()
        },
    )
}

/// The scene names its icons, whose drawings the previews' frame loads, and its links start
/// at the site's root. Its figures are whole, as SQLite keeps no scale of a decimal.
fn from_the_root(data: &mut Value) {
    if let Value::Object(data) = data {
        data.remove("iconNodes");
    }
    let stats = data.get_mut("stats").and_then(Value::as_array_mut);
    for stat in stats.into_iter().flatten() {
        if let Some(Value::String(url)) = stat.get_mut("url")
            && let Some(at) = url.find("/admin")
        {
            url.drain(..at);
        }
        if let Some(Value::String(value)) = stat.get_mut("value")
            && let Ok(figure) = value.parse::<f64>()
        {
            *value = figure.round().to_string();
        }
    }
}

/// A table widget. Its records change with the clock, so the test compares the table that it
/// asks for on its first page of ten: its columns, its query and whether it has a pager.
fn table<W: Widget<User = User, Filters = ()>>() -> Scene {
    answered(
        app::admin::panel().dashboard::<Shown<W>>(),
        async |app, admin| {
            let name = <W as WidgetName>::NAME;
            let query = format!("{name}%5Bpage%5D=1&{name}%5Bper_page%5D=10");
            let data = content::<W>(app, admin, &query).await;
            [
                (
                    "data/preview/resource/table/columns",
                    &data["resource"]["table"]["columns"],
                ),
                ("data/preview/query", &data["query"]),
                ("data/preview/paginated", &data["paginated"]),
            ]
            .map(|(part, value)| (part.to_owned(), value.clone()))
            .into_iter()
            .collect()
        },
    )
}

/// A calendar widget, over the resource that its sample gives a calendar. Its days are today's
/// unless the query names a date, so the test compares its columns, its calendar and its view.
fn calendar() -> Scene {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .dashboard::<Shown<Sales>>()
        .resource::<ProductResource>();
    layout::<Sales>(
        panel,
        &[
            "resource/table/columns",
            "resource/table/calendar",
            "query/calendar",
        ],
    )
}

/// A planner widget, as the calendar's. Its rows are categories, which need their resource.
fn planner() -> Scene {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .dashboard::<Shown<SalesByCategory>>()
        .resource::<CategoryResource>()
        .resource::<show_sales_by_category::ProductResource>();
    layout::<SalesByCategory>(
        panel,
        &[
            "resource/table/columns",
            "resource/table/planner",
            "query/planner",
        ],
    )
}

/// The `parts` of a widget that shows a resource's list in a layout of its own.
fn layout<W: Widget<User = User, Filters = ()>>(
    panel: Panel<User>,
    parts: &'static [&'static str],
) -> Scene {
    answered(panel, async move |app, admin| {
        let data = content::<W>(app, admin, "").await;
        parts
            .iter()
            .map(|part| {
                let value = data.pointer(&format!("/{part}")).cloned();
                (format!("data/preview/{part}"), value.unwrap_or(Value::Null))
            })
            .collect()
    })
}

#[derive(Widget)]
struct Summary;

impl Widget for Summary {
    type User = User;
    type Filters = ();
    type Content = TableWidget<OrderResource>;

    async fn content(_: &Context<'_, Self>) -> laravel::Result<Self::Content> {
        Ok(dashboards::columns::table())
    }
}

#[derive(Widget)]
struct Latest;

impl Widget for Latest {
    type User = User;
    type Filters = ();
    type Content = TableWidget<OrderResource>;

    async fn content(_: &Context<'_, Self>) -> laravel::Result<Self::Content> {
        Ok(dashboards::record_limits::table())
    }
}

/// A dashboard, on a panel that has no other. Its filters offer the categories.
fn dashboard<D: Dashboard<User = User>>() -> Scene {
    shown::<D>("dashboard", "")
}

/// The actions of a dashboard's header.
fn header_actions<D: Dashboard<User = User>>() -> Scene {
    shown::<D>("actions", "/headerActions")
}

/// The `part` of a scene that sits at `pointer` in the dashboard's schema.
fn shown<D: Dashboard<User = User>>(part: &'static str, pointer: &'static str) -> Scene {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .dashboard::<D>()
        .resource::<CategoryResource>();
    answered(panel, async |app, admin| {
        let page = app
            .halogen::<User>()
            .page::<D>()
            .acting_as(admin)
            .await
            .assert_halogen();
        let value = page
            .prop("dashboard")
            .and_then(|schema| schema.pointer(pointer))
            .cloned()
            .unwrap_or(Value::Null);
        [(part.to_owned(), value)].into_iter().collect()
    })
}

/// The parts that `answer` reads from the pages of `panel` as an admin.
fn answered(
    panel: Panel<User>,
    answer: impl AsyncFnOnce(&Application, &User) -> Parts + Send + 'static,
) -> Scene {
    Scene::Page(Box::new(move |_| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(async {
            let app = app::testing::create_with(panel);
            app.scope(async || {
                let admin = User::factory().create().await?;
                laravel::Result::Ok(answer(&app, &admin).await)
            })
            .await
            .map_err(|error: laravel::Error| error.to_string())
        })
    }))
}
