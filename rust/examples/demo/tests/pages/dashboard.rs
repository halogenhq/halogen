//! The dashboards (T11.1–T11.3, T11.5–T11.8): the editor-in-chief's morning, and the community
//! team's Audience. Their widgets are authorized before they compute anything and load after the
//! page, or once a chart scrolls into view, but for the overview, which comes with it, whose new
//! subscribers cover the range that the editor picks; the chart of new subscribers is cached, the pending comments poll and approve as the queue does, the posts by
//! section are one grouped query, and the filters, the section among them, are validated before any
//! widget reads them.

use app::admin::actions::Approve;
use app::admin::dashboard::{AdminDashboard, AudienceDashboard, DashboardFilters, RemoveBouncedReaders};
use app::admin::resources::CommentResource;
use app::admin::widgets::{AudienceOverview, NewSubscribers, PostsByCategory, WriterFees};
use app::models::{
    Category, Comment, CommentStatus, DashboardLayout, Location, Meetup, Post, Role, Subscriber, SubscriberStatus,
    User, Venue,
};
use halogen::Status;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use halogen::widgets::{Interval, Stat, Trend};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan, Weekday, civil};
use serde_json::{Value, json};

use crate::support::{Queries, forge, names, staff};

const WIDGETS: [&str; 6] = [
    "audience-overview",
    "writer-fees",
    "new-subscribers",
    "posts-by-category",
    "pending-comments",
    "next-meetup",
];

/// The panel's asset version, which a partial reload sends.
async fn version(app: &Application, user: &User) -> String {
    app.get("/admin/forge")
        .acting_as_past_challenge(user)
        .await
        .assert_inertia()
        .page()
        .version
        .clone()
}

/// Reloads the dashboard at `/admin?{query}` for the props named in `props` alone, as a widget's
/// deferred load, a poll or a forged request does.
async fn reload(app: &Application, user: &User, query: &str, props: &str) -> TestResponse {
    let version = version(app, user).await;
    app.get(format!("/admin/forge?{query}"))
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", "Halogen/Dashboard")
        .header("x-inertia-partial-data", props)
        .acting_as_past_challenge(user)
        .await
}

/// Counts the queries that add up the writers' fees from now on.
fn fee_queries() -> Queries {
    Queries::matching(|sql| names(sql, "fee"))
}

