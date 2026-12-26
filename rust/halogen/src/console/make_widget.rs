use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::model::{self, Crate, Found, Kind as FieldKind};
use super::project::{Edit, Note, PANEL, Project, report};
use super::stub::Uses;

/// The panel's home, which shows the widgets.
pub(super) const DASHBOARD: &str = "src/admin/dashboard.rs";

/// Create a widget for the dashboard or a resource's page: a stats overview, a chart, or a table of
/// a resource's records. The home that `make:halogen-dashboard --home` writes shows it, unless
/// `--without-dashboard` leaves it for a resource's page.
#[command("make:halogen-widget")]
pub(super) async fn make_widget(
    /// The widget, such as `PostsOverview` or `LatestOrders`.
    name: String,
    /// A stats overview, the default: figures side by side, and with `--model`, the model's count.
    #[arg(long)]
    stats: bool,
    /// A line chart, and with `--model`, of the records created each day. `ChartWidget::bar()`,
    /// `area()`, `pie()` or `doughnut()` turn it into another.
    #[arg(long)]
    chart: bool,
    /// A table of the records of the resource that `--resource` names.
    #[arg(long)]
    table: bool,
    /// The resource of a table widget, such as `PostResource`.
    #[arg(long)]
    resource: Option<String>,
    /// Leave the widget off the dashboard, for a resource's page.
    #[arg(long)]
    without_dashboard: bool,
    /// The model whose records the figures or the chart count, such as `Post`. The figures count
    /// several: repeat it for each.
    #[arg(long)]
    model: Vec<String>,
    /// The model's file, relative to the application, when the modules of `src/lib.rs` don't lead to it.
    #[arg(long, value_name = "FILE")]
    path: Option<PathBuf>,
    /// Overwrite the widget, when it exists.
    #[arg(short = 'F', long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = kind(stats, chart, table, resource.as_deref())
        .map(|kind| Options {
            kind,
            models: model,
            path,
            dashboard: !without_dashboard,
            force,
        })
        .and_then(|options| {
            check(&options)?;
            make(&base, &name, &options)
        });
    report(console, made)
}

/// What a widget shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    Stats,
    Chart,
    /// A table of the records of the resource that this names.
    Table(&'a str),
}

/// What `make:halogen-widget` writes: the widget's kind, the models that a stats overview counts or the
/// one that a chart does, the model's file when the modules of `src/lib.rs` don't lead to it, and whether
/// the dashboard shows the widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options<'a> {
    pub(crate) kind: Kind<'a>,
    pub(crate) models: Vec<String>,
    pub(crate) path: Option<PathBuf>,
    pub(crate) dashboard: bool,
    pub(crate) force: bool,
}

impl<'a> Options<'a> {
    /// A widget of `kind` of no model, on the dashboard.
    #[cfg(test)]
    fn of(kind: Kind<'a>) -> Self {
        Self {
            kind,
            models: Vec::new(),
            path: None,
            dashboard: true,
            force: false,
        }
    }
}

fn kind<'a>(stats: bool, chart: bool, table: bool, resource: Option<&'a str>) -> Result<Kind<'a>, String> {
    match (stats, chart, table, resource) {
        (_, false, false, None) => Ok(Kind::Stats),
        (false, true, false, None) => Ok(Kind::Chart),
        (false, false, true, Some(resource)) => Ok(Kind::Table(resource)),
        (false, false, true, None) => Err("A table widget lists a resource's records: name it with --resource.".into()),
        (_, _, false, Some(_)) => Err("Only a table widget takes --resource.".into()),
        _ => Err("Pass one of --stats, --chart and --table.".into()),
    }
}

/// A stats overview or a chart reads what `--model` names, and a table its resource's model.
fn check(options: &Options<'_>) -> Result<(), String> {
    match (options.kind, options.models.as_slice(), &options.path) {
        (Kind::Table(_), [_, ..], _) | (Kind::Table(_), _, Some(_)) => {
            Err("A table widget reads its resource's model, so it takes no --model or --path.".into())
        }
        (_, [], Some(_)) => Err("Name the model in --path with --model.".into()),
        (Kind::Chart, [_, _, ..], _) => Err("A chart counts the records of one model.".into()),
        (_, [_, _, ..], Some(_)) => Err("--path is the file of one model: leave it out to count several.".into()),
        _ => Ok(()),
    }
}

