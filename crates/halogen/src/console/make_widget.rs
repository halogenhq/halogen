use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::install::DASHBOARD;
use super::model::{self, Crate, Found, Kind as FieldKind};
use super::project::{Flags, Note, Project, report};
use super::stubs::render;

/// Create a widget for the dashboard or a resource's page: a stats overview, a chart, or a table of
/// a resource's records. The dashboard that `halogen:install` writes shows it, unless
/// `--without-dashboard` leaves it for a resource's page.
#[command("make:halogen-widget")]
pub async fn make_widget(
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
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = kind(stats, chart, table, resource.as_deref())
        .and_then(|kind| options(kind, &flags, !without_dashboard))
        .and_then(|options| make(&base, &name, &options));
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

/// What `make:halogen-widget` writes: the widget's kind, the model that a stats overview or a chart
/// counts, the model's file when the modules of `src/lib.rs` don't lead to it, and whether the
/// dashboard shows the widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options<'a> {
    pub(crate) kind: Kind<'a>,
    pub(crate) model: Option<String>,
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
            model: None,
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

/// The options of a widget of `kind`: a stats overview or a chart reads the model that `--model`
/// names, and a table reads its resource's.
fn options<'a>(kind: Kind<'a>, flags: &Flags, dashboard: bool) -> Result<Options<'a>, String> {
    if flags.generate {
        return Err("`make:halogen-widget` writes from the model's name alone, so it takes no --generate.".into());
    }
    let model = flags.model_or(None)?;
    match (kind, &model, &flags.path) {
        (Kind::Table(_), Some(_), _) | (Kind::Table(_), _, Some(_)) => {
            Err("A table widget reads its resource's model, so it takes no --model or --path.".into())
        }
        (_, None, Some(_)) => Err("Name the model in --path with --model.".into()),
        _ => Ok(Options {
            kind,
            model,
            path: flags.path.clone(),
            dashboard,
            force: flags.force,
        }),
    }
}

/// Writes `src/admin/widgets/<name>.rs` under the project at `base`, exports it from the `widgets`
/// module of the panel, and adds it to the dashboard.
pub(crate) fn make(base: &Path, name: &str, options: &Options<'_>) -> Result<Vec<Note>, String> {
    let widget = name.studly();
    let snake = widget.snake();
    let project = Project { base };
    let file = format!("src/admin/widgets/{snake}.rs");
    project.refuse_existing(&file, options.force)?;

    let mut notes = Vec::new();
    let label = widget.headline();
    let code = match (options.kind, &options.model) {
        (Kind::Stats, None) => render(
            &project.stub("widget.stats.rs.stub"),
            &[("widget", &widget), ("label", &label)],
        ),
        (Kind::Chart, None) => render(
            &project.stub("widget.chart.rs.stub"),
            &[("widget", &widget), ("label", &label)],
        ),
        (Kind::Stats | Kind::Chart, Some(model)) => {
            let found = model::find(base, &Crate::read(base), &model.studly(), options.path.as_deref())?;
            project.ensure_columns(&found, &mut notes)?;
            of_model(&project, &found, options.kind, &widget, &label)?
        }
        (Kind::Table(resource), _) => render(
            &project.stub("widget.table.rs.stub"),
            &[("widget", &widget), ("label", &label), ("resource", &resource.studly())],
        ),
    };
    project.write(&file, &code)?;
    notes.insert(0, Note::Done(format!("Created {file}.")));

    let widgets = "src/admin/widgets/mod.rs";
    let source = project.read(widgets).unwrap_or_default();
    project.write(widgets, &edit::add_module(&source, &snake, &widget))?;
    let admin = "src/admin/mod.rs";
    if let Ok(source) = project.read(admin) {
        project.write(admin, &edit::add_public_module(&source, "widgets"))?;
    }
    let dashboard = match options.dashboard {
        true => project
            .read(DASHBOARD)
            .ok()
            .and_then(|source| add_to_dashboard(&source, &widget)),
        false => None,
    };
    match dashboard {
        Some(source) => {
            project.write(DASHBOARD, &source)?;
            notes.push(Note::Done(format!("Added {widget} to the dashboard in {DASHBOARD}.")));
        }
        None => notes.push(Note::Snippet(
            "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
            format!("widgets.add::<crate::admin::widgets::{widget}>()"),
        )),
    }
    Ok(notes)
}

/// The code of a stats overview or a chart of the model that `found` holds: its count, or its
/// records created each day, by `created_at`, or else by its first timestamp.
fn of_model(project: &Project, found: &Found, kind: Kind<'_>, widget: &str, label: &str) -> Result<String, String> {
    let model = found.model.name.as_str();
    let imports = match (found.module.as_str(), model) {
        (module, "User") => format!("use {module}::User;"),
        ("crate::models", _) => format!("use crate::models::{{{model}, User}};"),
        (module, _) => format!("use crate::models::User;\nuse {module}::{model};"),
    };
    let plural = model.headline().plural();
    let lower = plural.to_lowercase();
    let variable = model.plural().snake();
    let values = [
        ("widget", widget),
        ("label", label),
        ("model", model),
        ("imports", imports.as_str()),
        ("plural", lower.as_str()),
        ("headline", plural.as_str()),
        ("variable", variable.as_str()),
    ];
    if kind == Kind::Stats {
        return Ok(render(&project.stub("widget.stats.model.rs.stub"), &values));
    }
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
    let values = [values.as_slice(), &[("date", date.name.as_str())]].concat();
    Ok(render(&project.stub("widget.chart.model.rs.stub"), &values))
}

