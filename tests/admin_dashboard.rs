//! The dashboard (T11.1–T11.3): its widgets, each authorized before it computes anything and loaded
//! after the page, its typed aggregates, its table widget and its validated filters.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::admin::resources::TagResource;
use app::models::{Post, Tag, User};
use halogen::testing::prelude::*;
use halogen::widgets::{Interval, Stat, Trend};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};
use serde_json::{Value, json};

// The widgets that `make:halogen-widget` writes, compiled against the demo's models and resources.
#[path = "fixtures/widgets/recent_posts.rs"]
mod recent_posts;
#[path = "fixtures/widgets/sales_chart.rs"]
mod sales_chart;
#[path = "fixtures/widgets/sales_overview.rs"]
mod sales_overview;

/// `crate::models` and `crate::admin::resources`, which the generated widgets import.
mod models {
    pub use app::models::User;
}

mod admin {
    pub mod resources {
        pub use app::admin::resources::PostResource;
    }
}

const WIDGETS: [&str; 4] = ["posts-overview", "activity", "post-costs", "latest-posts"];

/// The panel's asset version, which a partial reload sends.
async fn version(app: &Application, user: &User) -> String {
    app.get("/admin")
        .acting_as(user)
        .await
        .assert_inertia()
        .page()
        .version
        .clone()
}

/// Reloads the dashboard at `/admin?{query}` for the props named in `props` alone, as a widget's
/// deferred load, a poll or a forged request does.
async fn reload(app: &Application, user: &User, query: &str, props: &str) -> TestResponse {
    reload_page(app, user, &format!("/admin?{query}"), "Halogen/Dashboard", props).await
}

/// Reloads the page of `component` at `url` for the props named in `props` alone.
async fn reload_page(app: &Application, user: &User, url: &str, component: &str, props: &str) -> TestResponse {
    let version = version(app, user).await;
    app.get(url)
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", component)
        .header("x-inertia-partial-data", props)
        .acting_as(user)
        .await
}

