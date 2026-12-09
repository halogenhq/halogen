use std::fs;
use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::time::Timestamp;
use syn::{Fields, Item, Type};

use super::edit;
use super::model::{Kind, Model};
use super::project::{Note, Project, report};
use super::stub::MANAGED;
use crate::renderer::PanelRenderer;

const PANEL: &str = "src/admin/mod.rs";
pub(super) const DASHBOARD: &str = "src/admin/dashboard.rs";
const RESOURCES: &str = "src/admin/resources/mod.rs";
const POLICY: &str = "src/policies/admin.rs";
const POLICIES: &str = "src/policies/mod.rs";
const LIB: &str = "src/lib.rs";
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
const CONSOLE: &str = "src/console/mod.rs";
const USER_COMMAND: &str = "src/console/make_halogen_user.rs";
const PANEL_TEST: &str = "tests/panel_boots.rs";
const SKILL: &str = ".agents/skills/halogen/SKILL.md";
const DOCS_PATH: &str = ".agents/skills/halogen/scripts/docs-path.sh";

/// The agent skill, whose samples compile as doctests of the demo app (`examples/demo/src/lib.rs`),
/// and the script that finds the docs it reads.
const SKILL_SOURCE: &str = include_str!("../../resources/agents/halogen/SKILL.md");
const DOCS_PATH_SCRIPT: &str = include_str!("../../resources/agents/halogen/scripts/docs-path.sh");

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
pub async fn install(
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
    /// Also write the models and the migrations of the users' personal access tokens and of the
    /// panel's OAuth server, with which AI clients act as them.
    #[arg(long)]
    ai: bool,
    /// Also write the `halogen` agent skill to `.agents/skills/halogen`, with the script that finds
    /// the docs of the installed Halogen.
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
        ai,
        agents,
    };
    report(console, scaffold(&base, &renderer, options))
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
    notes.push(Note::Done(
        "Add a resource with `make:halogen-resource User --generate`, create a user with `make:halogen-user`, then \
         open /admin."
            .to_owned(),
    ));
    Ok(notes)
}

