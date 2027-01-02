//! `halogen:install`: the admin panel that it scaffolds with the renderer that `HalogenServiceProvider`
//! names, and the files that it writes, each once.

mod features;
mod star;
mod steps;
#[cfg(test)]
mod tests;
mod user;

use std::path::Path;

use laravel::console::{Console, command};
use laravel::db::{self, Driver};
use laravel::prelude::Inject;

use self::features::{Feature, UserKey};
use super::project::{Note, PANEL, Project, report};
use crate::renderer::PanelRenderer;

const RESOURCES: &str = "src/admin/resources/mod.rs";
const POLICY: &str = "src/policies/admin.rs";
const POLICIES: &str = "src/policies/mod.rs";
const USER_MODEL: &str = "src/models/user.rs";
const MODELS: &str = "src/models/mod.rs";
const MIGRATIONS: &str = "database/migrations";
const CONSOLE: &str = "src/console/mod.rs";
const USER_COMMAND: &str = "src/console/make_halogen_user.rs";
const SKILL: &str = ".agents/skills/halogen/SKILL.md";
const SKILLS: &str = ".agents/skills";
const QUICKSTART: &str = "https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart";
const EXTENSION: &str = "https://halogenhq.dev/rust/docs/0.x/reference/databases#turning-on-accents-in-postgresql";

/// The agent skill points at the documentation shared by people and coding agents.
const SKILL_SOURCE: &str = include_str!("../../../resources/agents/halogen/SKILL.md");
/// What starts the development server, which the developer registers in their agent's own configuration.
const SERVER_COMMAND: &str = "cargo run --features halogen/dev-mcp -- halogen:mcp";

/// Scaffold the admin panel with the renderer that `HalogenServiceProvider` names, its policy, the
/// test that it boots and the `make:halogen-user` command, and register the panel in `src/app.rs`.
#[command("halogen:install")]
pub(super) async fn install(
    renderer: Inject<PanelRenderer>,
    /// Also write the model and the migration of the users' database notifications.
    #[arg(long)]
    notifications: bool,
    /// Also write the model and the migration of the users' saved views of the lists.
    #[arg(long)]
    saved_views: bool,
    /// Also write the model and the migration of the users' layouts of the dashboards.
    #[arg(long)]
    dashboard_layouts: bool,
    /// Also write the model and the migration of the panel's activity log.
    #[arg(long)]
    activity_log: bool,
    /// Also write the model and the migration of the discussions of records and pages.
    #[arg(long)]
    discussions: bool,
    /// Also write the model and the migration of the collaborative fields' drafts.
    #[arg(long)]
    collaboration: bool,
    /// Also write the migrations of the workflow tables that run the imports and of the
    /// `imported_rows` table that records each import's written rows.
    #[arg(long)]
    imports: bool,
    /// Also write the models and the migrations of the users' personal access tokens and of the
    /// panel's OAuth server, with which AI clients act as them.
    #[arg(long)]
    ai: bool,
    /// Also write the models and the migration of the users' conversations with the panel's
    /// assistant, and of the screens that they save from it.
    #[arg(long)]
    assistant: bool,
    /// Also write the `halogen` agent skill to `.agents/skills/halogen`, and print the command that
    /// a coding agent starts the development server with.
    #[arg(long)]
    agents: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let options = Options {
        notifications,
        saved_views,
        dashboard_layouts,
        activity_log,
        discussions,
        collaboration,
        imports,
        ai,
        assistant,
        agents,
    };
    let installed = scaffold(&base, &renderer, options);
    let code = report(console, installed);
    if code == 0 {
        if console.is_interactive() {
            star::offer(console).await;
        }
        let address = crate::url::app_address(None, "/admin");
        let is_postgres = db::default_connection().is_ok_and(|connection| connection.driver() == Driver::Postgres);
        console.success(next_steps(&Project { base: &base }, &address, is_postgres));
    }
    code
}