fn widget_names(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("dashboard.widgets")
        .and_then(Value::as_array)
        .expect("the dashboard lists its widgets")
        .iter()
        .map(|widget| widget["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The sum of a chart's first dataset.
fn total(page: &AssertableHalogenPage, widget: &str) -> f64 {
    page.prop(&format!("widget:{widget}.datasets.0.data"))
        .and_then(Value::as_array)
        .expect("the chart's data")
        .iter()
        .filter_map(Value::as_f64)
        .sum()
}

#[laravel::test]
async fn the_dashboard_lists_its_widgets_and_sends_the_overview_with_the_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    Subscriber::factory().recycle(&forge).create().await?;

    let response = app.get("/admin/forge").acting_as_past_challenge(&admin).await;
    let page = response.assert_ok().assert_halogen();
    page.component("Halogen/Dashboard")
        .equals("dashboard.title", "Dashboard")
        .equals("dashboard.columns", json!({ "default": 1, "md": 2 }))
        .equals("dashboard.widgets.0.component", "StatsOverviewWidget")
        .equals("dashboard.widgets.0.eager", true)
        .equals("dashboard.widgets.0.columnSpan", json!({ "default": "full" }))
        .equals("dashboard.widgets.2.component", "ChartWidget")
        .equals("dashboard.widgets.2.heading", "New subscribers")
        .equals("dashboard.widgets.4.component", "TableWidget")
        .equals("dashboard.widgets.4.pollingInterval", 30_000)
        .equals("dashboard.widgets.4.placeholderHeight", 320)
        .equals("dashboard.widgets.5.component", "NextMeetup")
        .equals("dashboard.filters.components.0.component", "DateRangePicker")
        .equals("dashboard.filters.components.0.children.0.name", "from")
        .equals("dashboard.filters.components.0.children.1.name", "to")
        .equals("filterErrors", json!({}))
        .assert_widget_visible::<WriterFees>()
        .assert_widget_visible::<NewSubscribers>();
    assert_eq!(widget_names(&page), WIDGETS);
    // The overview comes with the page.
    let overview = page.widget_data::<AudienceOverview>().await;
    assert_eq!(overview.stats[0].label, "New subscribers");
    assert_eq!(overview.stats[0].value, 1);
    // A chart loads once it scrolls into view, and each other widget in a group of its own, right
    // after the page.
    let inertia = response.assert_inertia();
    let deferred = &inertia.page().metadata.deferred_props;
    assert!(!deferred.contains_key("audience-overview"));
    for (index, name) in WIDGETS.iter().enumerate().skip(1) {
        page.missing(&format!("widget:{name}"));
        let chart = matches!(*name, "new-subscribers" | "posts-by-category");
        if chart {
            page.equals(&format!("dashboard.widgets.{index}.whenVisible"), true)
        } else {
            page.missing(&format!("dashboard.widgets.{index}.whenVisible"))
        };
        assert_eq!(deferred.contains_key(*name), !chart, "{name}");
    }
    Ok(())
}

#[laravel::test]
async fn the_new_subscribers_cover_the_range_that_the_editor_picks(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-21T10:30:00Z".parse::<Timestamp>()?);
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for joined in [
        "2026-12-18T09:00:00Z",
        "2026-12-02T09:00:00Z",
        "2026-11-25T09:00:00Z",
        "2026-11-10T09:00:00Z",
        "2026-10-01T09:00:00Z",
    ] {
        create!(Subscriber::factory() { created_at: joined.parse::<Timestamp>()? })
            .recycle(&forge)
            .await?;
    }
    let new_subscribers = async |query: &str| {
        let page = app
            .get(format!("/admin/forge?{query}"))
            .acting_as_past_challenge(&editor)
            .await
            .assert_ok()
            .assert_halogen();
        let stat = page.widget_data::<AudienceOverview>().await.stats.remove(0);
        let comparison = stat.comparison.expect("the new subscribers compare");
        let range = stat.range.expect("the new subscribers cover a range").to_string();
        assert_eq!(
            stat.ranges.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["7d", "30d", "90d", "mtd", "qtd"]
        );
        (range, stat.value, comparison.change, comparison.days)
    };

    // The last 30 days until the editor picks a range, against the 30 before them.
    assert_eq!(new_subscribers("").await, ("30d".into(), json!(3), Some(2.0), 30));
    assert_eq!(
        new_subscribers("audience-overview[range]=7d").await,
        ("7d".into(), json!(1), None, 7)
    );
    assert_eq!(
        new_subscribers("audience-overview[range]=90d").await,
        ("90d".into(), json!(5), None, 90)
    );
    // The month so far, against the same days of November.
    assert_eq!(
        new_subscribers("audience-overview[range]=mtd").await,
        ("mtd".into(), json!(2), Some(1.0), 21)
    );
    // A range that the stat doesn't offer covers its default.
    assert_eq!(
        new_subscribers("audience-overview[range]=ytd").await,
        ("30d".into(), json!(3), Some(2.0), 30)
    );
    Ok(())
}

#[laravel::test]
async fn a_vietnamese_admin_reads_the_dashboard_in_vietnamese(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;

    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&minh)
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("dashboard.widgets.1.heading", "Nhuận bút tháng này")
        .equals("dashboard.widgets.2.heading", "Người đăng ký mới")
        .equals("dashboard.filters.components.0.label", "Ngày")
        .equals("dashboard.filters.components.0.children.0.label", "Từ")
        .equals("dashboard.filters.components.0.children.1.label", "Đến");
    let overview = page.widget_data::<AudienceOverview>().await;
    assert_eq!(overview.stats[0].label, "Người đăng ký mới");
    Ok(())
}

#[laravel::test]
async fn a_widget_the_user_may_not_see_is_never_computed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let author = staff(Role::Author).await?;
    for fee in [1_500_000, 2_000_000] {
        create!(Post::factory().published() { user: &author, fee: fee })
            .recycle(&forge)
            .await?;
    }
    let queries = fee_queries();

    // Writers see no pay and no readers.
    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    page.assert_widget_hidden::<WriterFees>()
        .assert_widget_hidden::<NewSubscribers>()
        .assert_widget_visible::<PostsByCategory>();
    assert_eq!(
        widget_names(&page),
        [
            "audience-overview",
            "posts-by-category",
            "pending-comments",
            "next-meetup"
        ]
    );
    assert_eq!(
        page.widget_data::<AudienceOverview>().await.stats[0].label,
        "Pending comments"
    );
    // A partial reload that asks for them anyway finds nothing, and runs nothing.
    reload(&app, &author, "", "widget:writer-fees,widget:new-subscribers")
        .await
        .assert_ok()
        .assert_halogen_partial_reload()
        .missing("widget:writer-fees")
        .missing("widget:new-subscribers");
    assert_eq!(queries.count(), 0);

    let fees = app
        .get("/admin/forge")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .widget_data::<WriterFees>()
        .await;
    assert_eq!(
        (fees.stats[0].label.as_str(), &fees.stats[0].value),
        ("Fees", &json!(3_500_000))
    );
    assert_eq!(fees.stats[1].value, 2_000_000);
    assert!(queries.count() > 0);
    Ok(())
}