impl Project<'_> {
    /// Writes `src/policies/admin.rs` and exports `AdminPolicy` from `crate::policies`.
    fn admin_policy(&self, verified: bool, notes: &mut Vec<Note>) -> Result<(), String> {
        let code = admin_policy(verified);
        match self.read(POLICY) {
            Ok(source) if edit::declares_struct(&source, "AdminPolicy") => {}
            Ok(_) => notes.push(Note::Snippet(format!("Add `AdminPolicy` to {POLICY}"), code)),
            Err(_) => {
                self.write(POLICY, &code)?;
                let who = match verified {
                    true => "users with a verified email address",
                    false => "every user",
                };
                notes.push(Note::Warn(format!(
                    "Created {POLICY}, which lets {who} into the panel only when APP_ENV is local or testing. \
                     Edit `view_panel` in {POLICY} to choose who may use the panel elsewhere."
                )));
            }
        }

        let source = self.read(POLICIES).unwrap_or_default();
        let edited = edit::add_module(&source, "admin", "AdminPolicy");
        if edited != source {
            self.write(POLICIES, &edited)?;
            notes.push(Note::Done(format!("Exported `AdminPolicy` from {POLICIES}.")));
        }
        Ok(())
    }

    /// Writes `src/admin/mod.rs`, the panel drawn by `renderer`, with an empty `resources` module and
    /// a dashboard without widgets, which `make:halogen-widget` adds to.
    fn panel(&self, renderer: &PanelRenderer, notes: &mut Vec<Note>) -> Result<(), String> {
        let panel = panel_stub(renderer.path);
        match self.read(PANEL) {
            Ok(source) if source.contains("fn panel(") => {}
            Ok(_) => notes.push(Note::Snippet(format!("Add the panel to {PANEL}"), panel)),
            Err(_) => {
                self.write(PANEL, &panel)?;
                notes.push(Note::Done(format!("Created the panel in {PANEL}.")));
            }
        }
        if !self.exists(DASHBOARD) {
            self.write(DASHBOARD, &self.stub("dashboard.rs.stub"))?;
            notes.push(Note::Done(format!("Created the dashboard in {DASHBOARD}.")));
        }
        if !self.exists(RESOURCES) {
            self.write(RESOURCES, "")?;
            notes.push(Note::Done(format!("Created {RESOURCES}.")));
        }
        Ok(())
    }

    /// Writes `tests/panel_boots.rs`, which runs the checks of the panel's boot in a test.
    fn panel_test(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        if !self.exists(PANEL_TEST) {
            self.write(PANEL_TEST, PANEL_TEST_STUB)?;
            notes.push(Note::Done(format!(
                "Created {PANEL_TEST}, whose `panel_boots` test fails on what would stop the panel from booting."
            )));
        }
        Ok(())
    }

    /// Declares `pub mod admin;` and `pub mod policies;` in `src/lib.rs`.
    fn declare_modules(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let source = self.read(LIB).unwrap_or_default();
        let mut edited = source.clone();
        for module in ["admin", "policies"] {
            match declare_module(&edited, module, true) {
                Some(next) => edited = next,
                None => notes.push(Note::Snippet(
                    format!("Declare the module in {LIB}"),
                    format!("pub mod {module};"),
                )),
            }
        }
        if edited != source {
            self.write(LIB, &edited)?;
            notes.push(Note::Done(format!(
                "Declared the `admin` and `policies` modules in {LIB}."
            )));
        }
        Ok(())
    }

    /// Writes the model of the users' database notifications and the migration of its table, and
    /// exports the model from `crate::models`.
    fn notifications(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => {
                notes.push(Note::Warn(format!(
                    "Can't read {USER_MODEL}, so the notifications' `user_id` is an `i64`."
                )));
                UserKey::INTEGER
            }
        };
        if !self.exists(NOTIFICATION_MODEL) {
            self.write(NOTIFICATION_MODEL, &notification_model(&key))?;
            notes.push(Note::Done(format!("Created {NOTIFICATION_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "database_notification", "DatabaseNotification");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `DatabaseNotification` from {MODELS}.")));
        }

        self.migration(NOTIFICATIONS_MIGRATION, &notifications_migration(&key), notes)?;

        if !self
            .read(PANEL)
            .unwrap_or_default()
            .contains(".database_notifications::<")
        {
            notes.push(Note::Snippet(
                format!("Show the notifications in the panel, in {PANEL}"),
                "use crate::models::DatabaseNotification;\n\nPanel::new(AdminPolicy::view_panel)\n    \
                 .database_notifications::<DatabaseNotification>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the model of the users' saved views and the migration of its table, and exports the
    /// model from `crate::models`.
    fn saved_views(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => {
                notes.push(Note::Warn(format!(
                    "Can't read {USER_MODEL}, so the saved views' `user_id` is an `i64`."
                )));
                UserKey::INTEGER
            }
        };
        if !self.exists(SAVED_VIEW_MODEL) {
            self.write(SAVED_VIEW_MODEL, &saved_view_model(&key))?;
            notes.push(Note::Done(format!("Created {SAVED_VIEW_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "saved_view", "SavedView");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `SavedView` from {MODELS}.")));
        }
        self.migration(SAVED_VIEWS_MIGRATION, &saved_views_migration(&key), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(".saved_views::<") {
            notes.push(Note::Snippet(
                format!("Give the lists their Views menus, in {PANEL}"),
                "use crate::models::SavedView;\n\nPanel::new(AdminPolicy::view_panel)\n    .saved_views::<SavedView>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the model of the collaborative fields' drafts and the migration of its table, and
    /// exports the model from `crate::models`.
    fn collaboration(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        if !self.exists(COLLABORATION_MODEL) {
            self.write(COLLABORATION_MODEL, COLLABORATION_MODEL_STUB)?;
            notes.push(Note::Done(format!("Created {COLLABORATION_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "collaboration_draft", "CollaborationDraft");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `CollaborationDraft` from {MODELS}.")));
        }
        self.migration(COLLABORATION_MIGRATION, COLLABORATION_MIGRATION_STUB, notes)?;
        if !self
            .read(PANEL)
            .unwrap_or_default()
            .contains(".collaboration_drafts::<")
        {
            notes.push(Note::Snippet(
                format!("Keep the collaborative fields' drafts, in {PANEL}"),
                "use crate::models::CollaborationDraft;\n\nPanel::new(AdminPolicy::view_panel)\n    \
                 .collaboration_drafts::<CollaborationDraft>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the model of the panel's activity log and the migration of its table, and exports the
    /// model from `crate::models`.
    fn activity_log(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => {
                notes.push(Note::Warn(format!(
                    "Can't read {USER_MODEL}, so the activity log's `user_id` is an `i64`."
                )));
                UserKey::INTEGER
            }
        };
        if !self.exists(ACTIVITY_MODEL) {
            self.write(ACTIVITY_MODEL, &activity_model(&key))?;
            notes.push(Note::Done(format!("Created {ACTIVITY_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "activity_entry", "ActivityEntry");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `ActivityEntry` from {MODELS}.")));
        }
        self.migration(ACTIVITY_MIGRATION, &activity_migration(&key), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(".activity_log::<") {
            notes.push(Note::Snippet(
                format!("Keep the panel's activity log, with its Activity page, in {PANEL}"),
                "use crate::models::ActivityEntry;\n\nPanel::new(AdminPolicy::view_panel)\n    \
                 .activity_log::<ActivityEntry>()\n    .activity_log_page(AdminPolicy::view_activity)"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the model of the discussions and the migration of its table, and exports the model from
    /// `crate::models`.
    fn discussions(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => {
                notes.push(Note::Warn(format!(
                    "Can't read {USER_MODEL}, so the discussions' `user_id` is an `i64`."
                )));
                UserKey::INTEGER
            }
        };
        if !self.exists(DISCUSSION_MODEL) {
            self.write(DISCUSSION_MODEL, &discussion_model(&key))?;
            notes.push(Note::Done(format!("Created {DISCUSSION_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "discussion_message", "DiscussionMessage");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `DiscussionMessage` from {MODELS}.")));
        }
        self.migration(DISCUSSION_MIGRATION, &discussion_migration(&key), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(".discussions::<") {
            notes.push(Note::Snippet(
                format!(
                    "Keep the discussions in {PANEL}, after the database notifications that they notify through, and \
                     give a resource one with `#[halogen::resource(.., discussions)]`"
                ),
                "use crate::models::DiscussionMessage;\n\nPanel::new(AdminPolicy::view_panel)\n    \
                 .database_notifications::<DatabaseNotification>()\n    .discussions::<DiscussionMessage>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the model of the users' personal access tokens and the migration of its table, and
    /// exports the model from `crate::models`.
    fn access_tokens(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => {
                notes.push(Note::Warn(format!(
                    "Can't read {USER_MODEL}, so the access tokens' `user_id` is an `i64`."
                )));
                UserKey::INTEGER
            }
        };
        if !self.exists(ACCESS_TOKEN_MODEL) {
            self.write(ACCESS_TOKEN_MODEL, &access_token_model(&key))?;
            notes.push(Note::Done(format!("Created {ACCESS_TOKEN_MODEL}.")));
        }
        let source = self.read(MODELS).unwrap_or_default();
        let edited = edit::add_module(&source, "access_token", "AccessToken");
        if edited != source {
            self.write(MODELS, &edited)?;
            notes.push(Note::Done(format!("Exported `AccessToken` from {MODELS}.")));
        }
        self.migration(ACCESS_TOKENS_MIGRATION, &access_tokens_migration(&key), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(".access_tokens::<") {
            notes.push(Note::Snippet(
                format!("Keep the users' personal access tokens, in {PANEL}"),
                "use crate::models::AccessToken;\n\nPanel::new(AdminPolicy::view_panel)\n    \
                 .access_tokens::<AccessToken>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the models of the panel's OAuth server, its clients, the users' consents, the
    /// authorization codes and the tokens, and the migration of their tables, and exports the models
    /// from `crate::models`.
    fn oauth(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        let key = match user {
            Some(source) => UserKey::of(source)?,
            None => UserKey::INTEGER,
        };
        let mut models = self.read(MODELS).unwrap_or_default();
        for (module, model, source) in oauth_models(&key) {
            let file = format!("src/models/{module}.rs");
            if !self.exists(&file) {
                self.write(&file, &source)?;
                notes.push(Note::Done(format!("Created {file}.")));
            }
            models = edit::add_module(&models, module, model);
        }
        if models != self.read(MODELS).unwrap_or_default() {
            self.write(MODELS, &models)?;
            notes.push(Note::Done(format!("Exported the OAuth server's models from {MODELS}.")));
        }
        self.migration(OAUTH_MIGRATION, &oauth_migration(&key), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(".oauth_store::<") {
            notes.push(Note::Snippet(
                format!("Serve the MCP server with OAuth, in {PANEL}"),
                "use crate::models::{AccessToken, OAuthClient};\nuse halogen::ai::Mcp;\n\n\
                 Panel::new(AdminPolicy::view_panel)\n    .mcp(Mcp::new().oauth())\n    \
                 .access_tokens::<AccessToken>()\n    .oauth_store::<OAuthClient>()"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Writes the migration `contents` under a name that ends in `suffix`, unless one does already.
    fn migration(&self, suffix: &str, contents: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        let migrated = fs::read_dir(self.base.join(MIGRATIONS)).is_ok_and(|files| {
            files
                .flatten()
                .any(|file| file.file_name().to_string_lossy().ends_with(suffix))
        });
        if !migrated {
            let prefix = Timestamp::now().strftime("%Y_%m_%d_%H%M%S");
            let file = format!("{MIGRATIONS}/{prefix}{suffix}");
            self.write(&file, contents)?;
            notes.push(Note::Done(format!(
                "Created {file}. Run `migrate` to create the table."
            )));
        }
        Ok(())
    }

    /// Writes the agent skill and its `docs-path.sh`. A file that differs from this Halogen's, which
    /// the application may have edited, stays as it is.
    fn agents(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let skill = agent_skill();
        let files = [
            (
                SKILL,
                skill.as_str(),
                "the skill that teaches coding agents Halogen and its translation from Filament",
            ),
            (
                DOCS_PATH,
                DOCS_PATH_SCRIPT,
                "which prints the directory of the installed Halogen's docs",
            ),
        ];
        for (file, contents, what) in files {
            match self.read(file) {
                Ok(existing) if existing == contents => {}
                Ok(_) => notes.push(Note::Warn(format!(
                    "Left {file} as it is, which differs from this Halogen's. Delete it and run `halogen:install \
                     --agents` again to replace it."
                ))),
                Err(_) => {
                    self.write(file, contents)?;
                    notes.push(Note::Done(format!("Created {file}, {what}.")));
                }
            }
        }
        executable(&self.base.join(DOCS_PATH))
    }

    /// Writes `src/console/make_halogen_user.rs`, the application's own `make:halogen-user`, which
    /// creates a `User` from its columns, so that Halogen needs no database driver. A `User` with a
    /// required column that the command can't fill gets the code to finish instead.
    fn user_command(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
        if self.exists(USER_COMMAND) {
            return Ok(());
        }
        let user = match user.map(|source| Model::parse(source, "User")) {
            Some(Ok(user)) => user,
            _ => {
                notes.push(Note::Warn(format!(
                    "Can't read `User` in {USER_MODEL}, so there's no `make:halogen-user` command."
                )));
                return Ok(());
            }
        };
        let code = match user_command(&user) {
            Ok(code) => code,
            Err(reason) => {
                notes.push(Note::Warn(format!("There's no `make:halogen-user` command: {reason}")));
                return Ok(());
            }
        };
        let unset = unset_columns(&user);
        let console = self
            .read(CONSOLE)
            .ok()
            .and_then(|source| declare_module(&source, "make_halogen_user", false));
        match console {
            Some(console) if unset.is_empty() => {
                self.write(USER_COMMAND, &code)?;
                self.write(CONSOLE, &console)?;
                notes.push(Note::Done(format!(
                    "Created {USER_COMMAND}: `make:halogen-user` creates a user who logs in to the panel."
                )));
            }
            _ if unset.is_empty() => notes.push(Note::Snippet(
                format!("Add `make:halogen-user` as {USER_COMMAND}, and declare `mod make_halogen_user;` in {CONSOLE}"),
                code,
            )),
            _ => notes.push(Note::Snippet(
                format!(
                    "Add `make:halogen-user` as {USER_COMMAND} once it sets {}, which `User` requires, and declare \
                     `mod make_halogen_user;` in {CONSOLE}",
                    unset
                        .iter()
                        .map(|column| format!("`{column}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
                code,
            )),
        }
        Ok(())
    }

    /// Adds the panel to the application's providers in `src/app.rs`.
    fn register_panel(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let source = self.read(APP).unwrap_or_default();
        match add_provider(&source, "admin") {
            Some(edited) if edited == source => {}
            Some(edited) => {
                self.write(APP, &edited)?;
                notes.push(Note::Done(format!("Registered the panel in {APP}.")));
            }
            None => notes.push(Note::Snippet(
                format!("Register the panel in {APP}: import `crate::admin` and add it to the providers"),
                provider_snippet("admin"),
            )),
        }
        Ok(())
    }
}

/// The type of the users' key, which the notifications' and the saved views' `user_id` holds, and the
/// column it takes.
#[derive(Debug, PartialEq, Eq)]
struct UserKey {
    ty: &'static str,
    column: &'static str,
}

impl UserKey {
    const INTEGER: Self = Self {
        ty: "i64",
        column: "foreign_id",
    };

    /// The key of the `User` struct in `source`: its `id` field, when its type is one that a model key
    /// may have.
    fn of(source: &str) -> Result<Self, String> {
        let file = syn::parse_file(source).map_err(|error| format!("Can't parse {USER_MODEL}: {error}"))?;
        let id = file
            .items
            .iter()
            .find_map(|item| match item {
                Item::Struct(user) if user.ident == "User" => match &user.fields {
                    Fields::Named(fields) => fields
                        .named
                        .iter()
                        .find(|field| field.ident.as_ref().is_some_and(|i| i == "id")),
                    _ => None,
                },
                _ => None,
            })
            .ok_or_else(|| format!("{USER_MODEL} has no `User` with an `id`"))?;
        let name = match &id.ty {
            Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
            _ => None,
        }
        .unwrap_or_default();
        let (ty, column) = match name.as_str() {
            "i16" => ("i16", "foreign_id"),
            "i32" => ("i32", "foreign_id"),
            "i64" => ("i64", "foreign_id"),
            "u16" => ("u16", "foreign_id"),
            "u32" => ("u32", "foreign_id"),
            "u64" => ("u64", "foreign_id"),
            "Uuid" => ("Uuid", "foreign_uuid"),
            "Ulid" => ("Ulid", "foreign_ulid"),
            "String" => ("String", "string"),
            _ => {
                return Err(format!(
                    "Can't tell the column of `User::id` in {USER_MODEL}: write the notifications' model and \
                     migration by hand"
                ));
            }
        };
        Ok(Self { ty, column })
    }
}

/// The model of the users' database notifications.
fn notification_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::schema::Notification;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A notification that a user keeps in the panel's notifications, which `halogen::Database` stores.
#[model(table = \"notifications\")]
#[halogen::database_notification(user = User)]
pub struct DatabaseNotification {{
    pub id: Ulid,
    pub user_id: {ty},
    pub data: Json<Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' database notifications, whose rows go with their user.
fn notifications_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"notifications\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.json(\"data\");
            table.timestamp(\"read_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"user_id\", \"created_at\", \"id\"]);
            table.index([\"user_id\", \"read_at\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the collaborative fields' drafts.
const COLLABORATION_MODEL_STUB: &str = "use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// The draft of a collaborative field of a record, which its open forms write together until one saves.
#[model(table = \"halogen_collaboration_drafts\")]
#[halogen::collaboration_draft]
pub struct CollaborationDraft {
    pub id: Ulid,
    pub panel: String,
    pub resource: String,
    pub record_key: String,
    pub field: String,
    pub state: Vec<u8>,
    pub version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
";

/// The migration of the collaborative fields' drafts, one per field of a record.
const COLLABORATION_MIGRATION_STUB: &str = "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create(\"halogen_collaboration_drafts\", |table| {
            table.ulid(\"id\").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string(\"panel\").length(64);
            table.string(\"resource\").length(128);
            table.string(\"record_key\");
            table.string(\"field\");
            table.binary(\"state\");
            table.big_integer(\"version\");
            table.timestamps();

            table
                .unique([\"panel\", \"resource\", \"record_key\", \"field\"])
                .name(\"halogen_collaboration_drafts_record_field_unique\");
            table.index([\"panel\", \"updated_at\"]);
        })
        .await
}
";

/// The model of the users' personal access tokens, whose hash its JSON leaves out.
fn access_token_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A personal access token, with which an AI client acts as its user, within the token's grant.
#[model(table = \"halogen_access_tokens\")]
#[halogen::access_token(user = User)]
pub struct AccessToken {{
    pub id: Ulid,
    pub user_id: {ty},
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' personal access tokens, whose rows go with their user. The guard
/// finds a token by its key, and the account page lists a user's newest first.
fn access_tokens_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_access_tokens\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"name\");
            table.string(\"token_hash\").length(64);
            table.json(\"scopes\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"last_used_at\").nullable();
            table.timestamp(\"revoked_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"token_hash\"]);
            table.index([\"user_id\", \"created_at\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The models of the panel's OAuth server, by their module and name: the clients, which carry the
/// store, the users' consents, the authorization codes and the tokens, whose hashes their JSON leaves
/// out, and the identity provider's users linked to the panel's.
fn oauth_models(key: &UserKey) -> [(&'static str, &'static str, String); 5] {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    let ty = key.ty;
    [
        (
            "oauth_client",
            "OAuthClient",
            "use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A client of the panel's OAuth server, known by its metadata document or registered, which holds
/// the server's store.
#[model(table = \"halogen_oauth_clients\")]
#[halogen::oauth_store(user = User)]
pub struct OAuthClient {
    pub id: Ulid,
    pub client_id: String,
    pub name: String,
    pub client_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub redirect_uris: Json<Vec<String>>,
    pub is_registered: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
"
            .to_owned(),
        ),
        (
            "oauth_consent",
            "OAuthConsent",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// What a user, or their organization's identity provider, lets an OAuth client do as them.
#[model(table = \"halogen_oauth_consents\")]
pub struct OAuthConsent {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    pub scopes: Json<Grant>,
    pub issuer: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_authorization_code",
            "OAuthAuthorizationCode",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// An authorization code, which its client exchanges once for tokens.
#[model(table = \"halogen_oauth_authorization_codes\")]
pub struct OAuthAuthorizationCode {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub code_hash: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_token",
            "OAuthToken",
            format!(
                "use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// An OAuth access token and its refresh token, with which a client acts as its user.
#[model(table = \"halogen_oauth_tokens\")]
pub struct OAuthToken {{
    pub id: Ulid,
    pub user_id: {ty},
    pub oauth_client_id: Ulid,
    #[serde(skip)]
    pub token_hash: String,
    #[serde(skip)]
    pub refresh_token_hash: Option<String>,
    pub scopes: Json<Grant>,
    pub resource: String,
    pub expires_at: Timestamp,
    pub refresh_expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
"
            ),
        ),
        (
            "oauth_identity",
            "OAuthIdentity",
            format!(
                "use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

/// A user of an organization's identity provider, by its issuer, tenant and subject, linked to the
/// panel's user whom its grants act as.
#[model(table = \"halogen_oauth_identities\")]
pub struct OAuthIdentity {{
    pub id: Ulid,
    pub user_id: {ty},
    pub issuer: String,
    pub tenant: Option<String>,
    pub subject: String,
    pub created_at: Timestamp,
}}
"
            ),
        ),
    ]
}

/// The migration of the OAuth server's tables. A client's consents, codes and tokens go with it, and
/// a user's with the user, their identity provider's links included. The server finds a code or a
/// token by its hash, a user's consent to a client is one row, and so is an identity's link.
fn oauth_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_oauth_clients\", |table| {{
            table.ulid(\"id\").primary();
            table.string(\"client_id\").unique();
            table.string(\"name\");
            table.text(\"client_uri\").nullable();
            table.text(\"logo_uri\").nullable();
            table.json(\"redirect_uris\");
            table.boolean(\"is_registered\");
            table.timestamps();
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_consents\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.json(\"scopes\");
            table.string(\"issuer\").nullable();
            table.timestamps();

            table.unique([\"user_id\", \"oauth_client_id\"]);
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_authorization_codes\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.string(\"code_hash\").length(64).unique();
            table.text(\"redirect_uri\");
            table.string(\"code_challenge\").length(128);
            table.json(\"scopes\");
            table.string(\"resource\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"created_at\");
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_tokens\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.foreign_ulid(\"oauth_client_id\").references(\"halogen_oauth_clients\").cascade_on_delete();
            table.string(\"token_hash\").length(64).unique();
            table.string(\"refresh_token_hash\").length(64).nullable().unique();
            table.json(\"scopes\");
            table.string(\"resource\");
            table.timestamp(\"expires_at\");
            table.timestamp(\"refresh_expires_at\").nullable();
            table.timestamp(\"revoked_at\").nullable();
            table.timestamp(\"created_at\");

            table.index([\"user_id\", \"oauth_client_id\"]);
        }})
        .await?;
    tx.schema()
        .create(\"halogen_oauth_identities\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"issuer\");
            table.string(\"tenant\").nullable();
            table.string(\"subject\");
            table.timestamp(\"created_at\");

            table.unique([\"issuer\", \"tenant\", \"subject\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the users' saved views.
fn saved_view_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A list's state that a user keeps under a name, which the list's Views menu applies.
#[model(table = \"saved_views\")]
#[halogen::saved_view(user = User)]
pub struct SavedView {{
    pub id: Ulid,
    pub user_id: {ty},
    pub panel: String,
    pub resource: String,
    pub name: String,
    pub state: Json<TableState>,
    pub shared: bool,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the users' saved views, whose rows go with their user.
fn saved_views_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"saved_views\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").constrained().cascade_on_delete();
            table.string(\"panel\");
            table.string(\"resource\");
            table.string(\"name\");
            table.json(\"state\");
            table.boolean(\"shared\").default(false);
            table.boolean(\"is_default\").default(false);
            table.timestamps();

            table.index([\"user_id\"]);
            table.index([\"panel\", \"resource\", \"user_id\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the panel's activity log.
fn activity_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// An entry of the panel's activity log: who did what to which record, and which fields changed.
#[model(table = \"activity_log\")]
#[halogen::activity_log(user = User)]
pub struct ActivityEntry {{
    pub id: Ulid,
    pub user_id: Option<{ty}>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the panel's activity log, whose entries outlive their user and their record.
fn activity_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"activity_log\", |table| {{
            table.ulid(\"id\").primary();
            table.{column}(\"user_id\").nullable().constrained().null_on_delete();
            table.string(\"panel\");
            table.string(\"resource\").nullable();
            table.string(\"record_key\").nullable();
            table.string(\"event\");
            table.string(\"batch\").nullable();
            table.string(\"tenant\").nullable();
            table.json(\"changes\");
            table.timestamp(\"created_at\");

            table.index([\"panel\", \"resource\", \"record_key\", \"created_at\"]);
            table.index([\"user_id\", \"created_at\"]);
            table.index([\"batch\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The model of the discussions' messages.
fn discussion_model(key: &UserKey) -> String {
    let ids = match key.ty {
        "Uuid" => "{Ulid, Uuid}",
        _ => "Ulid",
    };
    format!(
        "use laravel::db::Json;
use laravel::model::model;
use laravel::str::{ids};
use laravel::time::Timestamp;

use crate::models::User;

/// A message of a discussion of a record or a page, in Markdown, which may reply to another and
/// mention users.
#[model(table = \"halogen_discussion_messages\")]
#[halogen::discussion(user = User)]
pub struct DiscussionMessage {{
    pub id: Ulid,
    pub user_id: Option<{ty}>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<serde_json::Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}}
",
        ty = key.ty,
    )
}

/// The migration of the discussions' messages, which outlive their author: a deleted message keeps
/// its place in its thread, and `halogen:prune` deletes those of the records that no longer exist.
fn discussion_migration(key: &UserKey) -> String {
    format!(
        "use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {{
    tx.schema()
        .create(\"halogen_discussion_messages\", |table| {{
            table.ulid(\"id\").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string(\"panel\").length(64);
            table.string(\"context_type\").length(128);
            table.string(\"context_key\");
            table.ulid(\"parent_id\").nullable();
            table.{column}(\"user_id\").nullable().constrained().null_on_delete();
            table.text(\"body\");
            table.json(\"mentions\");
            table.timestamp(\"edited_at\").nullable();
            table.timestamp(\"deleted_at\").nullable();
            table.timestamp(\"created_at\");

            table
                .index([\"panel\", \"context_type\", \"context_key\", \"id\"])
                .name(\"halogen_discussion_messages_context_index\");
            table.index([\"parent_id\"]);
        }})
        .await
}}
",
        column = key.column,
    )
}

/// The columns of `User` that `make:halogen-user` fills in.
const USER_COLUMNS: [&str; 4] = ["name", "email", "password", "email_verified_at"];

/// The source of `make:halogen-user` for `user`, or why there's none.
fn user_command(user: &Model) -> Result<String, String> {
    let has = |name: &str, kind: Kind| user.fields.iter().any(|f| f.name == name && f.kind == kind);
    if !has("email", Kind::Text) || !has("password", Kind::PasswordHash) {
        return Err(format!(
            "`User` in {USER_MODEL} has no `email: String` or no `password: PasswordHash` to log in with."
        ));
    }
    let (name, verified) = (has("name", Kind::Text), has("email_verified_at", Kind::Timestamp));
    let mut out = String::from(
        "use halogen::json::{Map, Value};
use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidationError};

use crate::models::User;

/// Create a user who logs in to the admin panel.
#[command(\"make:halogen-user\")]
pub async fn make_halogen_user(
",
    );
    if name {
        out += "    /// The user's name.\n    #[arg(long)]\n    name: Option<String>,\n";
    }
    out += "    /// The email address that the user logs in with.
    #[arg(long)]
    email: Option<String>,
    /// The user's password. Without it, the command asks for it and hides what you type.
    #[arg(long)]
    password: Option<String>,
";
    if verified {
        out += "    /// Mark the user's email address as verified.\n    #[arg(long)]\n    verified: bool,\n";
    }
    out += "    console: &mut Console,
) -> laravel::Result<u8> {
";
    if name {
        out += "    let name = match name {
        Some(name) => name,
        None => console.ask(\"Name\").required(true).await?,
    };
";
    }
    out += "    let email = match email {
        Some(email) => email,
        None => console.ask(\"Email address\").required(true).await?,
    };
    let password = match password {
        Some(password) => password,
        None => console.password(\"Password\").required(true).await?,
    };

    // The email rule of the panel's forms, and the application's password rule, which the panel's
    // password reset and profile enforce.
    let input = Map::from_iter([
        (\"email\".to_owned(), Value::from(email.as_str())),
        (\"password\".to_owned(), Value::from(password.as_str())),
    ]);
    let rules = Rules::new()
        .field(\"email\", (Rule::required(), Rule::email(), Rule::unique(User::email)))
        .field(\"password\", [Rule::required(), Rule::password()]);
    match rules.validate(&input).await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for message in errors.errors().values().flatten() {
                console.error(message);
            }
            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    create!(User {
";
    if name {
        out += "        name: &name,\n";
    }
    out += "        email: &email,\n        password: &password,\n";
    if verified {
        out += "        email_verified_at: verified.then(laravel::now),\n";
    }
    out += "    })
    .await?;
    console.success(format!(\"Created {email}.\"));
    Ok(0)
}
";
    Ok(out)
}

/// The required columns of `user` that `make:halogen-user` leaves unset, which a `create!` can't
/// leave out.
fn unset_columns(user: &Model) -> Vec<&str> {
    user.fields
        .iter()
        .filter(|f| !f.nullable && !f.has_default && f.relation.is_none())
        .map(|f| f.name.as_str())
        .filter(|name| !MANAGED.contains(name) && !USER_COLUMNS.contains(name))
        .collect()
}

fn admin_policy(verified: bool) -> String {
    let (doc, method) = match verified {
        true => (
            "Lets users with a verified email address into the panel, in local development and in tests only.\n\
             /// Replace it with your own rule, such as an `is_admin` column.",
            "pub fn view_panel(user: &User) -> bool {\n        \
             matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n            \
             && user.email_verified_at.is_some()\n    }",
        ),
        false => (
            "Lets every user into the panel, in local development and in tests only. Replace it with your own\n\
             /// rule, such as an `is_admin` column.",
            "pub fn view_panel(_user: &User) -> bool {\n        \
             matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n    }",
        ),
    };
    format!(
        "use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// {doc}
#[policy]
impl AdminPolicy {{
    {method}
}}
"
    )
}

/// Declares `pub mod module;`, or `mod module;` unless `public`, in order among the file's top-level
/// modules, or `None` when it has none. A module under an attribute, such as `#[cfg(doctest)] mod
/// docs;` at the end of the file, keeps its place: the declaration goes among the plain ones.
pub(super) fn declare_module(source: &str, module: &str, public: bool) -> Option<String> {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let modules: Vec<usize> = (0..lines.len()).filter(|&i| module_name(&lines[i]).is_some()).collect();
    if modules.iter().any(|&i| module_name(&lines[i]) == Some(module)) {
        return Some(source.to_owned());
    }
    let plain: Vec<usize> = modules
        .into_iter()
        .filter(|&i| !(edit::attached_start(&lines, i)..i).any(|j| lines[j].trim_start().starts_with("#[")))
        .collect();
    let at = match plain
        .iter()
        .find(|&&i| module_name(&lines[i]).is_some_and(|name| name > module))
    {
        Some(&next) => edit::attached_start(&lines, next),
        None => plain.last()? + 1,
    };
    let visibility = if public { "pub " } else { "" };
    lines.insert(at, format!("{visibility}mod {module};"));
    Some(lines.join("\n") + "\n")
}

/// `name` in a top-level `mod name;` or `pub mod name;` line.
fn module_name(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub ").unwrap_or(line);
    line.strip_prefix("mod ")?.strip_suffix(';').map(str::trim)
}

/// Adds `providers.add(admin::panel());`, for the panel of the module `admin` or another, to the application's
/// `with_providers`, or a `with_providers` call to the end of the builder chain in `configure`, and imports
/// `crate::admin`.
pub(super) fn add_provider(source: &str, module: &str) -> Option<String> {
    if source.contains(&format!("{module}::panel()")) {
        return Some(source.to_owned());
    }
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();

    if let Some(at) = lines
        .iter()
        .position(|line| line.trim_start().starts_with(".with_providers(|"))
    {
        let line = lines[at].trim_end();
        let param = line.split('|').nth(1)?.trim();
        if !line.ends_with('{') || param.is_empty() || param.contains(['(', ':']) {
            return None;
        }
        let close = format!("{}}})", indent(line));
        let end = (at + 1..lines.len()).find(|&i| lines[i].trim_end().starts_with(&close))?;
        let add = format!("{}    {param}.add({module}::panel());", indent(line));
        lines.insert(end, add);
    } else {
        let start = lines.iter().position(|line| {
            let line = line.trim_start();
            line.strip_prefix("pub ").unwrap_or(line).starts_with("fn configure(")
        })?;
        let close = format!("{}}}", indent(&lines[start]));
        let end = (start + 1..lines.len()).find(|&i| lines[i].trim_end() == close)?;
        let chain = (start..end).find(|&i| lines[i].trim_start().starts_with("Application::configure()"))?;
        let last = (chain..end).rfind(|&i| !lines[i].trim().is_empty())?;
        if !lines[last].trim_end().ends_with(')') {
            return None;
        }
        let indent = indent(&lines[chain]) + "    ";
        let call = [
            format!("{indent}.with_providers(|providers| {{"),
            format!("{indent}    providers.add({module}::panel());"),
            format!("{indent}}})"),
        ];
        lines.splice(last + 1..last + 1, call);
    }

    add_import(&mut lines, &format!("use crate::{module};"))?;
    Some(lines.join("\n") + "\n")
}

/// What to paste into `src/app.rs` to register the panel of the module `module`, where [`add_provider`] can't.
pub(super) fn provider_snippet(module: &str) -> String {
    format!("use crate::{module};\n\n.with_providers(|providers| {{\n    providers.add({module}::panel());\n}})")
}

/// Adds `import` in order among the file's `use crate::` lines, or after its last `use`.
fn add_import(lines: &mut Vec<String>, import: &str) -> Option<()> {
    if lines.iter().any(|line| line == import) {
        return Some(());
    }
    let crate_uses: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("use crate::"))
        .collect();
    if let Some(&next) = crate_uses.iter().find(|&&i| lines[i].as_str() > import) {
        lines.insert(next, import.to_owned());
        return Some(());
    }
    let last = crate_uses
        .last()
        .or((0..lines.len()).rfind(|&i| lines[i].starts_with("use ")).as_ref())
        .copied()?;
    let end = (last..lines.len()).find(|&i| lines[i].contains(';'))?;
    if crate_uses.is_empty() {
        lines.splice(end + 1..end + 1, [String::new(), import.to_owned()]);
    } else {
        lines.insert(end + 1, import.to_owned());
    }
    Some(())
}

/// The skill as an agent reads it.
fn agent_skill() -> String {
    without_hidden_lines(SKILL_SOURCE)
}

/// `markdown` without the hidden lines of its Rust samples, which compile them as doctests and which
/// only `rustdoc` hides.
fn without_hidden_lines(markdown: &str) -> String {
    let mut sample = None;
    let mut skill = String::new();
    for line in markdown.lines() {
        match (sample, line.strip_prefix("```")) {
            (None, Some(info)) => sample = Some(info.split(',').next() == Some("rust")),
            (Some(_), Some(_)) => sample = None,
            (Some(true), None) if line.trim_start() == "#" || line.trim_start().starts_with("# ") => continue,
            _ => {}
        }
        skill += line;
        skill.push('\n');
    }
    skill
}

#[cfg(unix)]
fn executable(script: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(script, fs::Permissions::from_mode(0o755))
        .map_err(|error| format!("Can't make {} executable: {error}", script.display()))
}

#[cfg(not(unix))]
fn executable(_script: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::Renderer;
    use crate::renderer::fixture::Fixture;

    const APP_RS: &str = "use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
";

    const LIB_RS: &str = "mod app;
pub mod config;
mod console;
pub mod models;
pub mod routes;
#[path = \"../database/seeders/mod.rs\"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
";

    const USER_RS: &str = "#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
";

    /// A scratch project with the skeleton's layout.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-install-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            // The settings of this repository, which the demo's files that the installer writes follow.
            scratch.write("rustfmt.toml", "max_width = 120\n");
            scratch.write("src/app.rs", APP_RS);
            scratch.write("src/lib.rs", LIB_RS);
            scratch.write("src/models/user.rs", USER_RS);
            scratch.write(CONSOLE, "mod inspire;\n\nuse laravel::schedule::{self, Schedule};\n");
            scratch
        }

        fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }

        fn files(&self) -> Vec<(String, String)> {
            [PANEL, RESOURCES, POLICY, POLICIES, LIB, APP, CONSOLE, USER_COMMAND]
                .iter()
                .map(|file| (file.to_string(), self.read(file)))
                .collect()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn scaffolds_the_panel_and_runs_again_without_changes() {
        let project = Scratch::new("fresh");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), Options::default()).unwrap();
        let warnings: Vec<&Note> = notes.iter().filter(|note| !matches!(note, Note::Done(_))).collect();
        assert!(
            matches!(warnings[..], [Note::Warn(warning)] if warning.contains("Edit `view_panel` in src/policies/admin.rs")),
            "{notes:?}"
        );
        // The panel names the renderer that the provider registered.
        assert_eq!(project.read(PANEL), panel_stub(Fixture::PATH));
        assert!(
            project
                .read(PANEL)
                .contains(".renderer::<support::renderer::Fixture>()")
        );
        assert_eq!(project.read(RESOURCES), "");
        // The dashboard, which `make:halogen-widget` adds its widgets to.
        assert_eq!(
            project.read(DASHBOARD),
            super::super::stubs::builtin("dashboard.rs.stub")
        );
        assert_eq!(project.read(PANEL_TEST), PANEL_TEST_STUB);
        assert_eq!(
            project.read(CONSOLE),
            "mod inspire;\nmod make_halogen_user;\n\nuse laravel::schedule::{self, Schedule};\n"
        );
        let command = project.read(USER_COMMAND);
        assert!(command.contains("#[command(\"make:halogen-user\")]"), "{command}");
        assert!(
            command.contains(
                "        name: &name,\n        email: &email,\n        password: &password,\n        \
                 email_verified_at: verified.then(laravel::now),\n"
            ),
            "{command}"
        );
        assert!(
            project
                .read(POLICY)
                .contains("matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n            && user.email_verified_at.is_some()")
        );
        assert_eq!(project.read(POLICIES), "mod admin;\n\npub use admin::AdminPolicy;\n");
        assert_eq!(
            project.read(LIB),
            LIB_RS
                .replace("mod app;", "pub mod admin;\nmod app;")
                .replace("pub mod routes;", "pub mod policies;\npub mod routes;")
        );
        let app = project.read(APP);
        assert!(app.contains("use crate::admin;\nuse crate::http::middleware::"));
        assert!(app.contains(
            "            });
        })
        .with_providers(|providers| {
            providers.add(admin::panel());
        })
}
"
        ));

        let installed = project.files();
        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), Options::default()).unwrap();
        assert_eq!(project.files(), installed);
        assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
    }

    #[test]
    fn adds_the_panel_to_existing_providers_and_policies() {
        let project = Scratch::new("existing");
        project.write(
            APP,
            &APP_RS.replace(
                "        })\n}\n\npub fn create",
                "        })\n        .with_providers(|p| {\n            p.add(Other);\n        })\n}\n\npub fn create",
            ),
        );
        project.write(POLICIES, "mod post;\n\npub use post::PostPolicy;\n");
        project.write(
            "src/models/user.rs",
            "#[model]\npub struct User {\n    pub id: i64,\n}\n",
        );

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), Options::default()).unwrap();
        assert!(project.read(APP).contains(
            "        .with_providers(|p| {\n            p.add(Other);\n            p.add(admin::panel());\n        })\n"
        ));
        assert_eq!(
            project.read(POLICIES),
            "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n"
        );
        assert!(
            project
                .read(POLICY)
                .contains("pub fn view_panel(_user: &User) -> bool {\n        matches!(laravel::config().app.env, Environment::Local | Environment::Testing)\n")
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.contains("lets every user")))
        );
    }

    #[test]
    fn prints_what_it_cannot_add() {
        let project = Scratch::new("unknown");
        project.write(APP, "pub fn create() -> Application {\n    build()\n}\n");
        project.write(LIB, "");
        project.write(PANEL, "// mine\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), Options::default()).unwrap();
        assert_eq!(project.read(APP), "pub fn create() -> Application {\n    build()\n}\n");
        assert_eq!(project.read(LIB), "");
        assert_eq!(project.read(PANEL), "// mine\n");
        let snippets: Vec<&str> = notes
            .iter()
            .filter_map(|note| match note {
                Note::Snippet(_, code) => Some(code.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(snippets.len(), 4, "{notes:?}");
        assert!(snippets.contains(&panel_stub(Fixture::PATH).as_str()));
        assert!(snippets.contains(&"pub mod admin;"));
        assert!(snippets.contains(&"pub mod policies;"));
    }

    #[test]
    fn the_user_command_fills_what_the_user_model_has() {
        let user = |fields: &str| Model::parse(&format!("struct User {{ {fields} }}"), "User").unwrap();

        let bare = user_command(&user("id: i64, email: String, password: PasswordHash")).unwrap();
        assert!(!bare.contains("name") && !bare.contains("verified"), "{bare}");
        assert!(user_command(&user("id: i64, username: String, password: PasswordHash")).is_err());

        let staff = user(
            "id: i64, name: String, email: String, password: PasswordHash, role: Role, \
                          bio: Option<String>, #[default] locale: String, created_at: Timestamp",
        );
        assert_eq!(unset_columns(&staff), ["role"]);
    }

    #[test]
    fn a_user_command_that_cannot_compile_is_printed_instead() {
        let project = Scratch::new("user-command");
        project.write(
            USER_MODEL,
            &USER_RS.replace("    pub created_at", "    pub role: Role,\n    pub created_at"),
        );

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), Options::default()).unwrap();
        assert!(!project.0.join(USER_COMMAND).exists());
        assert!(
            notes.iter().any(|note| matches!(
                note,
                Note::Snippet(title, code) if title.contains("once it sets `role`") && code.contains("make:halogen-user")
            )),
            "{notes:?}"
        );
    }

    const NOTIFICATIONS: Options = Options {
        notifications: true,
        saved_views: false,
        activity_log: false,
        discussions: false,
        collaboration: false,
        ai: false,
        agents: false,
    };

    const SAVED_VIEWS: Options = Options {
        notifications: false,
        saved_views: true,
        activity_log: false,
        discussions: false,
        collaboration: false,
        ai: false,
        agents: false,
    };

    const ACTIVITY_LOG: Options = Options {
        notifications: false,
        saved_views: false,
        activity_log: true,
        discussions: false,
        collaboration: false,
        ai: false,
        agents: false,
    };

    const AGENTS: Options = Options {
        notifications: false,
        saved_views: false,
        activity_log: false,
        discussions: false,
        collaboration: false,
        ai: false,
        agents: true,
    };

    const COLLABORATION: Options = Options {
        notifications: false,
        saved_views: false,
        activity_log: false,
        discussions: false,
        collaboration: true,
        ai: false,
        agents: false,
    };

    const AI: Options = Options {
        notifications: false,
        saved_views: false,
        activity_log: false,
        discussions: false,
        collaboration: false,
        ai: true,
        agents: false,
    };

    fn migrations(project: &Scratch) -> Vec<String> {
        let mut files: Vec<String> = fs::read_dir(project.0.join(MIGRATIONS))
            .unwrap()
            .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        files
    }

    #[test]
    fn writes_the_notifications_model_and_migration_once() {
        let project = Scratch::new("notifications");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), NOTIFICATIONS).unwrap();
        let model = project.read(NOTIFICATION_MODEL);
        assert!(model.contains("#[halogen::database_notification(user = User)]\npub struct DatabaseNotification {"));
        assert!(model.contains("    pub user_id: i64,\n"));
        assert!(model.contains("use laravel::str::Ulid;\n"));
        assert_eq!(
            project.read(MODELS),
            "mod database_notification;\nmod user;\n\npub use database_notification::DatabaseNotification;\npub use user::User;\n"
        );
        let [migration] = &migrations(&project)[..] else {
            panic!("expected one migration");
        };
        assert!(
            migration.ends_with(NOTIFICATIONS_MIGRATION) && migration.len() == 47,
            "{migration}"
        );
        let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
        assert!(migration.contains("table.foreign_id(\"user_id\").constrained().cascade_on_delete();"));
        assert!(migration.contains("table.index([\"user_id\", \"created_at\", \"id\"]);"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".database_notifications::<DatabaseNotification>()")))
        );

        let installed = migrations(&project);
        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), NOTIFICATIONS).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(NOTIFICATION_MODEL), model);
        assert!(
            !notes
                .iter()
                .any(|note| matches!(note, Note::Done(done) if done.starts_with("Created"))),
            "{notes:?}"
        );
    }

    #[test]
    fn writes_the_saved_views_model_and_migration_once() {
        let project = Scratch::new("saved-views");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), SAVED_VIEWS).unwrap();
        let model = project.read(SAVED_VIEW_MODEL);
        assert!(model.contains("#[halogen::saved_view(user = User)]\npub struct SavedView {"));
        assert!(model.contains("    pub user_id: i64,\n"));
        assert!(model.contains("    pub state: Json<TableState>,\n"));
        assert_eq!(
            project.read(MODELS),
            "mod saved_view;\nmod user;\n\npub use saved_view::SavedView;\npub use user::User;\n"
        );
        let [migration] = &migrations(&project)[..] else {
            panic!("expected one migration");
        };
        assert!(migration.ends_with(SAVED_VIEWS_MIGRATION), "{migration}");
        let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
        assert!(migration.contains("table.foreign_id(\"user_id\").constrained().cascade_on_delete();"));
        assert!(migration.contains("table.json(\"state\");"));
        assert!(migration.contains("table.index([\"panel\", \"resource\", \"user_id\"]);"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".saved_views::<SavedView>()")))
        );

        let installed = migrations(&project);
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), SAVED_VIEWS).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(SAVED_VIEW_MODEL), model);
    }

    #[test]
    fn writes_the_access_tokens_model_and_migration_once() {
        let project = Scratch::new("access-tokens");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");
        project.write(USER_MODEL, "pub struct User {\n    pub id: Uuid,\n}\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AI).unwrap();
        let model = project.read(ACCESS_TOKEN_MODEL);
        assert!(model.contains("#[halogen::access_token(user = User)]\npub struct AccessToken {"));
        assert!(model.contains("    pub user_id: Uuid,\n"));
        assert!(model.contains("use laravel::str::{Ulid, Uuid};\n"));
        assert!(model.contains("    #[serde(skip)]\n    pub token_hash: String,\n"));
        assert!(model.contains("    pub scopes: Json<Grant>,\n"));
        let clients = project.read("src/models/oauth_client.rs");
        assert!(clients.contains("#[halogen::oauth_store(user = User)]\npub struct OAuthClient {"));
        assert!(clients.contains("    pub redirect_uris: Json<Vec<String>>,\n"));
        let tokens = project.read("src/models/oauth_token.rs");
        assert!(tokens.contains("    pub user_id: Uuid,\n"));
        assert!(tokens.contains("    #[serde(skip)]\n    pub refresh_token_hash: Option<String>,\n"));
        assert_eq!(
            project.read(MODELS),
            "mod access_token;\nmod oauth_authorization_code;\nmod oauth_client;\nmod oauth_consent;\nmod oauth_identity;\n\
             mod oauth_token;\nmod user;\n\npub use access_token::AccessToken;\n\
             pub use oauth_authorization_code::OAuthAuthorizationCode;\npub use oauth_client::OAuthClient;\n\
             pub use oauth_consent::OAuthConsent;\npub use oauth_identity::OAuthIdentity;\npub use oauth_token::OAuthToken;\n\
             pub use user::User;\n"
        );
        let [tokens_migration, oauth_migration] = &migrations(&project)[..] else {
            panic!("expected two migrations");
        };
        assert!(
            tokens_migration.ends_with(ACCESS_TOKENS_MIGRATION),
            "{tokens_migration}"
        );
        assert!(oauth_migration.ends_with(OAUTH_MIGRATION), "{oauth_migration}");
        let migration = project.read(&format!("{MIGRATIONS}/{tokens_migration}"));
        assert!(migration.contains("table.foreign_uuid(\"user_id\").constrained().cascade_on_delete();"));
        assert!(migration.contains("table.timestamp(\"expires_at\");"));
        assert!(migration.contains("table.index([\"token_hash\"]);"));
        assert!(migration.contains("table.index([\"user_id\", \"created_at\"]);"));
        let migration = project.read(&format!("{MIGRATIONS}/{oauth_migration}"));
        assert!(migration.contains(".create(\"halogen_oauth_consents\""));
        assert!(migration.contains("table.unique([\"user_id\", \"oauth_client_id\"]);"));
        assert!(migration.contains("table.string(\"refresh_token_hash\").length(64).nullable().unique();"));
        assert!(migration.contains("table.unique([\"issuer\", \"tenant\", \"subject\"]);"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".access_tokens::<AccessToken>()")))
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".oauth_store::<OAuthClient>()")))
        );

        let installed = migrations(&project);
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AI).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(ACCESS_TOKEN_MODEL), model);
        assert_eq!(project.read("src/models/oauth_client.rs"), clients);
    }

    #[test]
    fn writes_the_collaborative_drafts_model_and_migration_once() {
        let project = Scratch::new("collaboration");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), COLLABORATION).unwrap();
        let model = project.read(COLLABORATION_MODEL);
        assert!(model.contains("#[halogen::collaboration_draft]\npub struct CollaborationDraft {"));
        assert!(model.contains("    pub state: Vec<u8>,\n"));
        assert_eq!(
            project.read(MODELS),
            "mod collaboration_draft;\nmod user;\n\npub use collaboration_draft::CollaborationDraft;\npub use user::User;\n"
        );
        let [migration] = &migrations(&project)[..] else {
            panic!("expected one migration");
        };
        assert!(migration.ends_with(COLLABORATION_MIGRATION), "{migration}");
        let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
        assert!(migration.contains("table.binary(\"state\");"));
        assert!(migration.contains(".name(\"halogen_collaboration_drafts_record_field_unique\");"));
        assert!(notes.iter().any(
            |note| matches!(note, Note::Snippet(_, code) if code.contains(".collaboration_drafts::<CollaborationDraft>()"))
        ));

        let installed = migrations(&project);
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), COLLABORATION).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(COLLABORATION_MODEL), model);
    }

    #[test]
    fn writes_the_activity_log_model_and_migration_once() {
        let project = Scratch::new("activity-log");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), ACTIVITY_LOG).unwrap();
        let model = project.read(ACTIVITY_MODEL);
        assert!(model.contains("#[halogen::activity_log(user = User)]\npub struct ActivityEntry {"));
        assert!(model.contains("    pub user_id: Option<i64>,\n"));
        assert!(model.contains("    pub changes: Json<Vec<FieldChange>>,\n"));
        assert_eq!(
            project.read(MODELS),
            "mod activity_entry;\nmod user;\n\npub use activity_entry::ActivityEntry;\npub use user::User;\n"
        );
        let [migration] = &migrations(&project)[..] else {
            panic!("expected one migration");
        };
        assert!(migration.ends_with(ACTIVITY_MIGRATION), "{migration}");
        let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
        assert!(migration.contains("table.foreign_id(\"user_id\").nullable().constrained().null_on_delete();"));
        assert!(migration.contains("table.index([\"panel\", \"resource\", \"record_key\", \"created_at\"]);"));
        assert!(migration.contains("table.index([\"user_id\", \"created_at\"]);"));
        assert!(
            notes.iter().any(
                |note| matches!(note, Note::Snippet(_, code) if code.contains(".activity_log::<ActivityEntry>()"))
            )
        );

        let installed = migrations(&project);
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), ACTIVITY_LOG).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(ACTIVITY_MODEL), model);
    }

    #[test]
    fn writes_the_discussions_model_and_migration_once() {
        let project = Scratch::new("discussions");
        project.write(MODELS, "mod user;\n\npub use user::User;\n");
        let options = Options {
            discussions: true,
            ..Options::default()
        };

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), options).unwrap();
        let model = project.read(DISCUSSION_MODEL);
        assert!(model.contains("#[halogen::discussion(user = User)]\npub struct DiscussionMessage {"));
        assert!(model.contains("    pub user_id: Option<i64>,\n"));
        assert!(model.contains("    pub parent_id: Option<Ulid>,\n"));
        assert_eq!(
            project.read(MODELS),
            "mod discussion_message;\nmod user;\n\npub use discussion_message::DiscussionMessage;\npub use user::User;\n"
        );
        let [migration] = &migrations(&project)[..] else {
            panic!("expected one migration");
        };
        assert!(migration.ends_with(DISCUSSION_MIGRATION), "{migration}");
        let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
        assert!(migration.contains("table.foreign_id(\"user_id\").nullable().constrained().null_on_delete();"));
        assert!(migration.contains(".name(\"halogen_discussion_messages_context_index\");"));
        assert!(notes.iter().any(
            |note| matches!(note, Note::Snippet(_, code) if code.contains(".discussions::<DiscussionMessage>()"))
        ));

        let installed = migrations(&project);
        let options = Options {
            discussions: true,
            ..Options::default()
        };
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), options).unwrap();
        assert_eq!(migrations(&project), installed);
        assert_eq!(project.read(DISCUSSION_MODEL), model);
    }

    #[test]
    fn the_user_id_takes_the_users_key_type() {
        let user = |id: &str| format!("#[model]\npub struct User {{\n    pub id: {id},\n}}\n");
        for (id, ty, column) in [
            ("i64", "i64", "foreign_id"),
            ("i32", "i32", "foreign_id"),
            ("Uuid", "Uuid", "foreign_uuid"),
            ("laravel::str::Ulid", "Ulid", "foreign_ulid"),
            ("String", "String", "string"),
        ] {
            assert_eq!(UserKey::of(&user(id)), Ok(UserKey { ty, column }), "{id}");
        }
        let uuid = UserKey::of(&user("Uuid")).unwrap();
        assert!(notification_model(&uuid).contains("use laravel::str::{Ulid, Uuid};\n"));
        assert!(notification_model(&uuid).contains("    pub user_id: Uuid,\n"));
        assert!(notifications_migration(&uuid).contains("table.foreign_uuid(\"user_id\").constrained()"));
        assert!(saved_view_model(&uuid).contains("    pub user_id: Uuid,\n"));
        assert!(saved_views_migration(&uuid).contains("table.foreign_uuid(\"user_id\").constrained()"));
        assert!(activity_model(&uuid).contains("    pub user_id: Option<Uuid>,\n"));
        assert!(activity_migration(&uuid).contains("table.foreign_uuid(\"user_id\").nullable().constrained()"));

        let error = UserKey::of(&user("UserId")).unwrap_err();
        assert!(error.contains("Can't tell the column of `User::id`"), "{error}");
        assert!(UserKey::of("pub struct Team {}").is_err());
    }

    #[test]
    fn writes_the_agent_skill_once_and_keeps_an_edited_one() {
        let project = Scratch::new("agents");

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();
        let skill = project.read(SKILL);
        assert!(skill.starts_with("---\nname: halogen\ndescription: "), "{skill}");
        assert!(skill.contains("#[halogen::resource(\n"), "{skill}");
        assert!(
            !skill.contains("app::models::*") && !skill.contains("compiled_test!"),
            "{skill}"
        );
        assert_eq!(project.read(DOCS_PATH), DOCS_PATH_SCRIPT);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(project.0.join(DOCS_PATH)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o755);
        }
        for file in [SKILL, DOCS_PATH] {
            assert!(
                notes
                    .iter()
                    .any(|note| matches!(note, Note::Done(done) if done.starts_with(&format!("Created {file},")))),
                "{notes:?}"
            );
        }

        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();
        assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
        assert_eq!(project.read(SKILL), skill);

        let edited = format!("{skill}\n## Our conventions\n\nPosts are articles.\n");
        project.write(SKILL, &edited);
        let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();
        assert_eq!(project.read(SKILL), edited);
        assert!(
            matches!(&notes[..], [Note::Warn(warning), _] if warning.starts_with(&format!("Left {SKILL} as it is"))),
            "{notes:?}"
        );
    }

    #[test]
    fn the_installed_skill_leaves_out_the_hidden_lines_of_its_rust_samples() {
        let markdown = "# Halogen\n\n```sh\n# a comment\nls\n```\n\n```rust\n# fn main() {}\n#\n#[derive(Debug)]\n\
                        struct Post;\n    # let hidden = 1;\n```\n\n```rust,no_run\n# hidden\nshown();\n```\n";
        assert_eq!(
            without_hidden_lines(markdown),
            "# Halogen\n\n```sh\n# a comment\nls\n```\n\n```rust\n#[derive(Debug)]\nstruct Post;\n```\n\n\
             ```rust,no_run\nshown();\n```\n"
        );
    }

    /// The installed `docs-path.sh` finds the docs of the halogen that a host depends on, here by path.
    #[cfg(unix)]
    #[test]
    fn the_docs_path_script_finds_the_docs_of_the_resolved_halogen() {
        let project = Scratch::new("docs-path");
        let halogen = env!("CARGO_MANIFEST_DIR");
        project.write(
            "Cargo.toml",
            &format!(
                "[package]\nname = \"host\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n\
                 halogen = {{ path = {halogen:?} }}\n\n[workspace]\n"
            ),
        );
        scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();

        let output = std::process::Command::new(project.0.join(DOCS_PATH))
            .current_dir(&project.0)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim_end(),
            Path::new(halogen).join("docs").display().to_string()
        );
    }
}
