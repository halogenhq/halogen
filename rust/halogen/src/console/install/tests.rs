//! The tests of `halogen:install` in a scratch project.

use std::fs;
use std::path::PathBuf;

use super::tables::{
    UserKey, activity_migration, activity_model, notification_model, notifications_migration, saved_view_model,
    saved_views_migration,
};
use super::user::{unset_columns, user_command};
use super::*;
use crate::Renderer;
use crate::renderer::fixture::Fixture;

const APP_RS: &str = "use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::http::routes;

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

const CARGO_TOML: &str = "[package]
name = \"app\"

[dependencies]
halogen = \"0.3\"
laravel-rust = \"0.3\"

[dev-dependencies]
tokio = \"1\"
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
        scratch.write(MANIFEST, CARGO_TOML);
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
        [
            PANEL,
            RESOURCES,
            POLICY,
            POLICIES,
            LIB,
            APP,
            CONSOLE,
            USER_COMMAND,
            MANIFEST,
        ]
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
        project.read(MANIFEST),
        CARGO_TOML.replace(
            "[dev-dependencies]\n",
            "[dev-dependencies]\nhalogen = { version = \"0.3\", features = [\"contract-checks\"] }\n"
        )
    );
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
    project.write(
        MANIFEST,
        "[dependencies]\nhalogen = { git = \"https://example.com/halogen\", features = [\"search\"] }\n",
    );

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
    assert_eq!(snippets.len(), 5, "{notes:?}");
    assert!(snippets.contains(&"cargo add --dev halogen --features contract-checks"));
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
    imports: false,
    ai: false,
    agents: false,
};

const SAVED_VIEWS: Options = Options {
    notifications: false,
    saved_views: true,
    activity_log: false,
    discussions: false,
    collaboration: false,
    imports: false,
    ai: false,
    agents: false,
};

const ACTIVITY_LOG: Options = Options {
    notifications: false,
    saved_views: false,
    activity_log: true,
    discussions: false,
    collaboration: false,
    imports: false,
    ai: false,
    agents: false,
};

const AGENTS: Options = Options {
    notifications: false,
    saved_views: false,
    activity_log: false,
    discussions: false,
    collaboration: false,
    imports: false,
    ai: false,
    agents: true,
};

const COLLABORATION: Options = Options {
    notifications: false,
    saved_views: false,
    activity_log: false,
    discussions: false,
    collaboration: true,
    imports: false,
    ai: false,
    agents: false,
};

const IMPORTS: Options = Options {
    notifications: false,
    saved_views: false,
    activity_log: false,
    discussions: false,
    collaboration: false,
    imports: true,
    ai: false,
    agents: false,
};