/// `source`, a dashboard, with `widget` imported and added to the end of its `fn widgets`, or none
/// when that function isn't a chain of calls on `widgets`, as `halogen:install` writes it. The
/// source as it is when the dashboard shows the widget already.
fn add_to_dashboard(source: &str, widget: &str) -> Option<String> {
    let body = edit::function_body(source, "widgets")?;
    let chain = body.trim();
    if !chain.starts_with("widgets") || chain.contains(';') {
        return None;
    }
    if chain.contains(&format!("::<{widget}>")) {
        return Some(source.to_owned());
    }
    let start = source.find(body)?;
    let edited = format!(
        "{}\n        {chain}\n            .add::<{widget}>()\n    {}",
        &source[..start],
        &source[start + body.len()..]
    );
    Some(edit::add_uses(&edited, "crate::admin::widgets", &[widget]))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-widget-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let path = dir.join("src/admin/mod.rs");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "pub mod resources;\n\nuse halogen::Panel;\n").unwrap();
            Self(dir)
        }

        fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn each_kind_of_widget_is_written_and_exported() {
        let project = Scratch::new("kinds");

        make(&project.0, "posts_overview", &Options::of(Kind::Stats)).unwrap();
        make(&project.0, "PostsChart", &Options::of(Kind::Chart)).unwrap();
        let notes = make(&project.0, "LatestPosts", &Options::of(Kind::Table("post_resource"))).unwrap();

        assert!(
            project
                .read("src/admin/widgets/posts_overview.rs")
                .contains("impl Widget for PostsOverview {\n    type User = User;")
        );
        assert!(
            project
                .read("src/admin/widgets/posts_chart.rs")
                .contains(r#"const HEADING: Option<&'static str> = Some("Posts Chart");"#)
        );
        let table = project.read("src/admin/widgets/latest_posts.rs");
        assert!(table.contains("use crate::admin::resources::PostResource;"), "{table}");
        assert!(table.contains("type Content = TableWidget<PostResource>;"), "{table}");
        assert_eq!(
            project.read("src/admin/widgets/mod.rs"),
            "mod latest_posts;\nmod posts_chart;\nmod posts_overview;\n\npub use latest_posts::LatestPosts;\n\
             pub use posts_chart::PostsChart;\npub use posts_overview::PostsOverview;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod widgets;"));
        // Without a dashboard, the widget's registration is the user's to add.
        assert!(notes.contains(&Note::Snippet(
            "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
            "widgets.add::<crate::admin::widgets::LatestPosts>()".into(),
        )));
        assert_eq!(
            make(&project.0, "LatestPosts", &Options::of(Kind::Stats)).unwrap_err(),
            "src/admin/widgets/latest_posts.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn the_dashboard_shows_each_widget_once() {
        let project = Scratch::new("dashboard");
        project.write(DASHBOARD, super::super::stubs::builtin("dashboard.rs.stub"));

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
            add_to_dashboard(&dashboard, "PostsChart").as_deref(),
            Some(dashboard.as_str())
        );
        // A dashboard that builds its widgets otherwise is left to the user.
        assert_eq!(
            add_to_dashboard(
                "fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n    let w = widgets;\n    w\n}\n",
                "A"
            ),
            None
        );
    }

    #[test]
    fn a_widget_of_a_model_counts_its_records() {
        let project = Scratch::new("model");
        project.write("src/lib.rs", "pub mod models;\n");
        project.write("src/models/mod.rs", "mod post;\n\npub use post::Post;\n");
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub title: String,\n    \
             pub published_at: Option<Timestamp>,\n    pub created_at: Timestamp,\n}\n",
        );
        let of = |kind| Options {
            model: Some("Post".into()),
            ..Options::of(kind)
        };

        let notes = make(&project.0, "PostsOverview", &of(Kind::Stats)).unwrap();
        make(&project.0, "NewPosts", &of(Kind::Chart)).unwrap();

        assert!(notes.contains(&Note::Done(
            "Added `halogen::columns!(Post);` to src/models/post.rs.".into()
        )));
        let stats = project.read("src/admin/widgets/posts_overview.rs");
        assert!(stats.contains("use crate::models::{Post, User};"), "{stats}");
        assert!(
            stats.contains("let posts = context.scope::<Post>(Post::query());"),
            "{stats}"
        );
        assert!(
            stats.contains("Stat::count::<Post>()\n            .query(posts)"),
            "{stats}"
        );
        let chart = project.read("src/admin/widgets/new_posts.rs");
        assert!(chart.contains("Trend::count(posts, Post::created_at)"), "{chart}");
        assert!(
            chart.contains(r#"ChartWidget::line().trend("Posts", &days)"#),
            "{chart}"
        );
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
        let flags = |model: Option<&str>, path: Option<&str>| Flags {
            model: model.map(Into::into),
            path: path.map(Into::into),
            ..Flags::default()
        };
        assert!(options(Kind::Table("PostResource"), &flags(Some("Post"), None), true).is_err());
        assert!(options(Kind::Stats, &flags(None, Some("src/models/post.rs")), true).is_err());
        assert!(options(Kind::Stats, &Flags::with(true, false), true).is_err());
        assert_eq!(
            options(Kind::Chart, &flags(Some("Post"), None), false)
                .unwrap()
                .model
                .as_deref(),
            Some("Post")
        );
    }
}
