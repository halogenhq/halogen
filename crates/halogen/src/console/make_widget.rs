use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_resource::{Note, Project, rustfmt};

/// Create a widget for the dashboard or a resource's page: a stats overview, a chart, or a table of
/// a resource's records.
#[command("make:halogen-widget")]
pub async fn make_widget(
    /// The widget, such as `PostsOverview` or `LatestOrders`.
    name: String,
    /// A stats overview, the default: figures side by side.
    #[arg(long)]
    stats: bool,
    /// A line chart, which `ChartWidget::bar()`, `area()`, `pie()` or `doughnut()` turn into another.
    #[arg(long)]
    chart: bool,
    /// A table of the records of the resource that `--resource` names.
    #[arg(long)]
    table: bool,
    /// The resource of a table widget, such as `PostResource`.
    #[arg(long)]
    resource: Option<String>,
    /// Overwrite the widget if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = kind(stats, chart, table, resource.as_deref()).and_then(|kind| make(&base, &name, kind, force));
    match made {
        Ok(notes) => {
            for note in notes {
                match note {
                    Note::Done(message) => console.success(message),
                    Note::Warn(message) => console.warn(message),
                    Note::Snippet(title, code) => console.note(title, code),
                }
            }
            0
        }
        Err(error) => {
            console.error(error);
            1
        }
    }
}

/// What a widget shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    Stats,
    Chart,
    /// A table of the records of the resource that this names.
    Table(&'a str),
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

/// Writes `src/admin/widgets/<name>.rs` under the project at `base`, and exports it from the
/// `widgets` module of the panel.
pub(crate) fn make(base: &Path, name: &str, kind: Kind<'_>, force: bool) -> Result<Vec<Note>, String> {
    let widget = name.studly();
    let snake = widget.snake();
    let project = Project { base };
    let file = format!("src/admin/widgets/{snake}.rs");
    if project.path(&file).exists() && !force {
        return Err(format!("{file} already exists. Pass --force to overwrite it."));
    }

    let code = match kind {
        Kind::Stats => stats(&widget),
        Kind::Chart => chart(&widget),
        Kind::Table(resource) => table(&widget, &resource.studly()),
    };
    project.write(&file, &code)?;
    rustfmt(&project.path(&file));
    let mut notes = vec![Note::Done(format!("Created {file}."))];

    let widgets = "src/admin/widgets/mod.rs";
    let source = project.read(widgets).unwrap_or_default();
    project.write(widgets, &edit::add_module(&source, &snake, &widget))?;
    let admin = "src/admin/mod.rs";
    if let Ok(source) = project.read(admin) {
        project.write(admin, &edit::add_public_module(&source, "widgets"))?;
    }
    notes.push(Note::Snippet(
        "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
        format!("widgets.add::<crate::admin::widgets::{widget}>()"),
    ));
    Ok(notes)
}

fn stats(widget: &str) -> String {
    let label = widget.headline();
    format!(
        r#"use halogen::widgets::{{Context, Stat, StatsOverviewWidget, Widget}};

use crate::models::User;

/// Figures side by side, which `Stat::count::<Post>()` and `Stat::sum(Order::total)` compute from a
/// model's records.
pub struct {widget};

impl Widget for {widget} {{
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {{
        Ok(StatsOverviewWidget::new([Stat::new("{label}", 0)]))
    }}
}}
"#
    )
}

fn chart(widget: &str) -> String {
    let label = widget.headline();
    format!(
        r#"use halogen::widgets::{{ChartWidget, Context, Dataset, Widget}};

use crate::models::User;

/// A chart of datasets with a value per label, such as a `Trend` of a model's records per day.
pub struct {widget};

impl Widget for {widget} {{
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("{label}");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {{
        Ok(ChartWidget::line()
            .labels(["Mon", "Tue", "Wed"])
            .dataset(Dataset::new("{label}", [1.0, 3.0, 2.0])))
    }}
}}
"#
    )
}

fn table(widget: &str, resource: &str) -> String {
    let label = widget.headline();
    format!(
        r#"use halogen::widgets::{{Context, TableWidget, Widget}};

use crate::admin::resources::{resource};
use crate::models::User;

/// The records of `{resource}` in its own table, read-only, for the users it lets list them.
pub struct {widget};

impl Widget for {widget} {{
    type User = User;
    type Filters = ();
    type Content = TableWidget<{resource}>;

    const HEADING: Option<&'static str> = Some("{label}");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<{resource}>> {{
        Ok(TableWidget::new())
    }}
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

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

        make(&project.0, "posts_overview", Kind::Stats, false).unwrap();
        make(&project.0, "PostsChart", Kind::Chart, false).unwrap();
        let notes = make(&project.0, "LatestPosts", Kind::Table("post_resource"), false).unwrap();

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
        assert!(notes.contains(&Note::Snippet(
            "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
            "widgets.add::<crate::admin::widgets::LatestPosts>()".into(),
        )));
        assert_eq!(
            make(&project.0, "LatestPosts", Kind::Stats, false).unwrap_err(),
            "src/admin/widgets/latest_posts.rs already exists. Pass --force to overwrite it."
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
}