#[laravel::test]
async fn the_writers_fees_are_nothing_before_a_post_is_published(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    create!(Post::factory() { fee: 900_000 }).recycle(&forge).await?;

    reload(&app, &admin, "", "widget:writer-fees")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:writer-fees.stats.0.value", 0)
        .equals("widget:writer-fees.stats.0.numeric.currency", "VND")
        .equals("widget:writer-fees.stats.1.value", Value::Null);
    Ok(())
}

#[laravel::test]
async fn a_widget_that_fails_is_rescued_while_the_others_load(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    create!(Post::factory().published() { user: &admin })
        .recycle(&forge)
        .await?;
    // The pending comments' table is gone.
    laravel::db::default_connection()?.schema().drop("comments").await?;

    let response = reload(&app, &admin, "", "widget:pending-comments,widget:next-meetup").await;
    response
        .assert_ok()
        .assert_halogen_partial_reload()
        .missing("widget:pending-comments")
        .equals("widget:next-meetup.title", json!(null));
    assert_eq!(
        response.assert_inertia().page().metadata.rescued_props,
        ["widget:pending-comments"]
    );
    Ok(())
}

#[laravel::test]
async fn the_new_subscribers_chart_is_cached_for_each_user_and_time_zone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let moderator = staff(Role::Moderator).await?;
    Subscriber::factory().count(2).recycle(&forge).create().await?;
    let chart = |user| reload(&app, user, "", "widget:new-subscribers");

    let page = chart(&admin).await.assert_halogen_partial_reload();
    page.equals("widget:new-subscribers.type", "line")
        .has_count("widget:new-subscribers.labels", 30);
    assert_eq!(total(&page, "new-subscribers"), 2.0);

    Subscriber::factory().recycle(&forge).create().await?;
    // The chart is cached for ten minutes, for each user.
    assert_eq!(
        total(&chart(&admin).await.assert_halogen_partial_reload(), "new-subscribers"),
        2.0
    );
    assert_eq!(
        total(
            &chart(&moderator).await.assert_halogen_partial_reload(),
            "new-subscribers"
        ),
        3.0
    );
    let mut abroad = User::find_or_fail(admin.id).await?;
    abroad.update().timezone(Some("Europe/Berlin".to_owned())).await?;
    assert_eq!(
        total(&chart(&abroad).await.assert_halogen_partial_reload(), "new-subscribers"),
        3.0
    );
    Ok(())
}

#[laravel::test]
async fn the_filters_are_validated_before_any_widget_reads_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let news = create!(Category {
        publication: &forge,
        name: "News",
        slug: "news"
    })
    .await?;
    let at = |day: civil::Date| -> laravel::Result<Timestamp> { Ok(day.at(12, 0, 0, 0).in_tz("UTC")?.timestamp()) };
    let (from, to) = (civil::date(2026, 10, 1), civil::date(2026, 10, 7));
    for published_at in [at(civil::date(2026, 10, 3))?, at(civil::date(2026, 11, 3))?] {
        create!(Post::factory().published() { category_id: news.id, published_at: published_at })
            .recycle(&forge)
            .await?;
        create!(Subscriber::factory() { created_at: published_at })
            .recycle(&forge)
            .await?;
    }
    let props = "widget:new-subscribers,widget:posts-by-category,filters,filterErrors";

    let page = reload(&app, &admin, &format!("filters[from]={from}&filters[to]={to}"), props)
        .await
        .assert_halogen_partial_reload();
    page.equals("filters", json!({ "from": "2026-10-01", "to": "2026-10-07" }))
        .equals("filterErrors", json!({}))
        .has_count("widget:new-subscribers.labels", 7)
        .equals("widget:new-subscribers.labels.0", "2026-10-01")
        .equals("widget:posts-by-category.labels", json!(["News"]))
        .equals("widget:posts-by-category.datasets.0.data", json!([1.0]));
    assert_eq!(total(&page, "new-subscribers"), 1.0);

    // Invalid filters are rejected: the form shows them with their errors, and the widgets read the
    // defaults, every published post.
    let page = reload(&app, &admin, "filters[from]=2026-10-07&filters[to]=2026-10-01", props)
        .await
        .assert_ok()
        .assert_halogen_partial_reload();
    page.has("filterErrors.to")
        .equals("widget:posts-by-category.datasets.0.data", json!([2.0]));
    reload(&app, &admin, "filters[from]=someday", "filterErrors")
        .await
        .assert_halogen_partial_reload()
        .has("filterErrors.from");
    Ok(())
}

