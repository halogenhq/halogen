use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_action::Named;
use super::model::{self, Crate, Found, Kind as FieldKind};
use super::project::{Edit, Note, PanelModule, Project, report};
use super::stub::Uses;

/// The file of a panel's home, which shows the widgets, in the panel's module.
pub(super) const DASHBOARD: &str = "dashboard.rs";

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
    /// A table of the records of `--model`, in the columns of their resource.
    #[arg(long)]
    table: bool,
    /// The resource of a table widget, such as `PostResource`, where the model has several.
    #[arg(long)]
    resource: Option<String>,
    /// Leave the widget off the dashboard, for a resource's page.
    #[arg(long)]
    without_dashboard: bool,
    /// The model whose records the widget counts or lists, such as `Post`. The figures count several:
    /// repeat it for each.
    #[arg(long)]
    model: Vec<String>,
    /// The model's file, relative to the application, when the modules of `src/lib.rs` don't lead to it.
    #[arg(long, value_name = "FILE")]
    path: Option<PathBuf>,
    /// The panel that the widget joins, by its ID type, such as `Write`: the widget goes in its module,
    /// `src/write/`. The admin panel by default.
    #[arg(long, value_name = "PANEL")]
    panel: Option<String>,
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
            panel: PanelModule::of(panel.as_deref()),
        })
        .and_then(|options| make(&base, &name, &options));
    report(console, made)
}

/// What a widget shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind<'a> {
    Stats,
    Chart,
    /// A table of the records of the model's resource, or of the one that this names, where the model has several.
    Table(Option<&'a str>),
}

/// What `make:halogen-widget` writes: the widget's kind, the models that a stats overview counts or the
/// one that a chart or a table reads, the model's file when the modules of `src/lib.rs` don't lead to it, whether the
/// dashboard shows the widget, and the panel's module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options<'a> {
    pub(crate) kind: Kind<'a>,
    pub(crate) models: Vec<String>,
    pub(crate) path: Option<PathBuf>,
    pub(crate) dashboard: bool,
    pub(crate) force: bool,
    pub(crate) panel: PanelModule,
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
            panel: PanelModule::of(None),
        }
    }
}

fn kind<'a>(stats: bool, chart: bool, table: bool, resource: Option<&'a str>) -> Result<Kind<'a>, String> {
    match (stats, chart, table, resource) {
        (_, false, false, None) => Ok(Kind::Stats),
        (false, true, false, None) => Ok(Kind::Chart),
        (false, false, true, resource) => Ok(Kind::Table(resource)),
        (_, _, false, Some(_)) => Err("Only a table widget takes --resource.".into()),
        _ => Err("Pass one of --stats, --chart and --table.".into()),
    }
}

/// A stats overview counts the models that `--model` names, and a chart or a table reads one.
fn check(options: &Options<'_>) -> Result<(), String> {
    match (options.kind, options.models.as_slice(), &options.path) {
        (_, [], Some(_)) => Err("Name the model in --path with --model.".into()),
        (Kind::Chart | Kind::Table(_), [_, _, ..], _) => {
            Err("A chart and a table read the records of one model.".into())
        }
        (_, [_, _, ..], Some(_)) => Err("--path is the file of one model: leave it out to count several.".into()),
        _ => Ok(()),
    }
}

/// Writes `widgets/<name>.rs` of the panel's module under the project at `base`, exports it from the `widgets`
/// module of the panel, and adds it to the dashboard.
pub(crate) fn make(base: &Path, name: &str, options: &Options<'_>) -> Result<Vec<Note>, String> {
    check(options)?;
    let project = Project { base };
    let draft = draft(&project, &name.studly(), options)?;
    let mut notes = draft.write(&project)?;
    let dashboard = options.panel.file(DASHBOARD);
    let added = if options.dashboard {
        project.edit(&dashboard, |source| draft.add_to(source))?
    } else {
        Edit::Unplaced
    };
    match added {
        Edit::Written => notes.push(Note::Done(format!(
            "Added {} to the dashboard in {dashboard}.",
            draft.widget
        ))),
        Edit::Unchanged => {}
        Edit::Unplaced => notes.push(draft.snippet()),
    }
    Ok(notes)
}

