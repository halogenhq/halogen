//! The steps of `halogen:install`, each of which writes its file once and leaves an edited one
//! alone: the panel, its policy, dashboard and boot test, the optional features' models and
//! migrations, the agent skill, the user command and the panel's registration.

use std::fs;

use laravel::time::Timestamp;

use super::MANIFEST;
use super::source::{add_provider, declare_module, provider_snippet};
use super::tables::{
    COLLABORATION_MIGRATION_STUB, COLLABORATION_MODEL_STUB, IMPORTED_ROWS_MIGRATION_STUB, UserKey,
    WORKFLOW_MIGRATION_STUB, access_token_model, access_tokens_migration, activity_migration, activity_model,
    discussion_migration, discussion_model, notification_model, notifications_migration, oauth_migration, oauth_models,
    saved_view_model, saved_views_migration,
};
use super::user::{admin_policy, unset_columns, user_command};
use super::{
    ACCESS_TOKEN_MODEL, ACCESS_TOKENS_MIGRATION, ACTIVITY_MIGRATION, ACTIVITY_MODEL, APP, COLLABORATION_MIGRATION,
    COLLABORATION_MODEL, CONSOLE, DASHBOARD, DISCUSSION_MIGRATION, DISCUSSION_MODEL, IMPORTED_ROWS_MIGRATION, LIB,
    MIGRATIONS, MODELS, NOTIFICATION_MODEL, NOTIFICATIONS_MIGRATION, OAUTH_MIGRATION, PANEL, PANEL_TEST,
    PANEL_TEST_STUB, POLICIES, POLICY, RESOURCES, SAVED_VIEW_MODEL, SAVED_VIEWS_MIGRATION, SKILL, SKILL_SOURCE,
    USER_COMMAND, USER_MODEL, WORKFLOW_MIGRATION, panel_stub,
};
use crate::console::edit;
use crate::console::model::Model;
use crate::console::project::{Note, Project};
use crate::renderer::PanelRenderer;