/// Writes `src/admin/widgets/<name>.rs` under the project at `base`, exports it from the `widgets`
/// module of the panel, and adds it to the dashboard.
pub(crate) fn make(base: &Path, name: &str, options: &Options<'_>) -> Result<Vec<Note>, String> {
    let widget = name.studly();
    let project = Project { base };
    let mut notes = write(&project, &widget, options)?;
    // A table and an overview take the whole row, which one figure and five records leave mostly blank.
    let narrow = match options.kind {
        Kind::Table(_) => true,
        Kind::Stats => options.models.len() == 1,
        Kind::Chart => false,
    };
    let added = if options.dashboard {
        project.edit(DASHBOARD, |source| add_to_dashboard(source, &widget, narrow))?
    } else {
        Edit::Unplaced
    };
    match added {
        Edit::Written => notes.push(Note::Done(format!("Added {widget} to the dashboard in {DASHBOARD}."))),
        Edit::Unchanged => {}
        Edit::Unplaced => {
            let path = format!("crate::admin::widgets::{widget}");
            notes.push(Note::Snippet(
                "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
                format!("widgets{}", placed(&path, narrow)),
            ));
        }
    }
    Ok(notes)
}

/// Writes the widget's file and exports it, which leaves the widget for a page to show.
pub(super) fn write(project: &Project<'_>, widget: &str, options: &Options<'_>) -> Result<Vec<Note>, String> {
    let snake = widget.snake();
    let file = format!("src/admin/widgets/{snake}.rs");
    project.refuse_existing(&file, options.force)?;

    let krate = Crate::read(project.base);
    let label = widget.headline().to_lowercase().upper_first();
    let values = [("widget", widget), ("label", label.as_str())];
    let code = match (options.kind, options.models.as_slice()) {
        (Kind::Stats, []) => project.render("widget.stats.rs.stub", &values),
        (Kind::Chart, []) => project.render("widget.chart.rs.stub", &values),
        (Kind::Stats, models) => {
            let mut found: Vec<Found> = Vec::new();
            for name in models {
                let model = model::find(project.base, &krate, &name.studly(), options.path.as_deref())?;
                if !found.iter().any(|known| known.model.name == model.model.name) {
                    found.push(model);
                }
            }
            stats_of(project, &found, &values)
        }
        (Kind::Chart, [model, ..]) => {
            let found = model::find(project.base, &krate, &model.studly(), options.path.as_deref())?;
            chart_of(project, &found, &values)?
        }
        (Kind::Table(resource), _) => table_of(project, &krate, &resource.studly(), &values),
    };
    project.write(&file, &code)?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];
    project.export("src/admin/widgets/mod.rs", &snake, &[widget], &mut notes)?;
    project.declare(PANEL, "widgets", &mut notes)?;
    Ok(notes)
}

/// The code of a stats overview that counts the records of each of `models`.
fn stats_of(project: &Project<'_>, models: &[Found], values: &[(&str, &str)]) -> String {
    let mut imports = Uses::default();
    imports.add("crate::models", "User");
    let (mut plurals, mut counts) = (Vec::new(), String::new());
    for found in models {
        let model = found.model.name.as_str();
        if model != "User" {
            imports.add(&found.module, model);
        }
        plurals.push(model.headline().plural().to_lowercase());
        counts.push_str(&format!(
            "Stat::of(context.scope::<{model}>({model}::query())).count().await?,"
        ));
    }
    let imports = imports.lines();
    let plural = match plurals.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => plurals.concat(),
    };
    let more = [
        ("imports", imports.as_str()),
        ("plural", plural.as_str()),
        ("counts", counts.as_str()),
    ];
    project.render("widget.stats.model.rs.stub", &[values, more.as_slice()].concat())
}

