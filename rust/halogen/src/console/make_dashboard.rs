use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_widget::{self, DASHBOARD, Draft, Kind, Options, add_to_dashboard};
use super::model::Crate;
use super::project::{Flags, Note, PanelModule, Project, report};

/// Create a dashboard and add it to the panel. With `--home` it is the panel's home, which opens on the
/// counts of the panel's first resources and which `make:halogen-widget` adds its widgets to.
#[command("make:halogen-dashboard")]
pub(super) async fn make_dashboard(
    /// The dashboard, such as `Sales` or `SalesDashboard`.
    name: String,
    /// Make it the panel's home, in place of the panel's own.
    #[arg(long)]
    home: bool,
    /// The panel that the dashboard joins, by its ID type, such as `Write`: the dashboard goes in its
    /// module, `src/write/`. The admin panel by default.
    #[arg(long, value_name = "PANEL")]
    panel: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-dashboard")
        .and_then(|()| make(&base, &name, &PanelModule::of(panel.as_deref()), home, flags.force));
    report(console, made)
}

/// Writes `dashboards/<name>.rs` of `panel` under the project at `base`, or the home in [`DASHBOARD`], and adds
/// the dashboard to the panel.
pub(crate) fn make(base: &Path, name: &str, panel: &PanelModule, home: bool, force: bool) -> Result<Vec<Note>, String> {
    let studly = name.studly();
    let base_name = studly.strip_suffix("Dashboard").unwrap_or(&studly);
    if base_name.is_empty() {
        return Err("Name the dashboard, such as `Sales`.".to_owned());
    }
    let (dashboard, snake, title) = (format!("{base_name}Dashboard"), base_name.snake(), base_name.headline());
    let project = Project { base };
    let file = if home {
        refuse_another_home(&project, panel, &dashboard)?;
        panel.file(DASHBOARD)
    } else {
        panel.file(&format!("dashboards/{snake}.rs"))
    };
    project.refuse_existing(&file, force)?;

    let slug = if home { String::new() } else { base_name.kebab() };
    let about = if home {
        let home = match &panel.id {
            None => "The panel's home".to_owned(),
            Some(id) => format!("The home of the {} panel", id.headline()),
        };
        format!("{home}, which shows each widget that `make:halogen-widget` writes.")
    } else {
        format!("The {title} dashboard, at `/{slug}`.")
    };
    // The home's title is the panel's own "Dashboard", translated.
    let title = if home {
        String::new()
    } else {
        format!("\n    fn title() -> Label {{\n        \"{title}\".into()\n    }}\n")
    };
    let values = [
        ("dashboard", dashboard.as_str()),
        ("slug", &slug),
        ("about", &about),
        ("title", &title),
        ("label_import", if home { "" } else { ", i18n::Label" }),
    ];
    let mut code = project.render("dashboard.rs.stub", &values);
    let mut notes = vec![Note::Done(format!("Created {file}."))];
    let module = if home {
        let stats = format!("{base_name}Stats");
        // The figures that the application has stay.
        let draft = (!project.exists(&panel.file(&format!("widgets/{}.rs", stats.snake()))))
            .then(|| draft_stats(&project, panel, &stats))
            .transpose()?;
        code = add_to_dashboard(&code, panel, &stats, &format!(".add::<{stats}>()"), None).ok_or(
            "stubs/halogen/dashboard.rs.stub has no `fn widgets` that returns its `widgets`, which a home needs.",
        )?;
        project.write(&file, &code)?;
        if let Some(draft) = draft {
            notes.extend(draft.write(&project)?);
        }
        "dashboard"
    } else {
        project.write(&file, &code)?;
        project.export(&panel.file("dashboards/mod.rs"), &snake, &[&dashboard], &mut notes)?;
        "dashboards"
    };
    let call = format!(".dashboard::<{module}::{dashboard}>()");
    project.add_to_panel(
        &panel.file("mod.rs"),
        module,
        "dashboard",
        &dashboard,
        &call,
        &mut notes,
    )?;
    notes.push(Note::Warn(format!(
        "Every user of the panel may open it, unless {dashboard}'s `authorize` names a stricter ability."
    )));
    Ok(notes)
}