impl Project<'_> {
    /// Enables halogen's `contract-checks` in the application's dev-dependencies, so that its feature
    /// tests validate every page, flash and JSON response against Halogen's contract.
    pub(super) fn contract_checks(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let manifest = self.read(MANIFEST).unwrap_or_default();
        if manifest.contains("contract-checks") {
            return Ok(());
        }
        match dev_dependency_with_contract_checks(&manifest) {
            Some(edited) => {
                self.write(MANIFEST, &edited)?;
                notes.push(Note::Done(format!(
                    "Enabled halogen's `contract-checks` in the dev-dependencies of {MANIFEST}, so that the feature \
                     tests check every page against Halogen's contract."
                )));
            }
            None => notes.push(Note::Snippet(
                "Check every page of the feature tests against Halogen's contract".to_owned(),
                "cargo add --dev halogen --features contract-checks".to_owned(),
            )),
        }
        Ok(())
    }

    /// Writes `src/policies/admin.rs` and exports `AdminPolicy` from `crate::policies`.
    pub(super) fn admin_policy(&self, verified: bool, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn panel(&self, renderer: &PanelRenderer, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn panel_test(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        if !self.exists(PANEL_TEST) {
            self.write(PANEL_TEST, PANEL_TEST_STUB)?;
            notes.push(Note::Done(format!(
                "Created {PANEL_TEST}, whose `panel_boots` test fails on what would stop the panel from booting."
            )));
        }
        Ok(())
    }

    /// Declares `pub mod admin;` and `pub mod policies;` in `src/lib.rs`.
    pub(super) fn declare_modules(&self, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn notifications(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn saved_views(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn collaboration(&self, notes: &mut Vec<Note>) -> Result<(), String> {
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

    /// Writes the migrations of the imports' tables: the workflow tables that run them, unless a
    /// migration already declares them with `workflow::tables!`, and the `imported_rows` table. Says
    /// what else an import needs: the job batch tables, which a queue migration declares with
    /// `queue::tables!`, and the panel's database notifications.
    pub(super) fn imports(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        if !self.migrations_contain("workflow::tables!") {
            self.migration(WORKFLOW_MIGRATION, WORKFLOW_MIGRATION_STUB, notes)?;
        }
        self.migration(IMPORTED_ROWS_MIGRATION, IMPORTED_ROWS_MIGRATION_STUB, notes)?;
        if !self.migrations_contain("queue::tables!") {
            notes.push(Note::Warn(
                "An import's jobs run in queue batches, whose tables `laravel::queue::tables!()` declares in a \
                 migration: add one, then run `migrate`."
                    .to_owned(),
            ));
        }
        if !self
            .read(PANEL)
            .unwrap_or_default()
            .contains(".database_notifications::<")
        {
            notes.push(Note::Warn(format!(
                "An import tells its user how it went in a database notification: run `halogen:install \
                 --notifications` and add `database_notifications` to the panel in {PANEL}."
            )));
        }
        Ok(())
    }

    /// Whether a file of the project's migrations contains `text`.
    fn migrations_contain(&self, text: &str) -> bool {
        fs::read_dir(self.base.join(MIGRATIONS)).is_ok_and(|files| {
            files
                .flatten()
                .any(|file| fs::read_to_string(file.path()).is_ok_and(|source| source.contains(text)))
        })
    }

    /// Writes the model of the panel's activity log and the migration of its table, and exports the
    /// model from `crate::models`.
    pub(super) fn activity_log(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn discussions(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn access_tokens(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn oauth(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
                "use crate::models::{AccessToken, OauthClient};\nuse halogen::ai::Mcp;\n\n\
                 Panel::new(AdminPolicy::view_panel)\n    .mcp(Mcp::new().oauth())\n    \
                 .access_tokens::<AccessToken>()\n    .oauth_store::<OauthClient>()"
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

    /// Writes the agent skill, preserving any application edits.
    pub(super) fn agents(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        match self.read(SKILL) {
            Ok(existing) if existing == SKILL_SOURCE => {}
            Ok(_) => notes.push(Note::Warn(format!(
                "Left {SKILL} as it is, which differs from this Halogen's. Delete it and run `halogen:install \
                 --agents` again to replace it."
            ))),
            Err(_) => {
                self.write(SKILL, SKILL_SOURCE)?;
                notes.push(Note::Done(format!(
                    "Created {SKILL}, the skill that points coding agents at Halogen's documentation."
                )));
            }
        }
        Ok(())
    }

    /// Writes `src/console/make_halogen_user.rs`, the application's own `make:halogen-user`, which
    /// creates a `User` through the application's own model, from its columns. A `User` with a
    /// required column that the command can't fill gets the code to finish instead.
    pub(super) fn user_command(&self, user: Option<&str>, notes: &mut Vec<Note>) -> Result<(), String> {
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
    pub(super) fn register_panel(&self, notes: &mut Vec<Note>) -> Result<(), String> {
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

/// `manifest` with halogen in its `[dev-dependencies]`, from the same source as in its
/// `[dependencies]` and with the `contract-checks` feature, or none when its halogen isn't one line
/// that this reads (a version, or an inline table without features, with no comment or trailing comma) or when its dev-dependencies
/// already name halogen, whose declaration `cargo add --dev` merges the feature into instead.
pub(super) fn dev_dependency_with_contract_checks(manifest: &str) -> Option<String> {
    let mut table = "";
    let mut spec = None;
    let mut dev_table_end = None;
    let mut end = 0;
    for raw in manifest.split_inclusive('\n') {
        end += raw.len();
        let line = raw.trim();
        if line.starts_with('[') {
            table = line.split('#').next().unwrap_or_default().trim();
            match table {
                "[dev-dependencies]" => dev_table_end = Some(end),
                "[dev-dependencies.halogen]" => return None,
                _ => {}
            }
        } else if let Some((name, value)) = line.split_once('=')
            && let name = name.trim()
            && (name == "halogen" || name.starts_with("halogen."))
        {
            match table {
                "[dependencies]" if name == "halogen" => spec = Some(value.trim()),
                "[dev-dependencies]" => return None,
                _ => {}
            }
        }
    }
    let spec = spec?;
    // Anything past a plain line, such as a comment, a trailing comma or a nested table, goes to `cargo add`.
    if spec.contains('#') {
        return None;
    }
    let dev = match spec.strip_prefix('{').and_then(|spec| spec.strip_suffix('}')) {
        Some(table) if table.contains(['{', '}', '[']) || table.contains("features") => return None,
        Some(table) if table.trim().is_empty() || table.trim().ends_with(',') => return None,
        Some(table) => format!("{{ {}, features = [\"contract-checks\"] }}", table.trim()),
        None if spec.len() > 1 && spec.starts_with('"') && spec.ends_with('"') && spec.matches('"').count() == 2 => {
            format!("{{ version = {spec}, features = [\"contract-checks\"] }}")
        }
        None => return None,
    };
    let line = format!("halogen = {dev}\n");
    let mut edited = String::with_capacity(manifest.len() + line.len() + 20);
    match dev_table_end {
        Some(after) => {
            edited.push_str(&manifest[..after]);
            if !edited.ends_with('\n') {
                edited.push('\n');
            }
            edited.push_str(&line);
            edited.push_str(&manifest[after..]);
        }
        None => {
            edited.push_str(manifest.trim_end());
            edited.push_str("\n\n[dev-dependencies]\n");
            edited.push_str(&line);
        }
    }
    Some(edited)
}