/// The commands that lead from the installed panel to a login in it, and its `address`.
fn next_steps(project: &Project<'_>, address: &str, is_postgres: bool) -> String {
    let mut steps = vec!["laravel migrate"];
    if project.exists(USER_COMMAND) {
        steps.push(if project.has_verified_users() {
            "laravel make:halogen-user --verified"
        } else {
            "laravel make:halogen-user"
        });
    }
    steps.push("laravel dev");
    let steps: String = steps
        .iter()
        .enumerate()
        .map(|(at, step)| format!("  {}. {step}\n", at + 1))
        .collect();
    let agents = if project.exists(SKILLS) && !project.exists(SKILL) {
        "\nFor your coding agent: laravel halogen:install --agents"
    } else {
        ""
    };
    let extension = if is_postgres {
        format!("\nThe search needs an extension of PostgreSQL: {EXTENSION}")
    } else {
        String::new()
    };
    format!("Your panel is ready. Next:\n\n{steps}\nThen open {address}\nDocs: {QUICKSTART}{extension}{agents}")
}

/// What `halogen:install` writes besides the panel.
#[derive(Default)]
pub(crate) struct Options {
    /// The table of the users' database notifications.
    pub(crate) notifications: bool,
    /// The table of the users' saved views.
    pub(crate) saved_views: bool,
    /// The table of the users' dashboard layouts.
    pub(crate) dashboard_layouts: bool,
    /// The table of the panel's activity log.
    pub(crate) activity_log: bool,
    /// The table of the discussions.
    pub(crate) discussions: bool,
    /// The table of the collaborative fields' drafts.
    pub(crate) collaboration: bool,
    /// The workflow tables and the `imported_rows` table of the imports.
    pub(crate) imports: bool,
    /// The tables of the users' personal access tokens and of the panel's OAuth server.
    pub(crate) ai: bool,
    /// The tables of the users' conversations with the assistant, and of their saved screens.
    pub(crate) assistant: bool,
    /// The agent skill.
    pub(crate) agents: bool,
}

/// Scaffolds the panel, drawn by `renderer`, under the project at `base`, with what `options` adds.
/// Leaves what exists as it is, so it can run again.
pub(crate) fn scaffold(base: &Path, renderer: &PanelRenderer, options: Options) -> Result<Vec<Note>, String> {
    let project = Project { base };
    let mut notes = Vec::new();

    let user = project.read(USER_MODEL).ok();
    project.admin_policy(project.has_verified_users(), &mut notes)?;
    project.panel(renderer, &mut notes)?;
    project.panel_test(&mut notes)?;
    for module in ["admin", "policies"] {
        project.declare_in_lib(module, &mut notes)?;
    }
    project.register_panel("admin", &mut notes)?;
    project.user_command(user.as_deref(), &mut notes)?;

    let features: Vec<&Feature> = options.features().collect();
    let key = match user.as_deref() {
        _ if !features.iter().any(|feature| feature.has_user) => UserKey::default(),
        Some(source) => UserKey::of(source)?,
        None => {
            notes.push(Note::Warn(format!(
                "Can't read {USER_MODEL}, so each `user_id` is an `i64`."
            )));
            UserKey::default()
        }
    };
    for feature in features {
        project.feature(feature, &key, &mut notes)?;
    }
    if options.imports {
        project.imports(&mut notes)?;
    }
    if options.ai && user.is_some_and(|source| !source.contains("MustVerifyEmail")) {
        notes.push(Note::Warn(format!(
            "The OAuth server finds an identity provider's user by their verified email address: derive \
             `laravel::auth::MustVerifyEmail` on `User` in {USER_MODEL}, and add `auth.discover(\"halogen\")` to the \
             application's `with_auth`, for the page that its verification links open."
        )));
    }
    if options.agents {
        project.agents(&mut notes)?;
    }

    if notes.is_empty() {
        notes.push(Note::Done("Halogen is already installed.".to_owned()));
    }
    if options.agents {
        notes.push(Note::Snippet(
            "Register the server `halogen` with your coding agent, to start from the application's root".to_owned(),
            SERVER_COMMAND.to_owned(),
        ));
    }
    Ok(notes)
}
