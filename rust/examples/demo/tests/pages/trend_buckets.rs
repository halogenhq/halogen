//! `conformance/vectors/trend-buckets.json`, whose buckets every language's trends read of the database alike: a
//! widget draws each case's trend in a panel of its own, for a reader in the case's time zone.

use std::sync::Mutex;

use halogen::testing::prelude::*;
use halogen::widgets::{ChartWidget, Context, Interval, ListUrl, Trend, TrendValue, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelId, PanelPage, any_user};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, Weekday, civil};
use serde::Deserialize;

use app::admin::resources::SubscriberResource;
use app::models::{Role, Subscriber, User};

use crate::support::{forge, staff};

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    why: String,
    now: Timestamp,
    timezone: String,
    interval: Interval,
    week_start: Option<String>,
    last: Option<u32>,
    between: Option<(civil::Date, civil::Date)>,
    records: Vec<Timestamp>,
    buckets: Vec<Bucket>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Bucket {
    label: String,
    start: Timestamp,
    count: f64,
    filter: String,
    #[serde(default)]
    partial: bool,
}

// The case that the widget draws, the trend that it read, and what each value's link filters by.
static CASE: Mutex<Option<Case>> = Mutex::new(None);
static TREND: Mutex<Vec<TrendValue>> = Mutex::new(Vec::new());
static FILTERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Widget)]
struct CaseTrend;

impl Widget for CaseTrend {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let case = CASE.lock().unwrap().clone().expect("a case");
        let mut trend = Trend::of(Subscriber::query(), Subscriber::created_at).per(case.interval);
        if case.week_start.as_deref() == Some("sunday") {
            trend = trend.first_day_of_week(Weekday::Sunday);
        }
        let trend = match (case.last, case.between) {
            (Some(last), _) => trend.last(last),
            (None, Some((from, to))) => trend.between(from, to),
            (None, None) => unreachable!("a case has `last` or `between`"),
        };
        FILTERS.lock().unwrap().clear();
        let trend = trend.url_with(|days| {
            FILTERS.lock().unwrap().push(days.to_owned());
            ListUrl::<SubscriberResource>::new().filter(Subscriber::created_at, days)
        });
        let values = trend.count().await?;
        TREND.lock().unwrap().clone_from(&values);
        Ok(ChartWidget::line().trend("Subscribers", &values))
    }
}

struct Home;

impl PanelPage for Home {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<CaseTrend>()
    }
}

struct Trends;

impl PanelId for Trends {
    const ID: &'static str = "trends";
}

fn with_trends() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Trends>()
                    .path("trends")
                    .renderer::<React>()
                    .timezone_with(|_user| CASE.lock().unwrap().as_ref().map(|case| case.timezone.clone()))
                    .dashboard::<Home>(),
            );
        })
        .create()
}

#[laravel::test(app = with_trends)]
async fn a_trend_buckets_its_rows_in_the_readers_time_zone(app: Application) -> laravel::Result<()> {
    let vectors: Vectors = serde_json::from_str(include_str!("../../../../../conformance/vectors/trend-buckets.json"))?;
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    for case in vectors.cases {
        Subscriber::query().delete().await?;
        for created_at in &case.records {
            create!(Subscriber::factory() { created_at: *created_at })
                .recycle(&forge)
                .await?;
        }
        app.travel_to(case.now);
        *CASE.lock().unwrap() = Some(case.clone());
        app.get("/trends")
            .acting_as(&editor)
            .await
            .assert_halogen()
            .widget_data::<CaseTrend>()
            .await;
        let buckets: Vec<_> = TREND
            .lock()
            .unwrap()
            .iter()
            .zip(FILTERS.lock().unwrap().iter())
            .map(|(value, filter)| Bucket {
                label: value.label(),
                start: value.start.timestamp(),
                count: value.aggregate,
                filter: filter.clone(),
                partial: value.partial,
            })
            .collect();
        assert_eq!(buckets, case.buckets, "{}", case.why);
    }
    Ok(())
}