#[laravel::test]
async fn the_pending_comments_page_under_their_own_name(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().published().recycle(&forge).create().await?;
    for _ in 0..11 {
        create!(Comment::factory().status(CommentStatus::Pending) { post: &post })
            .recycle(&forge)
            .await?;
    }
    create!(Comment::factory().status(CommentStatus::Approved) { post: &post })
        .recycle(&forge)
        .await?;

    // The page's own `sort` isn't the widget's. The widget pages as the moderation queue's table does,
    // by cursor, under its own name in the query string.
    let page = reload(&app, &moderator, "sort=author_name", "widget:pending-comments")
        .await
        .assert_halogen_partial_reload();
    page.equals(
        "widget:pending-comments.query.sort",
        json!([{ "name": "created_at", "descending": true }]),
    )
    .equals("widget:pending-comments.query.tab", "pending")
    .equals("widget:pending-comments.records.per_page", 10)
    .equals("widget:pending-comments.records.prev_cursor", Value::Null)
    .has_count("widget:pending-comments.records.data", 10)
    .equals("widget:pending-comments.resource.table.toolbarActions", json!([]))
    .equals("widget:pending-comments.paginated", true)
    // Its footer counts the comment past its first page too, and a page that scrolls on has no sum of its own.
    .equals(
        "widget:pending-comments.summaries",
        json!({ "all": { "body": { "count": 11 } } }),
    );
    let next = page
        .prop("widget:pending-comments.records.next_cursor")
        .and_then(Value::as_str)
        .expect("the widget's first page leads to the next")
        .to_owned();

    reload(
        &app,
        &moderator,
        &format!("pending-comments[cursor]={next}"),
        "widget:pending-comments",
    )
    .await
    .assert_halogen_partial_reload()
    .has_count("widget:pending-comments.records.data", 1)
    .equals("widget:pending-comments.records.next_cursor", Value::Null);
    // Nor is the page's own `cursor`.
    reload(&app, &moderator, &format!("cursor={next}"), "widget:pending-comments")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:pending-comments.records.prev_cursor", Value::Null)
        .has_count("widget:pending-comments.records.data", 10);
    Ok(())
}

#[laravel::test]
async fn the_pending_comments_open_the_tab_the_moderator_picks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().published().recycle(&forge).create().await?;
    for status in [CommentStatus::Pending, CommentStatus::Approved, CommentStatus::Spam] {
        create!(Comment::factory().status(status) { post: &post, author_name: format!("{status:?}") })
            .recycle(&forge)
            .await?;
    }
    let tab = |query: &'static str| reload(&app, &moderator, query, "widget:pending-comments");

    // The widget opens on the pending comments, and a click on another tab opens that one.
    tab("")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:pending-comments.query.tab", "pending");
    for (query, name, author) in [
        ("pending-comments[tab]=approved", "approved", "Approved"),
        (
            "pending-comments[tab]=spam&pending-comments[sort]=-created_at",
            "spam",
            "Spam",
        ),
        ("pending-comments[tab]=pending", "pending", "Pending"),
    ] {
        tab(query)
            .await
            .assert_halogen_partial_reload()
            .equals("widget:pending-comments.query.tab", name)
            .has_count("widget:pending-comments.records.data", 1)
            .equals("widget:pending-comments.records.data.0.author_name", author);
    }
    // A filter keeps the tab that the query string names, as on the queue.
    tab("pending-comments[tab]=spam&pending-comments[filter][trashed]=0")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:pending-comments.query.tab", "spam");
    Ok(())
}

#[laravel::test]
async fn the_next_meetup_shows_with_its_venues_place(app: Application) -> laravel::Result<()> {
    let viewer = staff(Role::Viewer).await?;
    let next = || reload(&app, &viewer, "", "widget:next-meetup");

    next().await.assert_halogen_partial_reload().equals(
        "widget:next-meetup",
        json!({
            "title": null,
            "startsAt": null,
            "venue": null,
            "location": null,
            "calendarUrl": null,
            "words": {
                "none": "No meetup is planned",
                "inPerson": "In person",
                "online": "Online",
                "when": "When",
                "where": "Where",
                "calendar": "See the month on the calendar",
                "openMap": "Open the map at :place",
            },
        }),
    );

    let place = Location {
        lat: 21.0285,
        lng: 105.8542,
    };
    let venue = create!(Venue::factory() { name: "The Hanoi Hub", location: place }).await?;
    create!(Meetup::factory() { title: "Rust Hanoi", venue_id: venue.id }).await?;
    create!(Meetup::factory() { title: "Held last month", starts_at: Timestamp::now() - (30 * 24).hours() }).await?;
    create!(Meetup::factory() { title: "Later", starts_at: Timestamp::now() + (60 * 24).hours() }).await?;
    let page = next().await.assert_halogen_partial_reload();
    page.equals("widget:next-meetup.title", "Rust Hanoi")
        .equals("widget:next-meetup.venue", "The Hanoi Hub")
        .equals(
            "widget:next-meetup.location",
            json!({ "lat": 21.0285, "lng": 105.8542 }),
        );
    // Its month on the meetups' calendar, through the resource's typed URL.
    let calendar = page
        .prop("widget:next-meetup.calendarUrl")
        .and_then(Value::as_str)
        .expect("the link to the calendar")
        .to_owned();
    assert!(
        calendar.starts_with("http://localhost/admin/forge/meetups?layout=calendar&date="),
        "{calendar}"
    );
    Ok(())
}