/// The names that the code of a widget has of its own, which a widget can't take and a model or a resource
/// goes by its path beside.
const NAMES: [&str; 16] = [
    "Ability",
    "ChartWidget",
    "Context",
    "EmptyState",
    "Err",
    "Interval",
    "None",
    "Ok",
    "Option",
    "SortDirection",
    "Some",
    "Stat",
    "StatsOverviewWidget",
    "TableWidget",
    "Trend",
    "Widget",
];

/// A widget as the command is about to write it, and how a page shows it.
pub(super) struct Draft {
    panel: PanelModule,
    widget: String,
    file: String,
    code: String,
    /// Whether it takes one of the page's columns. A table and an overview take the whole row, which one
    /// figure and five records leave mostly blank.
    is_narrow: bool,
    /// The policy that says who may list the records of a chart, and so who sees it.
    policy: Option<Named>,
}

/// Reads what the widget shows and renders its code, before anything is written.
pub(super) fn draft(project: &Project<'_>, widget: &str, options: &Options<'_>) -> Result<Draft, String> {
    if widget == "User" || NAMES.contains(&widget) {
        return Err(format!(
            "The code of a widget has a `{widget}` already: give yours another name, such as `{widget}Overview`."
        ));
    }
    let panel = &options.panel;
    let file = panel.file(&format!("widgets/{}.rs", widget.snake()));
    project.refuse_existing(&file, options.force)?;

    let krate = Crate::read(project.base);
    let label = widget.headline().to_lowercase().upper_first();
    let values = [("widget", widget), ("label", label.as_str())];
    let mut policy = None;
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
            stats_of(project, &krate, panel, &found, widget)
        }
        (Kind::Chart, [model, ..]) => {
            let found = model::find(project.base, &krate, &model.studly(), options.path.as_deref())?;
            policy = list_policy(&krate, panel, &found.model.name);
            chart_of(project, &found, widget, &values)?
        }
        (Kind::Table(resource), [model, ..]) => table_of(project, &krate, options, &model.studly(), resource, widget)?,
        (Kind::Table(_), []) => return Err("A table widget lists a model's records: name it with --model.".into()),
    };
    Ok(Draft {
        panel: panel.clone(),
        widget: widget.to_owned(),
        file,
        code,
        is_narrow: match options.kind {
            Kind::Table(_) => true,
            Kind::Stats => options.models.len() == 1,
            Kind::Chart => false,
        },
        policy,
    })
}

impl Draft {
    /// Writes the widget's file and exports it, which leaves the widget for a page to show.
    pub(super) fn write(&self, project: &Project<'_>) -> Result<Vec<Note>, String> {
        project.write(&self.file, &self.code)?;
        let mut notes = vec![Note::Done(format!("Created {}.", self.file))];
        let module = self.widget.snake();
        project.export(&self.panel.file("widgets/mod.rs"), &module, &[&self.widget], &mut notes)?;
        project.declare(&self.panel.file("mod.rs"), "widgets", &mut notes)?;
        Ok(notes)
    }

    /// Adds the widget to the `fn widgets` of the dashboard in `source`, with its imports, unless the dashboard
    /// adds it already, with options or without.
    fn add_to(&self, source: &str) -> Option<String> {
        let policy = self.policy.as_ref();
        add_to_dashboard(
            source,
            &self.panel,
            &self.widget,
            &self.placed(&self.widget, policy.map(|policy| policy.name.clone())),
            policy,
        )
    }

    /// The call for the user to add, which names what it takes by its path.
    fn snippet(&self) -> Note {
        let policy = self.policy.as_ref();
        let call = self.placed(
            &format!("{}::{}", self.panel.path("widgets"), self.widget),
            policy.map(|policy| format!("{}::{}", policy.module, policy.name)),
        );
        Note::Snippet(
            "Add it to a dashboard's `fn widgets`, or a resource's `fn header_widgets`".into(),
            format!("widgets{call}"),
        )
    }

