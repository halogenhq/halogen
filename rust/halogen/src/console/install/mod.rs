//! `halogen:install`: the admin panel that it scaffolds with the renderer that `HalogenServiceProvider`
//! names, and the files that it writes, each once.

mod source;
mod star;
mod steps;
mod tables;
#[cfg(test)]
mod tests;
mod user;

use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;

pub(super) use self::source::{add_provider, declare_module, provider_snippet};
use super::model::Model;
use super::project::{Note, Project, report};
use crate::renderer::PanelRenderer;

const PANEL: &str = "src/admin/mod.rs";
pub(super) const DASHBOARD: &str = "src/admin/dashboard.rs";
const RESOURCES: &str = "src/admin/resources/mod.rs";
const POLICY: &str = "src/policies/admin.rs";
const POLICIES: &str = "src/policies/mod.rs";
const LIB: &str = "src/lib.rs";
const MANIFEST: &str = "Cargo.toml";
const APP: &str = "src/app.rs";
const USER_MODEL: &str = "src/models/user.rs";
const MODELS: &str = "src/models/mod.rs";
const NOTIFICATION_MODEL: &str = "src/models/database_notification.rs";
const MIGRATIONS: &str = "database/migrations";
const NOTIFICATIONS_MIGRATION: &str = "_create_notifications_table.rs";
const SAVED_VIEW_MODEL: &str = "src/models/saved_view.rs";
const SAVED_VIEWS_MIGRATION: &str = "_create_saved_views_table.rs";
const ACTIVITY_MODEL: &str = "src/models/activity_entry.rs";
const ACTIVITY_MIGRATION: &str = "_create_activity_log_table.rs";
const DISCUSSION_MODEL: &str = "src/models/discussion_message.rs";
const DISCUSSION_MIGRATION: &str = "_create_halogen_discussion_messages_table.rs";
const COLLABORATION_MODEL: &str = "src/models/collaboration_draft.rs";
const COLLABORATION_MIGRATION: &str = "_create_halogen_collaboration_drafts_table.rs";
const ACCESS_TOKEN_MODEL: &str = "src/models/access_token.rs";
const ACCESS_TOKENS_MIGRATION: &str = "_create_halogen_access_tokens_table.rs";
const OAUTH_MIGRATION: &str = "_create_halogen_oauth_tables.rs";
const WORKFLOW_MIGRATION: &str = "_create_workflow_tables.rs";
const IMPORTED_ROWS_MIGRATION: &str = "_create_imported_rows_table.rs";
const CONSOLE: &str = "src/console/mod.rs";
const USER_COMMAND: &str = "src/console/make_halogen_user.rs";
const PANEL_TEST: &str = "tests/panel_boots.rs";
const SKILL: &str = ".agents/skills/halogen/SKILL.md";
const NEXT_STEPS: &str = "Add a resource with `make:halogen-resource User --generate`, create a user with `make:halogen-user`, then open /admin.";

/// The agent skill points at the documentation shared by people and coding agents.
const SKILL_SOURCE: &str = include_str!("../../../resources/agents/halogen/SKILL.md");

/// The panel, drawn by the renderer that the host's code names by `renderer`, its
/// [`Renderer::PATH`](crate::Renderer::PATH), with its dashboard.
fn panel_stub(renderer: &str) -> String {
    format!(
        "pub mod dashboard;
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {{
    Panel::new(AdminPolicy::view_panel)
        .renderer::<{renderer}>()
        .dashboard::<dashboard::AdminDashboard>()
}}
"
    )
}

/// The test that the panel boots, which a resource added later must keep passing, with the
/// application's configuration, as the boot reads it. The laravel-rust skeleton names the
/// application's library `app`.
const PANEL_TEST_STUB: &str =
    "//! The panel's resources and pages fit together, as its boot checks with the application's
//! configuration: their slugs, their labels, the resources of their relationships' models, what each
//! resource's builders found wrong, the components that the asset modules list, and the plugins'
//! config sections.

use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
";

/// Scaffold the admin panel with the renderer that `HalogenServiceProvider` names, its policy, its
/// dashboard, the test that it boots and the `make:halogen-user` command, and register the panel in
/// `src/app.rs`.
#[command("halogen:install")]
pub(super) async fn install(
    renderer: Inject<PanelRenderer>,
    /// Also write the model and the migration of the users' database notifications.
    #[arg(long)]
    notifications: bool,
    /// Also write the model and the migration of the users' saved views of the lists.
    #[arg(long)]
    saved_views: bool,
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
    /// Also write the `halogen` agent skill to `.agents/skills/halogen`, with links to the
    /// documentation index and per-page Markdown on halogenhq.dev.
    #[arg(long)]
    agents: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let options = Options {
        notifications,
        saved_views,
        activity_log,
        discussions,
        collaboration,
        imports,
        ai,
        agents,
    };
    let installed = scaffold(&base, &renderer, options);
    let code = report(console, installed);
    if code == 0 {
        if console.is_interactive() {
            star::offer(console).await;
        }
        console.success(NEXT_STEPS);
    }
    code
}

/// What `halogen:install` writes besides the panel.
#[derive(Default)]
pub(crate) struct Options {
    /// The table of the users' database notifications.
    pub(crate) notifications: bool,
    /// The table of the users' saved views.
    pub(crate) saved_views: bool,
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
    /// The agent skill.
    pub(crate) agents: bool,
}

/// Scaffolds the panel, drawn by `renderer`, under the project at `base`, with what `options` adds.
/// Leaves what exists as it is, so it can run again.
pub(crate) fn scaffold(base: &Path, renderer: &PanelRenderer, options: Options) -> Result<Vec<Note>, String> {
    let project = Project { base };
    let mut notes = Vec::new();

    let user = project.read(USER_MODEL).ok();
    let verified = user
        .as_deref()
        .and_then(|source| Model::parse(source, "User").ok())
        .is_some_and(|user| user.fields.iter().any(|f| f.name == "email_verified_at"));
    project.admin_policy(verified, &mut notes)?;
    project.panel(renderer, &mut notes)?;
    project.panel_test(&mut notes)?;
    project.declare_modules(&mut notes)?;
    project.register_panel(&mut notes)?;
    project.contract_checks(&mut notes)?;
    project.user_command(user.as_deref(), &mut notes)?;
    if options.notifications {
        project.notifications(user.as_deref(), &mut notes)?;
    }
    if options.saved_views {
        project.saved_views(user.as_deref(), &mut notes)?;
    }
    if options.activity_log {
        project.activity_log(user.as_deref(), &mut notes)?;
    }
    if options.discussions {
        project.discussions(user.as_deref(), &mut notes)?;
    }
    if options.collaboration {
        project.collaboration(&mut notes)?;
    }
    if options.imports {
        project.imports(&mut notes)?;
    }
    if options.ai {
        project.access_tokens(user.as_deref(), &mut notes)?;
        project.oauth(user.as_deref(), &mut notes)?;
    }
    if options.agents {
        project.agents(&mut notes)?;
    }

    if notes.is_empty() {
        notes.push(Note::Done("Halogen is already installed.".to_owned()));
    }
    Ok(notes)
}