#[laravel::test]
async fn a_trend_buckets_rows_by_their_calendar_date(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    for time in [
        "2026-11-29T08:00:00Z",
        "2026-11-30T23:59:59Z",
        "2026-12-01T00:00:00Z",
        "2026-12-01T12:30:00Z",
        "2026-12-03T00:00:00Z",
        "2027-01-15T10:00:00Z",
    ] {
        let created_at: Timestamp = time.parse()?;
        create!(Subscriber::factory() { created_at: created_at })
            .recycle(&forge)
            .await?;
    }
    let trend = async |trend: Trend<Subscriber>| -> laravel::Result<Vec<(String, f64)>> {
        Ok(trend
            .count()
            .await?
            .into_iter()
            .map(|value| (value.label(), value.aggregate))
            .collect())
    };
    let count = || Trend::of(Subscriber::query(), Subscriber::created_at);
    // The range compares the column itself, which its index finds, and the date only buckets it.
    let ranged = Queries::matching(|sql| {
        let filter = sql
            .split(" where ")
            .nth(1)
            .and_then(|rest| rest.split(" group by ").next());
        filter.is_some_and(|filter| {
            filter.contains("subscribers.created_at >=")
                && filter.contains("subscribers.created_at <")
                && !filter.contains("date(")
        })
    });

    let daily = count()
        .per(Interval::Day)
        .between(civil::date(2026, 11, 30), civil::date(2026, 12, 2));
    assert_eq!(
        trend(daily).await?,
        [
            ("2026-11-30".into(), 1.0),
            ("2026-12-01".into(), 2.0),
            ("2026-12-02".into(), 0.0)
        ]
    );
    assert_eq!(ranged.count(), 1);
    // Weeks start on Monday, unless the trend says otherwise, and read alike on every database.
    let weekly = || {
        count()
            .per(Interval::Week)
            .between(civil::date(2026, 11, 23), civil::date(2026, 12, 6))
    };
    assert_eq!(
        trend(weekly()).await?,
        [("2026-11-23".into(), 1.0), ("2026-11-30".into(), 4.0)]
    );
    assert_eq!(
        trend(weekly().first_day_of_week(Weekday::Sunday)).await?,
        [
            ("2026-11-22".into(), 0.0),
            ("2026-11-29".into(), 5.0),
            ("2026-12-06".into(), 0.0)
        ]
    );
    let hourly = count()
        .per(Interval::Hour)
        .between(civil::date(2026, 12, 1), civil::date(2026, 12, 1));
    let hours = trend(hourly).await?;
    assert_eq!(hours.len(), 24);
    assert_eq!(hours[0], ("2026-12-01T00:00:00Z".into(), 1.0));
    assert_eq!(hours[12], ("2026-12-01T12:00:00Z".into(), 1.0));
    assert_eq!(hours.iter().map(|(_, count)| count).sum::<f64>(), 2.0);
    let minutes = trend(
        count()
            .per(Interval::Minute)
            .between(civil::date(2026, 12, 1), civil::date(2026, 12, 1)),
    )
    .await?;
    assert_eq!(minutes.len(), 24 * 60);
    assert_eq!(minutes[12 * 60 + 30], ("2026-12-01T12:30:00Z".into(), 1.0));
    let monthly = count()
        .per(Interval::Month)
        .between(civil::date(2026, 11, 1), civil::date(2027, 1, 31));
    assert_eq!(
        trend(monthly).await?,
        [
            ("2026-11-01".into(), 2.0),
            ("2026-12-01".into(), 3.0),
            ("2027-01-01".into(), 1.0)
        ]
    );
    let yearly = count()
        .per(Interval::Year)
        .between(civil::date(2026, 1, 1), civil::date(2027, 12, 31));
    assert_eq!(
        trend(yearly).await?,
        [("2026-01-01".into(), 5.0), ("2027-01-01".into(), 1.0)]
    );
    Ok(())
}