/// Counts the queries that add up the posts' cost from now on.
fn cost_queries() -> Arc<AtomicUsize> {
    let counts = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&counts);
    laravel::db::listen(move |query| {
        if query.sql.contains("\"cost\"") {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    counts
}

fn widget_names(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("dashboard.widgets")
        .and_then(Value::as_array)
        .expect("the dashboard lists its widgets")
        .iter()
        .map(|widget| widget["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

async fn post_by(user: &User) -> laravel::Result<Post> {
    Post::factory().for_(Post::user, user).create().await
}

#[laravel::test]
async fn the_dashboard_lists_its_widgets_and_defers_their_data(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;

    let response = app.get("/admin").acting_as(&admin).await;
    let page = response.assert_ok().assert_halogen();
    page.component("Halogen/Dashboard")
        .equals("dashboard.title", "Dashboard")
        .equals("dashboard.columns", json!({ "md": 2 }))
        .equals("dashboard.widgets.0.component", "StatsOverviewWidget")
        .equals("dashboard.widgets.0.columnSpan", json!({ "default": "full" }))
        .equals("dashboard.widgets.1.component", "ChartWidget")
        .equals("dashboard.widgets.1.heading", "Activity")
        .equals("dashboard.widgets.3.component", "TableWidget")
        .equals("dashboard.filters.components.0.children.0.name", "status")
        .equals("filterErrors", json!({}));
    assert_eq!(widget_names(&page), WIDGETS);
    // Each widget loads in a group of its own, right after the page.
    let inertia = response.assert_inertia();
    let deferred = &inertia.page().metadata.deferred_props;
    for name in WIDGETS {
        page.missing(&format!("widget:{name}"));
        assert_eq!(deferred[name], [format!("widget:{name}")]);
    }
    Ok(())
}

#[laravel::test]
async fn a_widget_the_user_may_not_see_is_never_computed(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    let author = create!(User::factory() { email: "ann@author.test" }).await?;
    create!(Post::factory() { cost: Some(12.5) }).await?;
    let queries = cost_queries();

    let page = app.get("/admin").acting_as(&author).await.assert_halogen();
    assert_eq!(widget_names(&page), ["posts-overview", "activity", "latest-posts"]);
    // A partial reload that asks for it anyway finds nothing, and runs nothing.
    reload(&app, &author, "", "widget:post-costs")
        .await
        .assert_ok()
        .assert_halogen()
        .missing("widget:post-costs");
    assert_eq!(queries.load(Ordering::SeqCst), 0);

    reload(&app, &admin, "", "widget:post-costs")
        .await
        .assert_halogen()
        .equals("widget:post-costs.stats.0.label", "Total cost (USD)")
        .equals("widget:post-costs.stats.0.value", 12.5);
    assert!(queries.load(Ordering::SeqCst) > 0);
    Ok(())
}

#[laravel::test]
async fn a_widget_that_fails_is_rescued_while_the_others_load(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    post_by(&admin).await?;
    // The activity chart counts the comments, whose table is gone.
    laravel::db::default_connection()?.schema().drop("comments").await?;

    let response = reload(&app, &admin, "", "widget:activity,widget:posts-overview").await;
    let page = response.assert_ok().assert_halogen();
    page.missing("widget:activity")
        .equals("widget:posts-overview.stats.0.value", 1);
    assert_eq!(
        response.assert_inertia().page().metadata.rescued_props,
        ["widget:activity"]
    );
    Ok(())
}

#[laravel::test]
async fn a_cached_stat_is_kept_apart_for_each_user(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    let author = create!(User::factory() { email: "ann@author.test" }).await?;
    post_by(&admin).await?;
    post_by(&admin).await?;
    post_by(&author).await?;
    let posts = |user| reload(&app, user, "", "widget:posts-overview");

    // Authors count only their own posts, which the post resource's query scope gives them.
    posts(&admin)
        .await
        .assert_halogen()
        .equals("widget:posts-overview.stats.0.value", 3);
    posts(&author)
        .await
        .assert_halogen()
        .equals("widget:posts-overview.stats.0.value", 1);
    post_by(&author).await?;
    // The overview caches its stats for a minute, for each user.
    posts(&author)
        .await
        .assert_halogen()
        .equals("widget:posts-overview.stats.0.value", 1);
    posts(&admin)
        .await
        .assert_halogen()
        .equals("widget:posts-overview.stats.0.value", 3);
    Ok(())
}

#[laravel::test]
async fn the_filters_are_validated_before_any_widget_reads_them(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    create!(Post::factory() { user_id: admin.id, status: "published" }).await?;
    post_by(&admin).await?;

    let page = reload(
        &app,
        &admin,
        "filters[status]=published",
        "widget:latest-posts,filters,filterErrors",
    )
    .await
    .assert_halogen();
    page.equals("filters", json!({ "status": "published", "published_only": false }))
        .equals("filterErrors", json!({}))
        .has_count("widget:latest-posts.records.data", 1)
        .equals("widget:latest-posts.query.filters.status", json!(["published"]));

    // An invalid filter is rejected: the form shows it with its error, and the widgets read the
    // defaults, all the posts.
    let page = reload(
        &app,
        &admin,
        "filters[status]=archived&filters[from]=someday",
        "widget:latest-posts,filters,filterErrors",
    )
    .await
    .assert_ok()
    .assert_halogen();
    page.equals("filters", json!({ "status": "archived", "from": "someday" }))
        .has("filterErrors.status")
        .has("filterErrors.from")
        .has_count("widget:latest-posts.records.data", 2);
    Ok(())
}

#[laravel::test]
async fn a_boolean_filter_reads_from_the_query_string(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    create!(Post::factory().published() { user: &admin }).await?;
    post_by(&admin).await?;

    // The toggle's `true` arrives as text, and reads as the boolean that its field takes.
    let page = reload(
        &app,
        &admin,
        "filters[published_only]=true",
        "widget:latest-posts,filters,filterErrors",
    )
    .await
    .assert_halogen();
    page.equals("filters.published_only", true)
        .equals("filterErrors", json!({}))
        .has_count("widget:latest-posts.records.data", 1)
        .equals("widget:latest-posts.query.filters.published", "true");

    let page = reload(
        &app,
        &admin,
        "filters[published_only]=false",
        "widget:latest-posts,filters,filterErrors",
    )
    .await
    .assert_halogen();
    page.equals("filters.published_only", false)
        .equals("filterErrors", json!({}))
        .has_count("widget:latest-posts.records.data", 2);
    Ok(())
}

#[laravel::test]
async fn a_table_widget_keeps_its_state_under_its_name(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    for _ in 0..12 {
        post_by(&admin).await?;
    }

    // The post table pages by cursor. The page's own `cursor` isn't the widget's.
    let page = reload(&app, &admin, "cursor=bogus&sort=title", "widget:latest-posts")
        .await
        .assert_halogen();
    page.equals("widget:latest-posts.query.sort", "created_at")
        .equals("widget:latest-posts.query.descending", true)
        .equals("widget:latest-posts.records.per_page", 10)
        .has_count("widget:latest-posts.records.data", 10)
        .equals("widget:latest-posts.resource.table.recordActions", json!([]));
    let next = page
        .prop("widget:latest-posts.records.next_cursor")
        .and_then(Value::as_str)
        .expect("a second page")
        .to_owned();

    let query = format!("latest-posts[cursor]={next}&latest-posts[sort]=-created_at");
    reload(&app, &admin, &query, "widget:latest-posts")
        .await
        .assert_halogen()
        .has_count("widget:latest-posts.records.data", 2);
    Ok(())
}

#[laravel::test]
async fn a_resources_widgets_read_its_list_query_and_show_on_its_records(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "ada@admin.test" }).await?;
    let rust = create!(Tag { name: "rust" }).await?;
    create!(Tag { name: "trust" }).await?;
    create!(Tag { name: "laravel" }).await?;
    let tags = || app.halogen::<User>();

    tags()
        .search("rust")
        .index::<TagResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("headerWidgets.0.name", "tags-overview")
        .equals("footerWidgets", json!([]))
        .missing("widget:tags-overview");
    let url = tags().search("rust").index_url::<TagResource>();
    reload_page(&app, &admin, &url, "Halogen/Resources/Index", "widget:tags-overview")
        .await
        .assert_halogen()
        .equals("widget:tags-overview.stats.0.value", 2)
        .equals("widget:tags-overview.stats.0.description", "Named like “rust”");

    let url = tags().edit_url::<TagResource>(rust.id);
    reload_page(
        &app,
        &admin,
        &url,
        "Halogen/Resources/Edit",
        "headerWidgets,widget:tags-overview",
    )
    .await
    .assert_halogen()
    .equals("headerWidgets.0.name", "tags-overview")
    .equals("widget:tags-overview.stats.0.value", 3);
    Ok(())
}

/// Posts written at `times`, by one author.
async fn posts_at(times: &[&str]) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    for time in times {
        let created_at: Timestamp = time.parse()?;
        create!(Post::factory() { user_id: author.id, created_at: created_at }).await?;
    }
    Ok(())
}

/// The trend's values, as `(label, value)` pairs.
async fn trend(trend: Trend<Post>) -> laravel::Result<Vec<(String, f64)>> {
    Ok(trend
        .await?
        .into_iter()
        .map(|value| (value.date, value.aggregate))
        .collect())
}

// CI runs this test on PostgreSQL, MySQL and SQLite, which bucket the same rows alike.
#[laravel::test]
async fn a_trend_buckets_rows_by_their_calendar_date_on_every_database(_app: Application) -> laravel::Result<()> {
    posts_at(&[
        "2026-11-29T08:00:00Z",
        "2026-11-30T23:59:59Z",
        "2026-12-01T00:00:00Z",
        "2026-12-01T12:30:00Z",
        "2027-01-15T10:00:00Z",
    ])
    .await?;
    let (from, to) = (civil::date(2026, 11, 30), civil::date(2026, 12, 2));

    let daily = Trend::count(Post::query(), Post::created_at)
        .per(Interval::Day)
        .between(from, to);
    assert_eq!(
        trend(daily).await?,
        [
            ("2026-11-30".into(), 1.0),
            ("2026-12-01".into(), 2.0),
            ("2026-12-02".into(), 0.0)
        ]
    );
    let monthly = Trend::count(Post::query(), Post::created_at)
        .per(Interval::Month)
        .between(civil::date(2026, 11, 1), civil::date(2027, 1, 31));
    assert_eq!(
        trend(monthly).await?,
        [
            ("2026-11".into(), 2.0),
            ("2026-12".into(), 2.0),
            ("2027-01".into(), 1.0)
        ]
    );
    let yearly = Trend::count(Post::query(), Post::created_at)
        .per(Interval::Year)
        .between(civil::date(2026, 1, 1), civil::date(2027, 12, 31));
    assert_eq!(trend(yearly).await?, [("2026".into(), 4.0), ("2027".into(), 1.0)]);
    Ok(())
}

#[laravel::test]
async fn a_stat_adds_up_a_column_on_every_database(_app: Application) -> laravel::Result<()> {
    for (cost, reading_time) in [(Some(10.5), Some(4)), (Some(2.0), Some(7)), (None, None)] {
        create!(Post::factory() { cost: cost, reading_time: reading_time }).await?;
    }

    let value = |stat: halogen::widgets::Stat| serde_json::to_value(stat).map(|stat| stat["value"].clone());
    assert_eq!(value(Stat::count::<Post>().await?)?, json!(3));
    assert_eq!(value(Stat::sum(Post::cost).await?)?, json!(12.5));
    assert_eq!(value(Stat::sum(Post::reading_time).await?)?, json!(11));
    assert_eq!(value(Stat::avg(Post::reading_time).await?)?, json!(5.5));
    assert_eq!(value(Stat::min(Post::reading_time).await?)?, json!(4));
    assert_eq!(value(Stat::max(Post::cost).await?)?, json!(10.5));
    assert_eq!(
        value(
            Stat::sum(Post::cost)
                .query(Post::query().filter(Post::id.eq(0)))
                .await?
        )?,
        Value::Null
    );
    Ok(())
}

#[laravel::test]
async fn make_halogen_widget_writes_each_kind_of_widget() {
    let base = std::env::temp_dir().join(format!("halogen-make-widget-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider);
        })
        .create();
    let generated = |file: &str| fs::read_to_string(base.join("src/admin/widgets").join(file)).unwrap();

    app.command("make:halogen-widget SalesOverview")
        .await
        .assert_successful();
    app.command("make:halogen-widget SalesChart --chart")
        .await
        .assert_successful();
    app.command("make:halogen-widget RecentPosts --table --resource PostResource")
        .await
        .assert_successful()
        .assert_error_output_contains("widgets.add::<crate::admin::widgets::RecentPosts>()");
    app.command("make:halogen-widget Broken --table").await.assert_failed();

    assert_eq!(
        generated("sales_overview.rs"),
        include_str!("fixtures/widgets/sales_overview.rs")
    );
    assert_eq!(
        generated("sales_chart.rs"),
        include_str!("fixtures/widgets/sales_chart.rs")
    );
    assert_eq!(
        generated("recent_posts.rs"),
        include_str!("fixtures/widgets/recent_posts.rs")
    );
    let _ = fs::remove_dir_all(&base);
    // A resource's page lists them as its widgets.
    let widgets = halogen::widgets::Widgets::<User>::new()
        .add::<sales_overview::SalesOverview>()
        .add::<sales_chart::SalesChart>()
        .add::<recent_posts::RecentPosts>();
    assert_eq!(widgets.into_vec().len(), 3);
}