/// The code of a chart of the model that `found` holds: its records created each day, by `created_at`,
/// or else by its first timestamp.
fn chart_of(project: &Project<'_>, found: &Found, values: &[(&str, &str)]) -> Result<String, String> {
    let model = found.model.name.as_str();
    let mut imports = Uses::default();
    imports.add("crate::models", "User");
    if model != "User" {
        imports.add(&found.module, model);
    }
    let imports = imports.lines();
    let timestamps = || {
        found
            .model
            .fields
            .iter()
            .filter(|field| field.kind == FieldKind::Timestamp && field.relation.is_none())
    };
    let date = timestamps()
        .find(|field| field.name == "created_at")
        .or_else(|| timestamps().next())
        .ok_or_else(|| format!("`{model}` has no timestamp to chart its records by."))?;
    let headline = model.headline().plural();
    let plural = headline.to_lowercase();
    let variable = model.plural().snake();
    let more = [
        ("model", model),
        ("imports", imports.as_str()),
        ("plural", plural.as_str()),
        ("headline", headline.as_str()),
        ("variable", variable.as_str()),
        ("date", date.name.as_str()),
    ];
    Ok(project.render("widget.chart.model.rs.stub", &[values, more.as_slice()].concat()))
}

/// The code of a table of the records of `resource`: the newest by `created_at`, which the resource's table
/// sorts by, or else the first of the table's own sort.
fn table_of(project: &Project<'_>, krate: &Crate, resource: &str, values: &[(&str, &str)]) -> String {
    let newest = krate
        .find(resource)
        .and_then(|declared| declared.argument("model"))
        .and_then(|model| model::find(project.base, krate, model, None).ok())
        .filter(|found| {
            let created = |field: &model::Field| field.name == "created_at" && field.kind == FieldKind::Timestamp;
            found.model.fields.iter().any(created)
        });
    let mut imports = Uses::default();
    for item in ["Context", "TableWidget", "Widget"] {
        imports.add("halogen::widgets", item);
    }
    imports.add("crate::admin::resources", resource);
    imports.add("crate::models", "User");
    let (mut order, mut sort) = ("", String::new());
    if let Some(found) = &newest {
        let model = found.model.name.as_str();
        imports.add("halogen::table", "SortDirection");
        if model != "User" {
            imports.add(&found.module, model);
        }
        order = "newest ";
        sort = format!(".default_sort({model}::created_at, SortDirection::Desc)");
    }
    let imports = imports.lines();
    let more = [
        ("resource", resource),
        ("imports", imports.as_str()),
        ("order", order),
        ("sort", sort.as_str()),
    ];
    project.render("widget.table.rs.stub", &[values, more.as_slice()].concat())
}

/// The call that adds `widget`, in one of the page's columns when it is `narrow`.
fn placed(widget: &str, narrow: bool) -> String {
    if narrow {
        format!(".add_with::<{widget}>(|widget| widget.column_span(1))")
    } else {
        format!(".add::<{widget}>()")
    }
}