#[laravel::test]
async fn the_posts_by_section_are_counted_in_one_grouped_query(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let news = create!(Category {
        publication: &forge,
        name: "News",
        slug: "news"
    })
    .await?;
    let guides = create!(Category {
        publication: &forge,
        name: "Guides",
        slug: "guides"
    })
    .await?;
    for section in [&news, &news, &guides] {
        create!(Post::factory().published() { category_id: section.id })
            .recycle(&forge)
            .await?;
    }
    create!(Post::factory() { category_id: guides.id })
        .recycle(&forge)
        .await?;
    Post::factory().published().recycle(&forge).create().await?;
    let grouped = Queries::matching(|sql| names(sql, "posts") && sql.contains(" group by "));
    // The Comments badge of the visit that the reload starts from reads the comments of The Forge's posts.
    let posts = Queries::matching(|sql| names(sql, "posts") && !names(sql, "comments"));

    reload(&app, &admin, "", "widget:posts-by-category")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:posts-by-category.type", "doughnut")
        .equals("widget:posts-by-category.labels", json!(["Guides", "News"]))
        .equals("widget:posts-by-category.datasets.0.data", json!([1.0, 2.0]));
    assert_eq!((grouped.count(), posts.count()), (1, 1));
    Ok(())
}

#[laravel::test]
async fn a_stat_adds_up_a_column(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    for (fee, reading_time) in [(Some(1_050_000), Some(4)), (Some(200_000), Some(7)), (None, None)] {
        create!(Post::factory() { fee: fee, reading_time: reading_time })
            .recycle(&forge)
            .await?;
    }

    let value = |stat: Stat| serde_json::to_value(stat).map(|stat| stat["value"].clone());
    let posts = || Stat::of(Post::query());
    assert_eq!(value(posts().count().await?)?, json!(3));
    assert_eq!(value(posts().sum(Post::fee).await?)?, json!(1_250_000));
    assert_eq!(value(posts().sum(Post::reading_time).await?)?, json!(11));
    assert_eq!(value(posts().avg(Post::reading_time).await?)?, json!(5.5));
    assert_eq!(value(posts().min(Post::reading_time).await?)?, json!(4));
    assert_eq!(value(posts().max(Post::fee).await?)?, json!(1_050_000));
    let none = || Stat::of(Post::query().filter(Post::id.eq(0)));
    assert_eq!(value(none().sum(Post::fee).await?)?, json!(0), "no rows add up to 0");
    assert_eq!(
        value(none().max(Post::fee).await?)?,
        Value::Null,
        "no rows have no largest value"
    );
    Ok(())
}

#[laravel::test]
async fn the_overview_counts_the_readers_comments_and_meetups_ahead(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    Subscriber::factory().recycle(&forge).create().await?;
    create!(Subscriber::factory() { status: SubscriberStatus::Unsubscribed })
        .recycle(&forge)
        .await?;
    Comment::factory()
        .status(CommentStatus::Pending)
        .recycle(&forge)
        .create()
        .await?;
    Comment::factory()
        .status(CommentStatus::Spam)
        .recycle(&forge)
        .create()
        .await?;
    Meetup::factory().create().await?;
    create!(Meetup::factory() { starts_at: Timestamp::now() - (24).hours() }).await?;

    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.equals("widget:audience-overview.stats.0.value", 1)
        .has_count("widget:audience-overview.stats.0.chart", 30)
        .equals("widget:audience-overview.stats.1.value", 1)
        .equals(
            "widget:audience-overview.stats.1.url",
            "http://localhost/admin/forge/comments?tab=pending",
        )
        .equals("widget:audience-overview.stats.2.value", 1);
    Ok(())
}

#[laravel::test]
async fn the_new_subscribers_are_compared_with_the_thirty_days_before(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let days_ago = |days: i64| Timestamp::now() - (days * 24).hours();
    for created_at in [
        days_ago(1),
        days_ago(2),
        days_ago(3),
        days_ago(40),
        days_ago(45),
        days_ago(90),
    ] {
        create!(Subscriber::factory() { created_at: created_at })
            .recycle(&forge)
            .await?;
    }

    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("widget:audience-overview.stats.0.label", "New subscribers")
        .equals("widget:audience-overview.stats.0.value", 3)
        .equals(
            "widget:audience-overview.stats.0.comparison",
            json!({ "change": 0.5, "days": 30 }),
        );
    Ok(())
}

#[laravel::test]
async fn approving_from_the_dashboard_is_authorized_as_the_row_action_is(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    let comment = Comment::factory()
        .status(CommentStatus::Pending)
        .recycle(&forge)
        .create()
        .await?;
    let state = format!("widget:pending-comments.recordActions.{}.approve", comment.id);

    // The widget offers the queue's row actions, each in the state that the queue gives it.
    reload(&app, &moderator, "", "widget:pending-comments")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:pending-comments.resource.table.recordActions.0.name", "approve")
        .equals(
            "widget:pending-comments.resource.table.recordActions.0.optimistic",
            json!({ "status": "approved" }),
        )
        .has(&format!("{state}.version"));
    reload(&app, &author, "", "widget:pending-comments")
        .await
        .assert_halogen_partial_reload()
        .missing(&state);

    // It runs through the queue's own action, under the action's authorization.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_past_challenge(&author)
        .from("/admin/forge")
        .await
        .assert_forbidden();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment approved");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    Ok(())
}