const AI: Options = Options {
    notifications: false,
    saved_views: false,
    activity_log: false,
    discussions: false,
    collaboration: false,
    imports: false,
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
    assert!(model.contains("#[derive(halogen::DatabaseNotificationStore)]\n#[database_notification(user = User)]\npub struct DatabaseNotification {"));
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
    assert!(model.contains("#[derive(halogen::SavedViewStore)]\n#[saved_view(user = User)]\npub struct SavedView {"));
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
    assert!(
        model.contains("#[derive(halogen::AccessTokenStore)]\n#[access_token(user = User)]\npub struct AccessToken {")
    );
    assert!(model.contains("    pub user_id: Uuid,\n"));
    assert!(model.contains("use laravel::str::{Ulid, Uuid};\n"));
    assert!(model.contains("    #[serde(skip)]\n    pub token_hash: String,\n"));
    assert!(model.contains("    pub scopes: Json<Grant>,\n"));
    let clients = project.read("src/models/oauth_client.rs");
    assert!(clients.contains("#[derive(halogen::OauthStore)]\n#[oauth(user = User)]\npub struct OauthClient {"));
    assert!(clients.contains("    pub redirect_uris: Json<Vec<String>>,\n"));
    let tokens = project.read("src/models/oauth_token.rs");
    assert!(tokens.contains("    pub user_id: Uuid,\n"));
    assert!(tokens.contains("    #[serde(skip)]\n    pub refresh_token_hash: Option<String>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod access_token;\nmod oauth_authorization_code;\nmod oauth_client;\nmod oauth_consent;\nmod oauth_identity;\n\
             mod oauth_token;\nmod user;\n\npub use access_token::AccessToken;\n\
             pub use oauth_authorization_code::OauthAuthorizationCode;\npub use oauth_client::OauthClient;\n\
             pub use oauth_consent::OauthConsent;\npub use oauth_identity::OauthIdentity;\npub use oauth_token::OauthToken;\n\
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
            .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".oauth::<OauthClient>()")))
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
    assert!(model.contains("#[derive(halogen::CollaborationDraftStore)]\npub struct CollaborationDraft {"));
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
    assert!(migration.contains("MODIFY state longblob NOT NULL"));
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
fn writes_the_import_tables_migrations_once() {
    let project = Scratch::new("imports");
    let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), IMPORTS).unwrap();
    let written = migrations(&project);
    assert_eq!(written.len(), 2, "{written:?}");
    let named = |suffix: &str| {
        written
            .iter()
            .find(|file| file.ends_with(suffix))
            .unwrap_or_else(|| panic!("no migration ends with {suffix}: {written:?}"))
    };
    let (workflow, rows) = (named(WORKFLOW_MIGRATION), named(IMPORTED_ROWS_MIGRATION));
    assert_eq!(
        project.read(&format!("{MIGRATIONS}/{workflow}")),
        "laravel::workflow::tables!();\n"
    );
    let rows = project.read(&format!("{MIGRATIONS}/{rows}"));
    assert!(rows.contains(".create(\"imported_rows\""), "{rows}");
    assert!(rows.contains("table.string(\"import_id\").length(26);"), "{rows}");
    assert!(rows.contains("table.big_integer(\"line\");"), "{rows}");
    assert!(rows.contains("table.primary([\"import_id\", \"line\"]);"), "{rows}");
    let warned = |text: &str| {
        notes
            .iter()
            .any(|note| matches!(note, Note::Warn(message) if message.contains(text)))
    };
    assert!(warned("queue::tables!()"), "the job batches need their tables");
    assert!(warned("--notifications"), "an import notifies its user");

    let installed = migrations(&project);
    scaffold(&project.0, &PanelRenderer::of::<Fixture>(), IMPORTS).unwrap();
    assert_eq!(migrations(&project), installed);
}

#[test]
fn the_workflow_tables_are_left_to_a_migration_that_declares_them() {
    let project = Scratch::new("imports-workflow");
    project.write(
        &format!("{MIGRATIONS}/0001_01_01_000002_create_jobs_table.rs"),
        "laravel::queue::tables!();\n",
    );
    project.write(
        &format!("{MIGRATIONS}/0001_01_01_000003_create_durable_tables.rs"),
        "laravel::workflow::tables!();\n",
    );
    let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), IMPORTS).unwrap();
    let written: Vec<String> = migrations(&project)
        .into_iter()
        .filter(|file| !file.starts_with("0001_01_01"))
        .collect();
    let [rows] = &written[..] else {
        panic!("expected the imported rows' migration alone: {written:?}");
    };
    assert!(rows.ends_with(IMPORTED_ROWS_MIGRATION), "{rows}");
    assert!(
        !notes
            .iter()
            .any(|note| matches!(note, Note::Warn(message) if message.contains("queue::tables!()"))),
        "a queue migration declares the batches' tables"
    );
}

