//! The steps of `halogen:install`, each of which writes its file once and leaves an edited one
//! alone.

use std::fs;

use laravel::time::Timestamp;

use super::features::{Feature, IMPORTED_ROWS, Migration, UserKey, WORKFLOWS};
use super::user::{unset_columns, user_command};
use super::{
    CONSOLE, MIGRATIONS, MODELS, PANEL, POLICIES, POLICY, RESOURCES, SKILL, SKILL_SOURCE, UPGRADE_SKILL,
    UPGRADE_SKILL_SOURCE, USER_COMMAND, USER_MODEL,
};
use crate::console::edit;
use crate::console::model::{Crate, Model};
use crate::console::project::{Edit, Note, PanelModule, Project};
use crate::renderer::PanelRenderer;

impl Project<'_> {
    /// Whether `User` keeps when its email address was verified, which the panel's policy asks for.
    pub(super) fn has_verified_users(&self) -> bool {
        self.read(USER_MODEL)
            .and_then(|source| Model::parse(&source, "User"))
            .is_ok_and(|user| user.fields.iter().any(|field| field.name == "email_verified_at"))
    }

    /// Writes `src/policies/admin.rs`, which lets in users whose email address is verified when
    /// `verified` says that they have one, and exports `AdminPolicy` from `crate::policies`.
    pub(super) fn admin_policy(&self, verified: bool, notes: &mut Vec<Note>) -> Result<(), String> {
        let (stub, who) = if verified {
            ("policy.admin.verified.rs.stub", "users with a verified email address")
        } else {
            ("policy.admin.rs.stub", "every user")
        };
        let code = self.render(stub, &[]);
        if !self.exists(POLICY) {
            self.write(POLICY, &code)?;
            notes.push(Note::Warn(format!(
                "Created {POLICY}, which lets {who} into the panel only when APP_ENV is local or testing. Edit \
                 `view_panel` in {POLICY} to choose who may use the panel elsewhere."
            )));
        } else if !edit::declares_struct(&self.read(POLICY)?, "AdminPolicy") {
            notes.push(Note::Snippet(format!("Add `AdminPolicy` to {POLICY}"), code));
        }
        if self.export(POLICIES, "admin", &["AdminPolicy"], notes)? == Edit::Written {
            notes.push(Note::Done(format!("Exported `AdminPolicy` from {POLICIES}.")));
        }
        Ok(())
    }

    /// Writes `src/admin/mod.rs`, the panel drawn by `renderer`, with an empty `resources` module.
    pub(super) fn panel(&self, renderer: &PanelRenderer, notes: &mut Vec<Note>) -> Result<(), String> {
        let panel = self.render("panel.admin.rs.stub", &[("renderer", renderer.path)]);
        if !self.exists(PANEL) {
            self.write(PANEL, &panel)?;
            notes.push(Note::Done(format!("Created the panel in {PANEL}.")));
        } else if !self.read(PANEL)?.contains("fn panel(") {
            notes.push(Note::Snippet(format!("Add the panel to {PANEL}"), panel));
        }
        if !self.exists(RESOURCES) {
            self.write(RESOURCES, "")?;
            notes.push(Note::Done(format!("Created {RESOURCES}.")));
        }
        Ok(())
    }

    /// Writes `tests/admin/panel_boots.rs`, which runs the checks of the panel's boot in a test.
    pub(super) fn panel_test(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        let test = self.test_file(&PanelModule::of(None), "panel_boots");
        // Halogen 0.9 and before wrote it directly in `tests/`.
        if self.exists(&test) || self.exists("tests/panel_boots.rs") {
            return Ok(());
        }
        self.write(&test, &self.render("panel.test.rs.stub", &[]))?;
        notes.push(Note::Done(format!(
            "Created {test}, whose `panel_boots` test fails on what would stop the panel from booting."
        )));
        self.declare_test(&test, notes)
    }

    /// Writes the models and the migration of `feature`'s tables, whose `user_id` is a `key`, exports
    /// the models from `crate::models`, and says how the panel turns the feature on.
    pub(super) fn feature(&self, feature: &Feature, key: &UserKey, notes: &mut Vec<Note>) -> Result<(), String> {
        let mut exported = Vec::new();
        for model in feature.models {
            let file = format!("src/models/{}.rs", model.module);
            if !self.exists(&file) {
                self.write(&file, &self.render(model.stub, &key.values()))?;
                notes.push(Note::Done(format!("Created {file}.")));
            }
            if self.export(MODELS, model.module, &[model.name], notes)? == Edit::Written {
                exported.push(format!("`{}`", model.name));
            }
        }
        if !exported.is_empty() {
            notes.push(Note::Done(format!("Exported {} from {MODELS}.", exported.join(", "))));
        }
        self.migration(&feature.migration, &key.values(), notes)?;
        if !self.read(PANEL).unwrap_or_default().contains(feature.call) {
            notes.push(Note::Snippet(feature.title.to_owned(), feature.code.to_owned()));
        }
        Ok(())
    }

    /// Writes the migrations of the imports' tables: the workflow tables that run them, unless a
    /// migration already declares them with `workflow::tables!`, and the `imported_rows` table. Says
    /// what else an import needs: the job batch tables, which a queue migration declares with
    /// `queue::tables!`, and the panel's database notifications.
    pub(super) fn imports(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        if !self.migrations_contain("workflow::tables!") {
            self.migration(&WORKFLOWS, &[], notes)?;
        }
        self.migration(&IMPORTED_ROWS, &[], notes)?;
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
        fs::read_dir(self.path(MIGRATIONS)).is_ok_and(|files| {
            files
                .flatten()
                .any(|file| fs::read_to_string(file.path()).is_ok_and(|source| source.contains(text)))
        })
    }

    /// Writes `migration` with its template's `values`, unless the application has one of its name.
    fn migration(&self, migration: &Migration, values: &[(&str, &str)], notes: &mut Vec<Note>) -> Result<(), String> {
        let suffix = migration.suffix;
        let migrated = fs::read_dir(self.path(MIGRATIONS)).is_ok_and(|files| {
            files
                .flatten()
                .any(|file| file.file_name().to_string_lossy().ends_with(suffix))
        });
        if !migrated {
            let prefix = Timestamp::now().strftime("%Y_%m_%d_%H%M%S");
            let file = format!("{MIGRATIONS}/{prefix}{suffix}");
            self.write(&file, &self.render(migration.stub, values))?;
            notes.push(Note::Done(format!(
                "Created {file}. Run `migrate` to create the table."
            )));
        }
        Ok(())
    }

    /// Writes the agent skills, preserving any application edits.
    pub(super) fn agents(&self, notes: &mut Vec<Note>) -> Result<(), String> {
        for (skill, source, purpose) in [
            (SKILL, SKILL_SOURCE, "points coding agents at Halogen's documentation"),
            (UPGRADE_SKILL, UPGRADE_SKILL_SOURCE, "upgrades Halogen"),
        ] {
            if !self.exists(skill) {
                self.write(skill, source)?;
                notes.push(Note::Done(format!("Created {skill}, the skill that {purpose}.")));
            } else if self.read(skill)? != source {
                notes.push(Note::Warn(format!(
                    "Left {skill} as it is, which differs from this Halogen's. Delete it and run `halogen:install \
                     --agents` again to replace it."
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
        let Some(Ok(user)) = user.map(|source| Model::parse(source, "User")) else {
            notes.push(Note::Warn(format!(
                "Can't read `User` in {USER_MODEL}, so there's no `make:halogen-user` command."
            )));
            return Ok(());
        };
        let krate = Crate::read(self.base);
        let code = match user_command(self, &user, &krate) {
            Ok(code) => code,
            Err(reason) => {
                notes.push(Note::Warn(format!("There's no `make:halogen-user` command: {reason}")));
                return Ok(());
            }
        };
        let unset: Vec<String> = unset_columns(&user, &krate)
            .into_iter()
            .map(|column| format!("`{column}`"))
            .collect();
        if !unset.is_empty() {
            notes.push(Note::Snippet(
                format!(
                    "Add `make:halogen-user` as {USER_COMMAND} once it sets {}, which `User` requires, and declare \
                     `mod make_halogen_user;` in {CONSOLE}",
                    unset.join(", ")
                ),
                code,
            ));
            return Ok(());
        }
        let declared = self.edit(CONSOLE, |source| {
            edit::declare_module(source, "make_halogen_user", false)
        })?;
        if declared == Edit::Unplaced {
            notes.push(Note::Snippet(
                format!("Add `make:halogen-user` as {USER_COMMAND}, and declare `mod make_halogen_user;` in {CONSOLE}"),
                code,
            ));
            return Ok(());
        }
        self.write(USER_COMMAND, &code)?;
        notes.push(Note::Done(format!(
            "Created {USER_COMMAND}: `make:halogen-user` creates a user who logs in to the panel."
        )));
        Ok(())
    }
}