#[laravel::test]
async fn the_section_filter_counts_its_subsections_among_the_sections_the_user_may_list(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let contributor = staff(Role::Contributor).await?;
    let news = create!(Category {
        publication: &forge,
        name: "News",
        slug: "news"
    })
    .await?;
    let rust = create!(Category {
        publication: &forge,
        name: "Rust",
        slug: "rust",
        parent_id: news.id
    })
    .await?;
    let go = create!(Category {
        publication: &forge,
        name: "Go",
        slug: "go",
        parent_id: news.id
    })
    .await?;
    let reviews = create!(Category {
        publication: &forge,
        name: "Reviews",
        slug: "reviews"
    })
    .await?;
    for subcategory in [rust.id, rust.id, go.id] {
        create!(Post::factory().published() { category_id: news.id, subcategory_id: subcategory })
            .recycle(&forge)
            .await?;
    }
    create!(Post::factory().published() { category_id: reviews.id })
        .recycle(&forge)
        .await?;
    let props = "dashboard,widget:posts-by-category,filters,filterErrors";

    // The section sits beside the days, and the chart splits the chosen one into its subsections.
    let page = reload(&app, &admin, &format!("filters[category_id]={}", news.id), props)
        .await
        .assert_halogen_partial_reload();
    page.equals("dashboard.url", "/admin/forge")
        .equals("dashboard.persistFilters", true)
        .equals("dashboard.filters.components.1.component", "Select")
        .equals("dashboard.filters.components.1.name", "category_id")
        .equals("filters.category_id", news.id)
        .equals("filterErrors", json!({}))
        .equals("dashboard.widgets.3.heading", "Published posts by subsection")
        .equals("widget:posts-by-category.labels", json!(["Go", "Rust"]))
        .equals("widget:posts-by-category.datasets.0.data", json!([1.0, 2.0]));
    // The page names the chosen section, whose label the select shows before its options load.
    app.get(format!("/admin/forge?filters[category_id]={}", news.id))
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("optionLabels.category_id", "News");

    // A section that isn't one is refused, and the chart counts every section.
    reload(&app, &admin, "filters[category_id]=999999", props)
        .await
        .assert_halogen_partial_reload()
        .has("filterErrors.category_id")
        .equals("widget:posts-by-category.labels", json!(["News", "Reviews"]));

    // The dashboard serves the select's options itself, under the sections' resource's policy.
    let options: Value = app
        .halogen()
        .tenant(&forge)
        .search("Rev")
        .dashboard_options::<AdminDashboard>(DashboardFilters::category_id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        options,
        json!([{ "value": reviews.id.to_string(), "label": "Reviews" }])
    );
    app.halogen()
        .tenant(&forge)
        .dashboard_options::<AdminDashboard>(DashboardFilters::category_id)
        .acting_as_past_challenge(&contributor)
        .await
        .assert_forbidden();
    // An editor files a contributor's posts, so the filter isn't theirs, and its value is ignored.
    reload(&app, &contributor, &format!("filters[category_id]={}", news.id), props)
        .await
        .assert_halogen_partial_reload()
        .missing("dashboard.filters.components.1")
        .missing("filters.category_id");
    app.halogen()
        .tenant(&forge)
        .dashboard_options::<AdminDashboard>(DashboardFilters::from)
        .acting_as_past_challenge(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_audience_dashboard_is_the_community_teams(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    Subscriber::factory()
        .status(SubscriberStatus::Bounced)
        .recycle(&forge)
        .create()
        .await?;
    Subscriber::factory()
        .status(SubscriberStatus::Bounced)
        .recycle(&forge)
        .create()
        .await?;
    let reader = Subscriber::factory().recycle(&forge).create().await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .page::<AudienceDashboard>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Halogen/Dashboard")
        .equals("dashboard.title", "Audience")
        .equals("dashboard.url", "/admin/forge/audience")
        .equals("dashboard.filtersInModal", true)
        .missing("dashboard.persistFilters")
        .equals("dashboard.filters.components.0.component", "DateRangePicker")
        .has_count("dashboard.filters.components", 1)
        .equals("dashboard.widgets.0.visibleFrom", "lg")
        .assert_widget_visible::<NewSubscribers>()
        .assert_page_action_visible::<RemoveBouncedReaders>();
    assert_eq!(widget_names(&page), ["new-subscribers", "pending-comments"]);
    let navigation = page.prop("panel.navigation").unwrap().to_string();
    assert!(navigation.contains(r#""url":"/admin/forge/audience""#), "{navigation}");

    // Readers' addresses are private: a writer neither opens the dashboard nor finds it in the sidebar.
    app.halogen()
        .tenant(&forge)
        .page::<AudienceDashboard>()
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    let sidebar = app
        .get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    assert!(
        !sidebar
            .prop("panel.navigation")
            .unwrap()
            .to_string()
            .contains("/admin/forge/audience")
    );
    app.halogen()
        .tenant(&forge)
        .call_page_action::<AudienceDashboard, RemoveBouncedReaders>(())
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();

    // The header's action clears the bounced readers out of the mailing list.
    app.halogen()
        .tenant(&forge)
        .call_page_action::<AudienceDashboard, RemoveBouncedReaders>(())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/audience")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "2 bounced readers were removed");
    let left: Vec<i64> = Subscriber::query()
        .get()
        .await?
        .into_iter()
        .map(|subscriber| subscriber.id)
        .collect();
    assert_eq!(left, [reader.id]);
    Ok(())
}

#[laravel::test]
async fn each_of_the_staff_has_one_layout_which_keeps_what_the_page_did_not_name(
    app: Application,
) -> laravel::Result<()> {
    forge().await?;
    let admin = staff(Role::Admin).await?;
    let arrange = |sent: Value| {
        app.put("/admin/forge/layout")
            .from("/admin/forge")
            .acting_as_past_challenge(&admin)
            .json(sent)
    };
    for shown in [["next-meetup", "writer-fees"], ["writer-fees", "next-meetup"]] {
        arrange(json!({ "widgets": shown.map(|name| json!({ "name": name })), "hidden": ["posts-by-category"] }))
            .await
            .assert_redirect_to("/admin/forge");
    }
    let mut layout = DashboardLayout::query().sole().await?;
    assert_eq!(
        layout.widgets,
        json!([
            { "name": "writer-fees" },
            { "name": "next-meetup" },
            { "name": "posts-by-category", "hidden": true },
        ])
    );
    let home = async || {
        app.get("/admin/forge")
            .acting_as_past_challenge(&admin)
            .await
            .assert_ok()
            .assert_halogen()
    };
    let page = home().await;
    assert_eq!(
        widget_names(&page),
        [
            "audience-overview",
            "writer-fees",
            "new-subscribers",
            "pending-comments",
            "next-meetup"
        ]
    );
    page.equals("dashboard.layout.isCustomized", true)
        .equals("dashboard.layout.hidden.0.name", "posts-by-category")
        .equals("dashboard.layout.hidden.1.name", "posts-per-week");

    // What no layout keeps is left out, rather than failing the page.
    let unreadable =
        json!(["next-meetup", { "name": 4 }, { "name": "writer-fees", "columnSpan": "half", "hidden": true }]);
    layout.update().widgets(unreadable).await?;
    let page = home().await;
    assert!(!widget_names(&page).contains(&"writer-fees".to_owned()));
    Ok(())
}

#[laravel::test]
async fn a_dashboard_refuses_what_is_no_layout(app: Application) -> laravel::Result<()> {
    forge().await?;
    let admin = staff(Role::Admin).await?;
    let many: Vec<String> = (0..201).map(|index| format!("widget-{index}")).collect();
    for (sent, field) in [
        (json!({ "widgets": [] }), "hidden"),
        (
            json!({ "widgets": [{ "columnSpan": 1 }], "hidden": [] }),
            "widgets.0.name",
        ),
        (json!({ "widgets": [{ "name": " " }], "hidden": [] }), "widgets.0.name"),
        (
            json!({ "widgets": [{ "name": "next-meetup", "columnSpan": 0 }], "hidden": [] }),
            "widgets.0.columnSpan",
        ),
        (
            json!({ "widgets": [{ "name": "next-meetup", "columnSpan": 256 }], "hidden": [] }),
            "widgets.0.columnSpan",
        ),
        (
            json!({ "widgets": [{ "name": "next-meetup" }, { "name": "next-meetup" }], "hidden": [] }),
            "widgets.1.name",
        ),
        (
            json!({ "widgets": [{ "name": "next-meetup" }], "hidden": ["next-meetup"] }),
            "hidden.0",
        ),
        (json!({ "widgets": [], "hidden": many }), "hidden"),
    ] {
        app.put("/admin/forge/layout")
            .acting_as_past_challenge(&admin)
            .json(sent)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    assert_eq!(DashboardLayout::query().count().await?, 0);
    Ok(())
}