#[test]
fn writes_the_activity_log_model_and_migration_once() {
    let project = Scratch::new("activity-log");
    project.write(MODELS, "mod user;\n\npub use user::User;\n");

    let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), ACTIVITY_LOG).unwrap();
    let model = project.read(ACTIVITY_MODEL);
    assert!(
        model
            .contains("#[derive(halogen::ActivityLogStore)]\n#[activity_log(user = User)]\npub struct ActivityEntry {")
    );
    assert!(model.contains("    pub user_id: Option<i64>,\n"));
    assert!(model.contains("    pub origin: Option<Json<Origin>>,\n    pub changes: Json<Vec<FieldChange>>,\n"));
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
        notes
            .iter()
            .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".activity_log::<ActivityEntry>()")))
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
    assert!(
        model.contains(
            "#[derive(halogen::DiscussionStore)]\n#[discussion(user = User)]\npub struct DiscussionMessage {"
        )
    );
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
    assert!(
        notes
            .iter()
            .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(".discussions::<DiscussionMessage>()")))
    );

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
    assert!(
        skill.contains("https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt"),
        "{skill}"
    );
    assert!(
        skill.contains("https://halogenhq.dev/llms.mdx/rust/docs/0.x/forms/text-input.md"),
        "{skill}"
    );
    assert_eq!(skill, SKILL_SOURCE);
    assert!(
        notes
            .iter()
            .any(|note| matches!(note, Note::Done(done) if done.starts_with(&format!("Created {SKILL},")))),
        "{notes:?}"
    );

    let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();
    assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
    assert_eq!(project.read(SKILL), skill);

    let edited = format!("{skill}\n## Our conventions\n\nPosts are articles.\n");
    project.write(SKILL, &edited);
    let notes = scaffold(&project.0, &PanelRenderer::of::<Fixture>(), AGENTS).unwrap();
    assert_eq!(project.read(SKILL), edited);
    assert!(
        matches!(&notes[..], [Note::Warn(warning)] if warning.starts_with(&format!("Left {SKILL} as it is"))),
        "{notes:?}"
    );
}

#[test]
fn the_dev_dependency_keeps_the_source_of_halogen() {
    use super::steps::dev_dependency_with_contract_checks as dev;

    assert_eq!(
        dev("[dependencies]\nhalogen = { path = \"../halogen\" }\n").as_deref(),
        Some(
            "[dependencies]\nhalogen = { path = \"../halogen\" }\n\n[dev-dependencies]\n\
             halogen = { path = \"../halogen\", features = [\"contract-checks\"] }\n"
        )
    );
    assert_eq!(
        dev("[dependencies]\nhalogen = { version = \"0.3\", features = [\"search\"] }\n"),
        None
    );
    assert_eq!(dev("[dependencies]\nhalogen.workspace = true\n"), None);
    // A line this doesn't fully read goes to `cargo add`, which keeps the manifest valid.
    assert_eq!(dev("[dependencies]\nhalogen = \"0.3\" # panel\n"), None);
    assert_eq!(dev("[dependencies]\nhalogen = { version = \"0.3\", }\n"), None);
    assert_eq!(dev("[dependencies]\nhalogen = { version = \"0.3\" } # panel\n"), None);
    assert_eq!(dev("[dependencies]\nhalogen = {}\n"), None);
    assert_eq!(dev("[dev-dependencies]\nhalogen = \"0.3\"\n"), None);
    assert_eq!(
        dev("[package]\nname = \"forge\"\n[dependencies]\nhalogen = \"0.3\"\n[dev-dependencies]\nhalogen = \"0.3\"\n"),
        None
    );
    assert_eq!(
        dev("[dependencies]\nhalogen = \"0.3\"\n\n[dev-dependencies.halogen]\nversion = \"0.3\"\n"),
        None
    );
    assert_eq!(
        dev("[dependencies]\nhalogen = \"0.3\"\n\n[dev-dependencies] # test only\nserde_json = \"1\"").as_deref(),
        Some(
            "[dependencies]\nhalogen = \"0.3\"\n\n[dev-dependencies] # test only\n\
             halogen = { version = \"0.3\", features = [\"contract-checks\"] }\nserde_json = \"1\""
        )
    );
}