    /// The call that adds the widget, which its code names `widget`, for the users whom `policy` lets list the
    /// records.
    fn placed(&self, widget: &str, policy: Option<String>) -> String {
        let mut options = String::new();
        if self.is_narrow {
            options.push_str(".column_span(1)");
        }
        if let Some(policy) = policy {
            options.push_str(&format!(".visible_for({policy}::view_any)"));
        }
        if options.is_empty() {
            format!(".add::<{widget}>()")
        } else {
            format!(".add_with::<{widget}>(|widget| widget{options})")
        }
    }
}

/// Adds `call`, which adds `widget` of `panel`, to the `fn widgets` of the dashboard in `source`, with the
/// imports of the widget and of the `policy` that the call names.
pub(super) fn add_to_dashboard(
    source: &str,
    panel: &PanelModule,
    widget: &str,
    call: &str,
    policy: Option<&Named>,
) -> Option<String> {
    let add = |call: &str| edit::add_to_method(source, "Dashboard", None, "widgets", call);
    for has in [
        format!(".add::<{widget}>()"),
        format!(".add_with::<{widget}>(|widget| widget)"),
    ] {
        if add(&has)? == source {
            return Some(source.to_owned());
        }
    }
    let edited = edit::add_uses(&add(call)?, &panel.path("widgets"), &[widget])?;
    match policy {
        Some(policy) => edit::add_uses(&edited, &policy.module, &[&policy.name]),
        None => Some(edited),
    }
}

/// The policy of the panel's resource of `model`, whose `view_any` says who may list its records.
fn list_policy(krate: &Crate, panel: &PanelModule, model: &str) -> Option<Named> {
    let (_, resource) = krate.resource_under(&panel.file(""), model)?;
    Some(Named::new(krate, resource.argument("policy")?, "crate::policies"))
}

/// The code of a stats overview that counts the records of each of `models`, for a user who may list them.
fn stats_of(project: &Project<'_>, krate: &Crate, panel: &PanelModule, models: &[Found], widget: &str) -> String {
    let taken = [&NAMES[..], &[widget]].concat();
    let mut uses = Uses::default();
    for item in ["Context", "Stat", "StatsOverviewWidget", "Widget"] {
        uses.add("halogen::widgets", item);
    }
    uses.add("crate::models", "User");
    let (mut plurals, mut counts) = (Vec::new(), Vec::new());
    for found in models {
        let name = found.model.name.as_str();
        plurals.push(name.headline().plural().to_lowercase());
        let model = uses.name(&found.module, name, &taken);
        let policy = list_policy(krate, panel, name).map(|policy| uses.name(&policy.module, &policy.name, &taken));
        let count = format!("Stat::of(context.scope::<{model}>({model}::query())).count().await?");
        counts.push((policy, count));
    }
    let plural = match plurals.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => plurals.concat(),
    };
    let is_listed = counts.iter().all(|(policy, _)| policy.is_some());
    let first = counts.iter().take_while(|(policy, _)| policy.is_none()).count();
    let (always, rest) = counts.split_at(first);
    let always: Vec<&str> = always.iter().map(|(_, count)| count.as_str()).collect();
    let body = if rest.is_empty() {
        format!("Ok(StatsOverviewWidget::new([{}]))", always.join(", "))
    } else {
        let pushed: String = rest
            .iter()
            .map(|(policy, count)| match policy {
                Some(policy) => format!(
                    "if Ability::check({policy}::view_any, Some(context.user()), ()).await?.allowed() {{ \
                     stats.push({count}); }}\n"
                ),
                None => format!("stats.push({count});\n"),
            })
            .collect();
        uses.add("laravel::auth", "Ability");
        format!(
            "let mut stats = vec![{}];\n{pushed}Ok(StatsOverviewWidget::new(stats))",
            always.join(", ")
        )
    };
    let values = [
        ("widget", widget),
        ("imports", &uses.lines()),
        ("plural", &plural),
        ("listed", if is_listed { " that the user may list" } else { "" }),
        ("body", &body),
    ];
    project.render("widget.stats.model.rs.stub", &values)
}