/// Fails when a dashboard other than `dashboard` is the panel's home, or [`DASHBOARD`] holds something else.
fn refuse_another_home(project: &Project<'_>, panel: &PanelModule, dashboard: &str) -> Result<(), String> {
    if let Some((home, declared)) = Crate::read(project.base).home(&panel.file(""))
        && home != dashboard
    {
        return Err(format!(
            "The panel has a home, {home} in {}, and a panel has one. Change it, or remove it from the panel first.",
            declared.file
        ));
    }
    let file = panel.file(DASHBOARD);
    match project.read(&file) {
        Ok(source) if !edit::declares_struct(&source, dashboard) => {
            Err(format!("{file} holds something other than {dashboard}. Move it first."))
        }
        _ => Ok(()),
    }
}

/// The figures of a home, so that it isn't blank before the first widget of the application's own.
fn draft_stats(project: &Project<'_>, panel: &PanelModule, widget: &str) -> Result<Draft, String> {
    let krate = Crate::read(project.base);
    let mut models = krate.resource_models(&panel.file(""));
    models.truncate(4);
    // The users of a tenant's panel belong to other tenants too.
    let has_tenants = project
        .read(&panel.file("mod.rs"))
        .unwrap_or_default()
        .contains(".tenant::<");
    if models.is_empty() && !has_tenants && krate.find("User").is_some_and(|user| user.is_model) {
        models.push("User");
    }
    let options = Options {
        kind: Kind::Stats,
        models: models.into_iter().map(Into::into).collect(),
        path: None,
        dashboard: true,
        force: false,
        panel: panel.clone(),
    };
    make_widget::draft(project, widget, &options)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::console::project::PANEL;
    use crate::console::scratch::Scratch;

    const DASHBOARD: &str = "src/admin/dashboard.rs";

    fn panel() -> Scratch {
        Scratch::new(&[
            ("src/lib.rs", "pub mod admin;\npub mod models;\n"),
            (
                PANEL,
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .renderer::<React>()\n}\n",
            ),
            ("src/models/mod.rs", "mod user;\n\npub use user::User;\n"),
            (
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n}\n",
            ),
        ])
    }

    #[test]
    fn a_home_joins_the_panel_that_it_names() {
        let project = panel();
        project.write("src/write/mod.rs", &project.read(PANEL));
        let admin = project.read(PANEL);
        make(&project.0, "Home", &PanelModule::of(None), true, false).unwrap();

        make(&project.0, "Desk", &PanelModule::of(Some("write")), true, false).unwrap();

        let home = project.read("src/write/dashboard.rs");
        assert!(home.contains("/// The home of the Write panel, which"), "{home}");
        assert!(home.contains("use crate::write::widgets::DeskStats;"), "{home}");
        assert!(project.exists("src/write/widgets/desk_stats.rs"));
        let panel = project.read("src/write/mod.rs");
        assert!(panel.contains(".dashboard::<dashboard::DeskDashboard>()"), "{panel}");
        assert!(!project.exists("src/admin/widgets/desk_stats.rs"));
        assert_ne!(project.read(PANEL), admin);
        assert!(!project.read(PANEL).contains("DeskDashboard"));
    }

    #[test]
    fn a_dashboard_has_a_slug_and_a_title_and_joins_the_panel() {
        let project = panel();

        make(&project.0, "SalesReport", &PanelModule::of(None), false, false).unwrap();

        let dashboard = project.read("src/admin/dashboards/sales_report.rs");
        assert!(
            dashboard.contains("impl Dashboard for SalesReportDashboard {"),
            "{dashboard}"
        );
        assert!(
            dashboard.contains("const SLUG: &'static str = \"sales-report\";"),
            "{dashboard}"
        );
        assert!(dashboard.contains("\"Sales Report\".into()"), "{dashboard}");
        assert_eq!(
            project.read("src/admin/dashboards/mod.rs"),
            "mod sales_report;\n\npub use sales_report::SalesReportDashboard;\n"
        );
        let panel = project.read(PANEL);
        assert!(panel.contains("pub mod dashboards;"), "{panel}");
        assert!(
            panel.contains(".renderer::<React>()\n        .dashboard::<dashboards::SalesReportDashboard>()\n}"),
            "{panel}"
        );
        assert!(make(&project.0, "SalesReportDashboard", &PanelModule::of(None), false, false).is_err());
        assert!(make(&project.0, "Dashboard", &PanelModule::of(None), false, false).is_err());
    }

    #[test]
    fn a_home_opens_on_the_counts_of_the_panels_resources() {
        let project = panel();

        make(&project.0, "Home", &PanelModule::of(None), true, false).unwrap();

        let home = project.read(DASHBOARD);
        assert!(home.contains("const SLUG: &'static str = \"\";"), "{home}");
        assert!(!home.contains("fn title"), "{home}");
        assert!(home.contains("widgets.add::<HomeStats>()"), "{home}");
        assert!(home.contains("use crate::admin::widgets::HomeStats;"), "{home}");
        assert!(project.read(PANEL).contains(".dashboard::<dashboard::HomeDashboard>()"));
        let stats = project.read("src/admin/widgets/home_stats.rs");
        assert!(stats.contains("context.scope::<User>(User::query())"), "{stats}");

        project.write(
            "src/admin/resources/mod.rs",
            "mod order;\n\npub use order::OrderResource;\n",
        );
        project.write(
            "src/admin/resources/order.rs",
            "pub struct OrderResource;\n\n#[halogen::resource(model = Order, policy = OrderPolicy)]\nimpl \
             ResourceHooks for OrderResource {}\n",
        );
        project.write(
            "src/models/mod.rs",
            "mod order;\nmod user;\n\npub use order::Order;\npub use user::User;\n",
        );
        project.write(
            "src/models/order.rs",
            "#[model]\npub struct Order {\n    pub id: i64,\n}\n",
        );
        // The figures that the application has stay.
        make(&project.0, "Home", &PanelModule::of(None), true, true).unwrap();
        assert_eq!(project.read("src/admin/widgets/home_stats.rs"), stats);
        assert!(project.read(DASHBOARD).contains("widgets.add::<HomeStats>()"));

        fs::remove_file(project.0.join("src/admin/widgets/home_stats.rs")).unwrap();
        make(&project.0, "Home", &PanelModule::of(None), true, true).unwrap();
        let stats = project.read("src/admin/widgets/home_stats.rs");
        assert!(stats.contains("context.scope::<Order>(Order::query())"), "{stats}");
        assert!(stats.contains("Ability::check(OrderPolicy::view_any"), "{stats}");
        assert!(!stats.contains("scope::<User>"), "{stats}");
    }

    #[test]
    fn a_panel_has_one_home() {
        let project = panel();
        make(&project.0, "Home", &PanelModule::of(None), true, false).unwrap();
        let (home, panel) = (project.read(DASHBOARD), project.read(PANEL));

        for force in [false, true] {
            assert_eq!(
                make(&project.0, "Start", &PanelModule::of(None), true, force).unwrap_err(),
                "The panel has a home, HomeDashboard in src/admin/dashboard.rs, and a panel has one. Change it, or \
                 remove it from the panel first."
            );
        }
        assert!(make(&project.0, "Home", &PanelModule::of(None), true, false).is_err());
        assert_eq!((project.read(DASHBOARD), project.read(PANEL)), (home, panel));
        assert!(!project.exists("src/admin/widgets/start_stats.rs"));

        // A dashboard that the command didn't write.
        let project = self::panel();
        project.write(
            "src/admin/dashboards.rs",
            "impl PanelPage for Desk {\n    const SLUG: &'static str = \"\";\n}\n",
        );
        project.write(PANEL, "pub mod dashboards;\n");
        let error = make(&project.0, "Home", &PanelModule::of(None), true, false).unwrap_err();
        assert!(error.contains("Desk in src/admin/dashboards.rs"), "{error}");
        project.write("src/admin/dashboards.rs", "");
        project.write(DASHBOARD, "pub fn dashboard() {}\n");
        let error = make(&project.0, "Home", &PanelModule::of(None), true, true).unwrap_err();
        assert!(error.contains("holds something other than HomeDashboard"), "{error}");
    }

    #[test]
    fn a_home_that_cannot_be_written_leaves_no_file() {
        let project = panel();
        project.write("src/admin/resources/mod.rs", "");
        project.write("src/models/mod.rs", "mod user;\n\npub use user::User;\n");
        project.write("src/models/user.rs", "#[model]\npub struct User(i64);\n");

        assert!(make(&project.0, "Home", &PanelModule::of(None), true, false).is_err());

        assert!(!project.exists(DASHBOARD));
        assert!(!project.read(PANEL).contains("dashboard"));
    }
}