/// Adds `widget` to the `fn widgets` of the dashboard in `source`, with its import, unless the dashboard adds it
/// already, with options or without.
pub(super) fn add_to_dashboard(source: &str, widget: &str, narrow: bool) -> Option<String> {
    let add = |narrow| edit::add_to_method(source, "Dashboard", None, "widgets", &placed(widget, narrow));
    let edited = add(narrow)?;
    if edited == source || add(!narrow)? == source {
        return Some(source.to_owned());
    }
    edit::add_uses(&edited, "crate::admin::widgets", &[widget])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    fn panel() -> Scratch {
        Scratch::new(&[("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n")])
    }

    #[test]
    fn each_kind_of_widget_is_written_and_exported() {
        let project = panel();

        make(&project.0, "posts_overview", &Options::of(Kind::Stats)).unwrap();
        make(&project.0, "PostsChart", &Options::of(Kind::Chart)).unwrap();
        let notes = make(&project.0, "LatestPosts", &Options::of(Kind::Table("post_resource"))).unwrap();

        let overview = project.read("src/admin/widgets/posts_overview.rs");
        assert!(
            overview.contains(
                "#[derive(Widget)]\npub struct PostsOverview;\n\nimpl Widget for PostsOverview {\n    type User = User;"
            ),
            "{overview}"
        );
        assert!(
            project
                .read("src/admin/widgets/posts_chart.rs")
                .contains(r#"const HEADING: Option<&'static str> = Some("Posts chart");"#)
        );
        let table = project.read("src/admin/widgets/latest_posts.rs");
        assert!(table.contains("use crate::admin::resources::PostResource;"), "{table}");
        assert!(table.contains("type Content = TableWidget<PostResource>;"), "{table}");
        assert!(
            table.contains("Ok(TableWidget::new().without_search().limit(5))"),
            "{table}"
        );
        assert!(overview.contains(r#"EmptyState::new("No data yet")"#), "{overview}");
        assert_eq!(
            project.read("src/admin/widgets/mod.rs"),
            "mod latest_posts;\nmod posts_chart;\nmod posts_overview;\n\npub use latest_posts::LatestPosts;\n\
             pub use posts_chart::PostsChart;\npub use posts_overview::PostsOverview;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod widgets;"));
        // Without a dashboard, the widget's registration is the user's to add.
        assert!(notes.contains(&Note::Snippet(
            "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
            "widgets.add_with::<crate::admin::widgets::LatestPosts>(|widget| widget.column_span(1))".into(),
        )));
        assert_eq!(
            make(&project.0, "LatestPosts", &Options::of(Kind::Stats)).unwrap_err(),
            "src/admin/widgets/latest_posts.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn the_dashboard_shows_each_widget_once() {
        let project = panel();
        project.write(
            DASHBOARD,
            "use halogen::widgets::Widgets;\n\nuse crate::models::User;\n\nimpl Dashboard for HomeDashboard {\n    \
             fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n        widgets\n    }\n}\n",
        );

        let notes = make(&project.0, "PostsOverview", &Options::of(Kind::Stats)).unwrap();
        make(&project.0, "PostsChart", &Options::of(Kind::Chart)).unwrap();
        let hidden = Options {
            dashboard: false,
            ..Options::of(Kind::Stats)
        };
        make(&project.0, "PostsByAuthor", &hidden).unwrap();

        assert!(notes.contains(&Note::Done(format!(
            "Added PostsOverview to the dashboard in {DASHBOARD}."
        ))));
        let dashboard = project.read(DASHBOARD);
        assert!(
            dashboard.contains("use crate::admin::widgets::PostsChart;\nuse crate::admin::widgets::PostsOverview;\n"),
            "{dashboard}"
        );
        assert!(
            dashboard.contains("widgets.add::<PostsOverview>().add::<PostsChart>()"),
            "{dashboard}"
        );
        assert!(!dashboard.contains("PostsByAuthor"), "{dashboard}");
        assert_eq!(
            add_to_dashboard(&dashboard, "PostsChart", false).as_deref(),
            Some(dashboard.as_str())
        );
        assert_eq!(
            add_to_dashboard(&dashboard, "PostsChart", true).as_deref(),
            Some(dashboard.as_str())
        );
        // A dashboard that builds its widgets otherwise is left to the user.
        assert_eq!(
            add_to_dashboard(
                "impl Dashboard for AdminDashboard {\n    fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n        \
                 let w = widgets;\n        w\n    }\n}\n",
                "A",
                false
            ),
            None
        );
    }

    #[test]
    fn a_widget_of_a_model_counts_its_records() {
        let project = panel();
        project.write("src/lib.rs", "pub mod models;\n");
        project.write(
            "src/models/mod.rs",
            "mod post;\nmod tag;\n\npub use post::Post;\npub use tag::Tag;\n",
        );
        project.write("src/models/tag.rs", "#[model]\npub struct Tag {\n    pub id: i64,\n}\n");
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub title: String,\n    \
             pub published_at: Option<Timestamp>,\n    pub created_at: Timestamp,\n}\n",
        );
        let of = |kind| Options {
            models: vec!["Post".into()],
            ..Options::of(kind)
        };

        make(&project.0, "PostsOverview", &of(Kind::Stats)).unwrap();
        make(&project.0, "NewPosts", &of(Kind::Chart)).unwrap();

        let stats = project.read("src/admin/widgets/posts_overview.rs");
        assert!(stats.contains("use crate::models::{Post, User};"), "{stats}");
        assert!(
            stats.contains("Stat::of(context.scope::<Post>(Post::query()))"),
            "{stats}"
        );
        let both = Options {
            models: vec!["Post".into(), "tag".into(), "Post".into()],
            ..Options::of(Kind::Stats)
        };
        make(&project.0, "Totals", &both).unwrap();
        let totals = project.read("src/admin/widgets/totals.rs");
        assert!(totals.contains("use crate::models::{Post, Tag, User};"), "{totals}");
        assert!(
            totals.contains("/// Counts the posts and tags that the user may list."),
            "{totals}"
        );
        assert_eq!(totals.matches("Stat::of(").count(), 2, "{totals}");
        let chart = project.read("src/admin/widgets/new_posts.rs");
        assert!(chart.contains("Trend::of(posts, Post::created_at)"), "{chart}");
        assert!(
            chart.contains(r#"ChartWidget::line().trend("Posts", &days)"#),
            "{chart}"
        );
    }

    #[test]
    fn a_table_opens_on_the_newest_records() {
        let project = panel();
        project.write("src/lib.rs", "pub mod admin;\npub mod models;\n");
        project.write("src/admin/mod.rs", "pub mod resources;\n");
        project.write(
            "src/admin/resources/mod.rs",
            "mod post;\n\npub use post::PostResource;\n",
        );
        project.write(
            "src/admin/resources/post.rs",
            "pub struct PostResource;\n\n#[halogen::resource(model = Post, policy = PostPolicy)]\nimpl ResourceHooks for PostResource {}\n",
        );
        project.write("src/models/mod.rs", "mod post;\n\npub use post::Post;\n");
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub created_at: Timestamp,\n}\n",
        );

        make(&project.0, "LatestPosts", &Options::of(Kind::Table("PostResource"))).unwrap();

        let table = project.read("src/admin/widgets/latest_posts.rs");
        assert!(table.contains("/// The newest records of `PostResource`"), "{table}");
        assert!(
            table.contains(".default_sort(Post::created_at, SortDirection::Desc)"),
            "{table}"
        );
        assert!(table.contains("use crate::models::{Post, User};"), "{table}");
        assert!(table.contains(r#"Some("Latest posts")"#), "{table}");
    }

    #[test]
    fn the_flags_pick_one_kind() {
        assert_eq!(kind(false, false, false, None), Ok(Kind::Stats));
        assert_eq!(kind(false, true, false, None), Ok(Kind::Chart));
        assert_eq!(
            kind(false, false, true, Some("PostResource")),
            Ok(Kind::Table("PostResource"))
        );
        assert!(kind(false, false, true, None).is_err());
        assert!(kind(true, true, false, None).is_err());
        assert!(kind(false, true, false, Some("PostResource")).is_err());
    }

    #[test]
    fn a_table_takes_no_model_and_a_path_needs_one() {
        let of = |kind, models: &[&str], path: Option<&str>| Options {
            models: models.iter().map(|model| (*model).to_owned()).collect(),
            path: path.map(Into::into),
            ..Options::of(kind)
        };
        let file = Some("src/models/post.rs");
        assert!(check(&of(Kind::Table("PostResource"), &["Post"], None)).is_err());
        assert!(check(&of(Kind::Stats, &[], file)).is_err());
        assert!(check(&of(Kind::Chart, &["Post", "Tag"], None)).is_err());
        assert!(check(&of(Kind::Stats, &["Post", "Tag"], file)).is_err());
        assert_eq!(check(&of(Kind::Stats, &["Post", "Tag"], None)), Ok(()));
        assert_eq!(check(&of(Kind::Chart, &["Post"], file)), Ok(()));
    }
}