/// The code of a chart of the model that `found` holds: its records created each day, by `created_at`,
/// or else by its first timestamp.
fn chart_of(project: &Project<'_>, found: &Found, widget: &str, values: &[(&str, &str)]) -> Result<String, String> {
    let name = found.model.name.as_str();
    let mut uses = Uses::default();
    uses.add("crate::models", "User");
    let model = uses.name(&found.module, name, &[&NAMES[..], &[widget]].concat());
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
        .ok_or_else(|| format!("`{name}` has no timestamp to chart its records by."))?;
    let headline = name.headline().plural();
    let more = [
        ("model", model.as_str()),
        ("imports", &uses.lines()),
        ("plural", &headline.to_lowercase()),
        ("headline", &headline),
        ("variable", &name.plural().snake()),
        ("date", &date.name),
    ];
    Ok(project.render("widget.chart.model.rs.stub", &[values, more.as_slice()].concat()))
}

/// The code of a table of the records of `model`, in its resource, which `named` picks where it has several: the latest
/// by `created_at`, when the resource's table can sort by it, or else the first of the table's own sort.
fn table_of(
    project: &Project<'_>,
    krate: &Crate,
    options: &Options<'_>,
    model: &str,
    named: Option<&str>,
    widget: &str,
) -> Result<String, String> {
    let (resource, declared) = options.panel.resource_of(krate, model, named)?;
    let latest = project
        .read(&declared.file)
        .ok()
        .filter(|source| edit::sorts_by(source, model, "created_at"))
        .and_then(|_| model::find(project.base, krate, model, options.path.as_deref()).ok())
        .filter(|found| {
            let created = |field: &model::Field| field.name == "created_at" && field.kind == FieldKind::Timestamp;
            found.model.fields.iter().any(created)
        });
    let taken = [&NAMES[..], &[widget]].concat();
    let mut uses = Uses::default();
    for item in ["Context", "TableWidget", "Widget"] {
        uses.add("halogen::widgets", item);
    }
    uses.add("crate::models", "User");
    let name = uses.name(&declared.module, resource, &taken);
    let plural = model.headline().plural().to_lowercase();
    let (mut order, mut sort, mut label) = ("", String::new(), plural.upper_first());
    if let Some(found) = &latest {
        uses.add("halogen::table", "SortDirection");
        let model = uses.name(&found.module, &found.model.name, &taken);
        order = "latest ";
        sort = format!(".default_sort({model}::created_at, SortDirection::Desc)");
        label = format!("Latest {plural}");
    }
    let values = [
        ("widget", widget),
        ("label", &label),
        ("resource", &name),
        ("imports", &uses.lines()),
        ("order", order),
        ("sort", &sort),
    ];
    Ok(project.render("widget.table.rs.stub", &values))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    const DASHBOARD: &str = "src/admin/dashboard.rs";

    fn panel() -> Scratch {
        Scratch::new(&[("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n")])
    }

    fn table<'a>(model: &str, resource: Option<&'a str>) -> Options<'a> {
        Options {
            models: vec![model.to_owned()],
            ..Options::of(Kind::Table(resource))
        }
    }

    #[test]
    fn each_kind_of_widget_is_written_and_exported() {
        let project = blog("table");

        make(&project.0, "posts_overview", &Options::of(Kind::Stats)).unwrap();
        make(&project.0, "PostsChart", &Options::of(Kind::Chart)).unwrap();
        let notes = make(&project.0, "LatestPosts", &table("post", None)).unwrap();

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
        for call in [
            ".add::<PostsChart>()",
            ".add_with::<PostsChart>(|widget| widget.column_span(1))",
        ] {
            assert_eq!(
                add_to_dashboard(&dashboard, &PanelModule::of(None), "PostsChart", call, None).as_deref(),
                Some(dashboard.as_str())
            );
        }
        // A dashboard that builds its widgets otherwise is left to the user.
        assert_eq!(
            add_to_dashboard(
                "impl Dashboard for AdminDashboard {\n    fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n        \
                 let w = widgets;\n        w\n    }\n}\n",
                &PanelModule::of(None),
                "A",
                ".add::<A>()",
                None
            ),
            None
        );
    }

    #[test]
    fn a_widget_joins_the_home_of_the_panel_that_it_names() {
        let project = panel();
        project.write("src/lib.rs", "pub mod wholesale;\n");
        project.write("src/wholesale/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n");
        project.write(
            "src/wholesale/resources.rs",
            "#[halogen::resource(model = Order)]\nimpl ResourceHooks for OrderResource {}\n",
        );
        let home = "impl Dashboard for Home {\n    fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n        \
                    widgets\n    }\n}\n";
        project.write(DASHBOARD, home);
        project.write("src/wholesale/dashboard.rs", home);

        let options = Options {
            panel: PanelModule::of(Some("wholesale")),
            ..table("Order", None)
        };
        make(&project.0, "RecentOrders", &options).unwrap();

        let widget = project.read("src/wholesale/widgets/recent_orders.rs");
        assert!(
            widget.contains("use crate::wholesale::resources::OrderResource;"),
            "{widget}"
        );
        assert!(project.read("src/wholesale/mod.rs").contains("pub mod widgets;"));
        let dashboard = project.read("src/wholesale/dashboard.rs");
        assert!(
            dashboard.contains("use crate::wholesale::widgets::RecentOrders;"),
            "{dashboard}"
        );
        assert_eq!(project.read(DASHBOARD), home);
        assert!(!project.exists("src/admin/widgets/recent_orders.rs"));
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
        assert!(stats.contains("context.scope::<Post>(Post::query())"), "{stats}");
        let both = Options {
            models: vec!["Post".into(), "tag".into(), "Post".into()],
            ..Options::of(Kind::Stats)
        };
        make(&project.0, "Totals", &both).unwrap();
        let totals = project.read("src/admin/widgets/totals.rs");
        assert!(totals.contains("use crate::models::{Post, Tag, User};"), "{totals}");
        assert!(totals.contains("/// Counts the posts and tags.\n"), "{totals}");
        assert_eq!(totals.matches("Stat::of(").count(), 2, "{totals}");
        assert!(!totals.contains("Ability"), "{totals}");
        let chart = project.read("src/admin/widgets/new_posts.rs");
        assert!(chart.contains("Trend::of(posts, Post::created_at)"), "{chart}");
        assert!(
            chart.contains(r#"ChartWidget::line().trend("Posts", &days)"#),
            "{chart}"
        );
    }

    #[test]
    fn a_count_is_for_the_users_who_may_list_the_records() {
        let project = blog("table");
        project.write(DASHBOARD, HOME);
        project.write(
            "src/models/mod.rs",
            "mod post;\nmod tag;\n\npub use post::Post;\npub use tag::Tag;\n",
        );
        project.write(
            "src/models/tag.rs",
            "#[model]\npub struct Tag {\n    pub id: i64,\n    pub created_at: Timestamp,\n}\n",
        );
        let of = |kind, models: &[&str]| Options {
            models: models.iter().map(|model| (*model).to_owned()).collect(),
            ..Options::of(kind)
        };

        make(&project.0, "Totals", &of(Kind::Stats, &["Tag", "Post"])).unwrap();
        make(&project.0, "Posts", &of(Kind::Stats, &["Post"])).unwrap();
        make(&project.0, "PostsPerDay", &of(Kind::Chart, &["Post"])).unwrap();
        make(&project.0, "TagsPerDay", &of(Kind::Chart, &["Tag"])).unwrap();

        // Tags have no resource, and so no policy to ask.
        let totals = project.read("src/admin/widgets/totals.rs");
        assert!(
            totals.contains("let mut stats = vec![Stat::of(context.scope::<Tag>(Tag::query())).count().await?];"),
            "{totals}"
        );
        for file in ["totals", "posts"] {
            let stats = project.read(&format!("src/admin/widgets/{file}.rs"));
            assert!(stats.contains("use laravel::auth::Ability;"), "{stats}");
            assert!(stats.contains("use crate::policies::PostPolicy;"), "{stats}");
            assert!(
                stats.contains("if Ability::check(PostPolicy::view_any, Some(context.user()), ())"),
                "{stats}"
            );
        }
        assert!(
            project
                .read("src/admin/widgets/posts.rs")
                .contains("/// Counts the posts that the user may list.")
        );
        let home = project.read(DASHBOARD);
        assert!(home.contains("use crate::policies::PostPolicy;"), "{home}");
        assert!(
            home.contains(".add_with::<PostsPerDay>(|widget| widget.visible_for(PostPolicy::view_any))"),
            "{home}"
        );
        assert!(home.contains(".add::<TagsPerDay>()"), "{home}");
    }

    #[test]
    fn a_model_that_has_the_name_of_what_the_widget_imports_goes_by_its_path() {
        let project = blog("table");
        project.write(
            "src/models/mod.rs",
            "mod stat;\nmod trend;\n\npub use stat::Stat;\npub use trend::Trend;\n",
        );
        for (file, model) in [("stat", "Stat"), ("trend", "Trend")] {
            project.write(
                &format!("src/models/{file}.rs"),
                &format!("#[model]\npub struct {model} {{\n    pub id: i64,\n    pub created_at: Timestamp,\n}}\n"),
            );
        }
        let of = |kind, model: &str| Options {
            models: vec![model.to_owned()],
            ..Options::of(kind)
        };

        make(&project.0, "Figures", &of(Kind::Stats, "Stat")).unwrap();
        make(&project.0, "Days", &of(Kind::Chart, "Trend")).unwrap();
        let error = make(&project.0, "Stat", &of(Kind::Stats, "Stat")).unwrap_err();

        let figures = project.read("src/admin/widgets/figures.rs");
        assert!(figures.contains("use crate::models::User;"), "{figures}");
        assert!(
            figures.contains("context.scope::<crate::models::Stat>(crate::models::Stat::query())"),
            "{figures}"
        );
        let days = project.read("src/admin/widgets/days.rs");
        assert!(days.contains("crate::models::Trend::created_at"), "{days}");
        assert!(
            error.starts_with("The code of a widget has a `Stat` already"),
            "{error}"
        );
        assert!(!project.exists("src/admin/widgets/stat.rs"));
    }

    const HOME: &str = "use halogen::widgets::Widgets;\n\nuse crate::models::User;\n\nimpl Dashboard for \
                        HomeDashboard {\n    fn widgets(widgets: Widgets<User>) -> Widgets<User> {\n        \
                        widgets\n    }\n}\n";

    /// Posts with a resource, whose `fn table` returns `table`, and a policy.
    fn blog(table: &str) -> Scratch {
        let project = panel();
        project.write("rustfmt.toml", "max_width = 120\n");
        project.write("src/lib.rs", "pub mod admin;\npub mod models;\npub mod policies;\n");
        project.write("src/policies.rs", "pub struct PostPolicy;\n");
        project.write("src/admin/mod.rs", "pub mod resources;\n");
        project.write(
            "src/admin/resources/mod.rs",
            "mod post;\n\npub use post::PostResource;\n",
        );
        project.write(
            "src/admin/resources/post.rs",
            &format!(
                "pub struct PostResource;\n\n#[halogen::resource(model = Post, policy = PostPolicy)]\nimpl \
                 ResourceHooks for PostResource {{\n    fn table(table: Table<Post>) -> Table<Post> {{\n        \
                 {table}\n    }}\n}}\n"
            ),
        );
        project.write("src/models/mod.rs", "mod post;\n\npub use post::Post;\n");
        project.write(
            "src/models/post.rs",
            "#[model]\npub struct Post {\n    pub id: i64,\n    pub created_at: Timestamp,\n}\n",
        );
        project
    }

    #[test]
    fn a_table_is_of_the_latest_records_when_its_resource_can_sort_by_them() {
        for sorts in [
            "table.columns((TextColumn::new(Post::id), TextColumn::new(Post::created_at).date_time().sortable()))",
            "table.default_sort(Post::created_at, SortDirection::Asc)",
        ] {
            let project = blog(sorts);
            make(&project.0, "RecentPosts", &table("Post", None)).unwrap();
            let widget = project.read("src/admin/widgets/recent_posts.rs");
            assert!(widget.contains("/// The latest records of `PostResource`"), "{widget}");
            assert!(
                widget.contains(".default_sort(Post::created_at, SortDirection::Desc)"),
                "{widget}"
            );
            assert!(widget.contains("use crate::models::{Post, User};"), "{widget}");
            assert!(widget.contains(r#"Some("Latest posts")"#), "{widget}");
        }

        let project = blog("table.columns((TextColumn::new(Post::id).sortable(), TextColumn::new(Post::created_at)))");
        make(&project.0, "LatestPosts", &table("Post", None)).unwrap();
        let widget = project.read("src/admin/widgets/latest_posts.rs");
        assert!(widget.contains(r#"Some("Posts")"#), "{widget}");
        assert!(!widget.contains("sort"), "{widget}");
        assert!(widget.contains("/// The records of `PostResource`"), "{widget}");
    }

    #[test]
    fn a_table_reads_the_resource_that_its_command_names() {
        let project = blog("table");
        project.write(
            "src/admin/resources/mod.rs",
            "mod draft;\nmod post;\n\npub use draft::DraftResource;\npub use post::PostResource;\n",
        );
        project.write(
            "src/admin/resources/draft.rs",
            "#[halogen::resource(model = Post)]\nimpl ResourceHooks for DraftResource {}\n",
        );

        assert_eq!(
            make(&project.0, "Drafts", &table("Post", None)).unwrap_err(),
            "`Post` has several resources: name one with --resource, DraftResource or PostResource."
        );
        assert_eq!(
            make(&project.0, "Drafts", &Options::of(Kind::Table(Some("DraftResource")))).unwrap_err(),
            "A table widget lists a model's records: name it with --model."
        );
        make(&project.0, "Drafts", &table("Post", Some("DraftResource"))).unwrap();
        assert!(
            project
                .read("src/admin/widgets/drafts.rs")
                .contains("TableWidget<DraftResource>")
        );
        assert_eq!(
            make(&project.0, "Tags", &table("Tag", None)).unwrap_err(),
            "The panel has no resource of `Tag`: create it first, with `laravel make:halogen-resource Tag`, or name \
             another panel's with --resource."
        );
    }

    #[test]
    fn the_flags_pick_one_kind() {
        assert_eq!(kind(false, false, false, None), Ok(Kind::Stats));
        assert_eq!(kind(false, true, false, None), Ok(Kind::Chart));
        assert_eq!(kind(false, false, true, None), Ok(Kind::Table(None)));
        assert_eq!(
            kind(false, false, true, Some("PostResource")),
            Ok(Kind::Table(Some("PostResource")))
        );
        assert!(kind(true, true, false, None).is_err());
        assert!(kind(false, true, false, Some("PostResource")).is_err());
    }

    #[test]
    fn a_table_and_a_chart_read_one_model_and_a_path_needs_one() {
        let of = |kind, models: &[&str], path: Option<&str>| Options {
            models: models.iter().map(|model| (*model).to_owned()).collect(),
            path: path.map(Into::into),
            ..Options::of(kind)
        };
        let file = Some("src/models/post.rs");
        assert!(check(&of(Kind::Table(None), &["Post", "Tag"], None)).is_err());
        assert!(check(&of(Kind::Stats, &[], file)).is_err());
        assert!(check(&of(Kind::Chart, &["Post", "Tag"], None)).is_err());
        assert!(check(&of(Kind::Stats, &["Post", "Tag"], file)).is_err());
        assert_eq!(check(&of(Kind::Stats, &["Post", "Tag"], None)), Ok(()));
        assert_eq!(check(&of(Kind::Chart, &["Post"], file)), Ok(()));
        assert_eq!(check(&of(Kind::Table(None), &["Post"], file)), Ok(()));
    }
}
