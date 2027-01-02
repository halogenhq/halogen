//! The tests of `halogen:install` in a scratch project.

use super::user::{unset_columns, user_command};
use super::*;
use crate::Renderer;
use crate::console::make_component::without_layout;
use crate::console::model::{Crate, Model};
use crate::console::scratch::Scratch;
use crate::renderer::fixture::Fixture;

const MANIFEST: &str = "Cargo.toml";
const LIB: &str = "src/lib.rs";
const APP: &str = "src/app.rs";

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

/// A project with the skeleton's layout.
fn skeleton() -> Scratch {
    Scratch::new(&[
        ("rustfmt.toml", "max_width = 120\n"),
        (MANIFEST, CARGO_TOML),
        (APP, APP_RS),
        (LIB, LIB_RS),
        (USER_MODEL, USER_RS),
        (MODELS, "mod user;\n\npub use user::User;\n"),
        (CONSOLE, "mod inspire;\n\nuse laravel::schedule::{self, Schedule};\n"),
    ])
}

fn install(project: &Scratch, options: Options) -> Vec<Note> {
    scaffold(&project.0, &PanelRenderer::of::<Fixture>(), options).unwrap()
}

/// The panel from Halogen's own template.
fn panel(project: &Scratch) -> String {
    project
        .project()
        .render("panel.admin.rs.stub", &[("renderer", Fixture::PATH)])
}

/// Whether a note has code to paste that contains `text`.
fn has_snippet(notes: &[Note], text: &str) -> bool {
    notes
        .iter()
        .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(text)))
}

#[test]
fn scaffolds_the_panel_and_runs_again_without_changes() {
    let project = skeleton();

    let notes = install(&project, Options::default());
    let warnings: Vec<&Note> = notes.iter().filter(|note| !matches!(note, Note::Done(_))).collect();
    assert!(
        matches!(warnings[..], [Note::Warn(warning)] if warning.contains("Edit `view_panel` in src/policies/admin.rs")),
        "{notes:?}"
    );
    // The panel names the renderer that the provider registered.
    assert_eq!(project.read(PANEL), panel(&project));
    assert!(
        project
            .read(PANEL)
            .contains(".renderer::<support::renderer::Fixture>()")
    );
    assert_eq!(project.read(RESOURCES), "");
    // The panel's own home shows until the application has a dashboard.
    assert!(!project.exists("src/admin/dashboard.rs"));
    assert_eq!(
        project.read("tests/admin/panel_boots.rs"),
        project.project().render("panel.test.rs.stub", &[])
    );
    assert_eq!(project.read("tests/admin/main.rs"), "mod panel_boots;\n");
    assert_eq!(
        project.read(CONSOLE),
        "mod inspire;\nmod make_halogen_user;\n\nuse laravel::schedule::{self, Schedule};\n"
    );
    let command = project.read(USER_COMMAND);
    assert!(command.contains("#[command(\"make:halogen-user\")]"), "{command}");
    assert!(
        command.contains(
            "                name: &name,\n                email: &email,\n                password: &password,\n                \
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
    assert_eq!(project.read(MANIFEST), CARGO_TOML);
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

    let files = [
        PANEL,
        RESOURCES,
        POLICY,
        POLICIES,
        LIB,
        APP,
        CONSOLE,
        USER_COMMAND,
        MANIFEST,
        "tests/admin/main.rs",
    ];
    let installed = files.map(|file| project.read(file));
    let notes = install(&project, Options::default());
    assert_eq!(files.map(|file| project.read(file)), installed);
    assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
}

#[test]
fn adds_the_panel_to_existing_providers_and_policies() {
    let project = skeleton();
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

    let notes = install(&project, Options::default());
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
fn leaves_the_panels_test_of_an_older_install_where_it_is() {
    let project = skeleton();
    project.write("tests/panel_boots.rs", "// mine\n");

    install(&project, Options::default());

    assert!(!project.exists("tests/admin"));
}

#[test]
fn prints_what_it_cannot_add() {
    let project = skeleton();
    let edited = [
        (APP, "pub fn create() -> Application {\n    build()\n}\n"),
        (LIB, "mod app\n"),
        (PANEL, "// mine\n"),
    ];
    for (file, source) in edited {
        project.write(file, source);
    }
    project.write(
        MANIFEST,
        "[dependencies]\nhalogen = { git = \"https://example.com/halogen\", features = [\"search\"] }\n",
    );

    let notes = install(&project, Options::default());
    for (file, source) in edited {
        assert_eq!(project.read(file), source);
    }
    let snippets: Vec<&str> = notes
        .iter()
        .filter_map(|note| match note {
            Note::Snippet(_, code) => Some(code.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(snippets.len(), 4, "{notes:?}");
    assert!(snippets.contains(&panel(&project).as_str()));
    assert!(snippets.contains(&"pub mod admin;"));
    assert!(snippets.contains(&"pub mod policies;"));
    assert!(has_snippet(&notes, "providers.add(admin::panel());"), "{notes:?}");
}

#[test]
fn the_next_steps_lead_to_a_login() {
    let project = skeleton();
    install(&project, Options::default());
    assert_eq!(
        next_steps(&project.project(), "http://localhost:8000/admin", false),
        "Your panel is ready. Next:\n\n  1. laravel migrate\n  2. laravel make:halogen-user --verified\n  \
         3. laravel dev\n\nThen open http://localhost:8000/admin\n\
         Docs: https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart"
    );

    assert!(next_steps(&project.project(), "", true).ends_with(
        "\nThe search needs an extension of PostgreSQL: \
         https://halogenhq.dev/rust/docs/0.x/reference/databases#turning-on-accents-in-postgresql"
    ));

    let unverified = USER_RS.replace("    pub email_verified_at: Option<Timestamp>,\n", "");
    project.write(USER_MODEL, &unverified);
    assert!(next_steps(&project.project(), "", false).contains("2. laravel make:halogen-user\n"));

    let agents = "\nFor your coding agent: laravel halogen:install --agents";
    project.write(
        ".agents/skills/validation-and-input/SKILL.md",
        "---\nname: validation-and-input\n---\n",
    );
    assert!(next_steps(&project.project(), "", false).ends_with(agents));
    project.write(SKILL, SKILL_SOURCE);
    assert!(!next_steps(&project.project(), "", false).contains(agents));
}

#[test]
fn the_user_command_fills_what_the_user_model_has() {
    let user = |fields: &str| Model::parse(&format!("struct User {{ {fields} }}"), "User").unwrap();

    let project = skeleton();
    let krate = Crate::read(&project.0);
    let command = |fields: &str| user_command(&project.project(), &user(fields), &krate);

    let bare = command("id: i64, email: String, password: PasswordHash").unwrap();
    assert!(!bare.contains("name") && !bare.contains("verified"), "{bare}");
    assert!(!bare.contains("{{"), "{bare}");
    assert!(command("id: i64, username: String, password: PasswordHash").is_err());

    let mut staff = user("id: i64, email: String, password: PasswordHash");
    staff.connection = Some("staff".into());
    let elsewhere = user_command(&project.project(), &staff, &krate).unwrap();
    assert_eq!(elsewhere.matches("db::").count(), 1, "{elsewhere}");
    assert!(
        elsewhere.contains("let connection = db::connection(\"staff\")?;"),
        "{elsewhere}"
    );
    assert!(elsewhere.contains("connection.transaction(async |_| {"), "{elsewhere}");

    let staff = user(
        "id: i64, name: String, email: String, password: PasswordHash, role: Role, \
                          bio: Option<String>, #[default] locale: String, created_at: Timestamp",
    );
    assert_eq!(unset_columns(&staff, &krate), ["role"]);
}

#[test]
fn the_user_command_takes_the_columns_that_an_access_rule_may_read() {
    let project = skeleton();
    project.write(
        "src/models/role.rs",
        "#[derive(Clone, halogen::HasLabel, halogen::HasOptions)]\npub enum Role {\n    Admin,\n    ShopStaff,\n}\n",
    );
    project.write(
        MODELS,
        "mod role;\nmod user;\n\npub use role::Role;\npub use user::User;\n",
    );
    project.write(
        USER_MODEL,
        &USER_RS.replace(
            "    pub created_at",
            "    pub role: Role,\n    #[default]\n    pub is_owner: bool,\n    pub created_at",
        ),
    );

    install(&project, Options::default());
    let command = project.read(USER_COMMAND);
    for expected in [
        "use crate::models::{Role, User};\n",
        "use halogen::HasOptions;\n",
        "    role: Option<String>,\n",
        "    is_owner: bool,\n",
        "console.choice(\"Role\", labels)",
        "                role,\n                is_owner,\n",
        "halogen::panel_url_for(&user)",
    ] {
        assert!(command.contains(expected), "{expected} isn't in {command}");
    }
    assert!(!command.contains("{{"), "{command}");
    syn::parse_file(&command).unwrap();
}

#[test]
fn a_user_command_that_cannot_compile_is_printed_instead() {
    let project = skeleton();
    project.write(
        USER_MODEL,
        &USER_RS.replace("    pub created_at", "    pub role: Role,\n    pub created_at"),
    );

    let notes = install(&project, Options::default());
    assert!(!project.exists(USER_COMMAND));
    assert!(
        notes.iter().any(|note| matches!(
            note,
            Note::Snippet(title, code) if title.contains("once it sets `role`") && code.contains("make:halogen-user")
        )),
        "{notes:?}"
    );
}

fn migrations(project: &Scratch) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(project.0.join(MIGRATIONS))
        .unwrap()
        .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    files
}

#[test]
fn writes_the_notifications_model_and_migration_once() {
    let project = skeleton();

    let notes = install(
        &project,
        Options {
            notifications: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/database_notification.rs");
    assert!(model.contains("#[derive(halogen::DatabaseNotificationStore)]\npub struct DatabaseNotification {"));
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
        migration.ends_with("_create_notifications_table.rs") && migration.len() == 47,
        "{migration}"
    );
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.foreign_id(\"user_id\").constrained().cascade_on_delete();"));
    assert!(migration.contains("table.index([\"user_id\", \"created_at\", \"id\"]);"));
    assert!(
        has_snippet(&notes, ".database_notifications::<DatabaseNotification>()"),
        "{notes:?}"
    );

    let installed = migrations(&project);
    let notes = install(
        &project,
        Options {
            notifications: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/database_notification.rs"), model);
    assert!(
        !notes
            .iter()
            .any(|note| matches!(note, Note::Done(done) if done.starts_with("Created"))),
        "{notes:?}"
    );
}

#[test]
fn writes_the_saved_views_model_and_migration_once() {
    let project = skeleton();

    let notes = install(
        &project,
        Options {
            saved_views: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/saved_view.rs");
    assert!(model.contains("#[derive(halogen::SavedViewStore)]\npub struct SavedView {"));
    assert!(model.contains("    pub user_id: i64,\n"));
    assert!(model.contains("    pub state: Json<TableState>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod saved_view;\nmod user;\n\npub use saved_view::SavedView;\npub use user::User;\n"
    );
    let [migration] = &migrations(&project)[..] else {
        panic!("expected one migration");
    };
    assert!(migration.ends_with("_create_saved_views_table.rs"), "{migration}");
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.foreign_id(\"user_id\").constrained().cascade_on_delete();"));
    assert!(migration.contains("table.json(\"state\");"));
    assert!(migration.contains("table.index([\"panel\", \"resource\", \"user_id\"]);"));
    assert!(has_snippet(&notes, ".saved_views::<SavedView>()"), "{notes:?}");

    let installed = migrations(&project);
    install(
        &project,
        Options {
            saved_views: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/saved_view.rs"), model);
}

#[test]
fn writes_the_dashboard_layouts_model_and_migration_once() {
    let project = skeleton();
    let options = || Options {
        dashboard_layouts: true,
        ..Options::default()
    };

    let notes = install(&project, options());
    let model = project.read("src/models/dashboard_layout.rs");
    assert!(
        model.contains("#[derive(halogen::DashboardLayoutStore)]\npub struct DashboardLayout {"),
        "{model}"
    );
    assert!(model.contains("    pub user_id: i64,\n"), "{model}");
    let [migration] = &migrations(&project)[..] else {
        panic!("expected one migration");
    };
    assert!(migration.ends_with("_create_dashboard_layouts_table.rs"), "{migration}");
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.unique([\"user_id\", \"panel\", \"dashboard\"]);"));
    assert!(
        has_snippet(&notes, ".dashboard_layouts::<DashboardLayout>()"),
        "{notes:?}"
    );

    let installed = migrations(&project);
    install(&project, options());
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/dashboard_layout.rs"), model);
}

#[test]
fn writes_the_access_tokens_model_and_migration_once() {
    let project = skeleton();
    project.write(USER_MODEL, "pub struct User {\n    pub id: Uuid,\n}\n");

    let notes = install(
        &project,
        Options {
            ai: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/access_token.rs");
    assert!(model.contains("#[derive(halogen::AccessTokenStore)]\npub struct AccessToken {"));
    assert!(model.contains("    pub user_id: Uuid,\n"));
    assert!(model.contains("use laravel::str::{Ulid, Uuid};\n"));
    assert!(model.contains("    #[serde(skip)]\n    pub token_hash: String,\n"));
    assert!(model.contains("    pub scopes: Json<Grant>,\n"));
    let clients = project.read("src/models/oauth_client.rs");
    assert!(clients.contains("#[derive(halogen::OauthStore)]\npub struct OauthClient {"));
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
        tokens_migration.ends_with("_create_halogen_access_tokens_table.rs"),
        "{tokens_migration}"
    );
    assert!(
        oauth_migration.ends_with("_create_halogen_oauth_tables.rs"),
        "{oauth_migration}"
    );
    let migration = project.read(&format!("{MIGRATIONS}/{tokens_migration}"));
    assert!(migration.contains("table.foreign_uuid(\"user_id\").constrained().cascade_on_delete();"));
    assert!(migration.contains("table.timestamp(\"expires_at\");"));
    assert!(migration.contains("table.index([\"token_hash\"]);"));
    assert!(migration.contains("table.index([\"user_id\", \"created_at\"]);"));
    let migration = project.read(&format!("{MIGRATIONS}/{oauth_migration}"));
    assert!(migration.contains(".create(\"halogen_oauth_consents\""));
    assert!(migration.contains("table.unique([\"user_id\", \"oauth_client_id\", \"resource\"]);"));
    assert!(migration.contains("table.string(\"refresh_token_hash\").length(64).nullable().unique();"));
    assert!(migration.contains("table.unique([\"issuer\", \"tenant\", \"subject\"]);"));
    assert!(has_snippet(&notes, ".access_tokens::<AccessToken>()"), "{notes:?}");
    assert!(has_snippet(&notes, ".oauth::<OauthClient>()"), "{notes:?}");
    let asks_for_verification = |notes: &[Note]| {
        notes
            .iter()
            .any(|note| matches!(note, Note::Warn(warning) if warning.contains("`laravel::auth::MustVerifyEmail`")))
    };
    assert!(asks_for_verification(&notes), "{notes:?}");

    project.write(
        USER_MODEL,
        "#[derive(MustVerifyEmail)]\npub struct User {\n    pub id: Uuid,\n}\n",
    );
    let installed = migrations(&project);
    let notes = install(
        &project,
        Options {
            ai: true,
            ..Options::default()
        },
    );
    assert!(!asks_for_verification(&notes), "{notes:?}");
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/access_token.rs"), model);
    assert_eq!(project.read("src/models/oauth_client.rs"), clients);
}

#[test]
fn writes_the_collaborative_drafts_model_and_migration_once() {
    let project = skeleton();

    let notes = install(
        &project,
        Options {
            collaboration: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/collaboration_draft.rs");
    assert!(model.contains("#[derive(halogen::CollaborationDraftStore)]\npub struct CollaborationDraft {"));
    assert!(model.contains("    pub state: Vec<u8>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod collaboration_draft;\nmod user;\n\npub use collaboration_draft::CollaborationDraft;\npub use user::User;\n"
    );
    let [migration] = &migrations(&project)[..] else {
        panic!("expected one migration");
    };
    assert!(
        migration.ends_with("_create_halogen_collaboration_drafts_table.rs"),
        "{migration}"
    );
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.binary(\"state\");"));
    assert!(migration.contains("MODIFY state longblob NOT NULL"));
    assert!(migration.contains(".name(\"halogen_collaboration_drafts_record_field_unique\");"));
    assert!(
        has_snippet(&notes, ".collaboration_drafts::<CollaborationDraft>()"),
        "{notes:?}"
    );

    let installed = migrations(&project);
    install(
        &project,
        Options {
            collaboration: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/collaboration_draft.rs"), model);
}

#[test]
fn writes_the_conversations_models_and_their_migration_once() {
    let project = skeleton();
    let notes = install(
        &project,
        Options {
            assistant: true,
            ..Options::default()
        },
    );
    let conversation = project.read("src/models/conversation.rs");
    assert!(conversation.contains("#[derive(halogen::ConversationStore)]\npub struct Conversation {"));
    assert!(conversation.contains("    pub user_id: i64,\n"));
    assert!(conversation.contains("    #[serde(skip)]\n    pub title: Encrypted<String>,\n"));
    let message = project.read("src/models/conversation_message.rs");
    assert!(message.contains("    pub steps: Encrypted<serde_json::Value>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod conversation;\nmod conversation_message;\nmod screen;\nmod user;\n\npub use conversation::Conversation;\npub \
         use conversation_message::ConversationMessage;\npub use screen::Screen;\npub use user::User;\n"
    );
    let [migration] = &migrations(&project)[..] else {
        panic!("expected one migration");
    };
    assert!(
        migration.ends_with("_create_halogen_conversations_tables.rs"),
        "{migration}"
    );
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.foreign_id(\"user_id\").constrained().cascade_on_delete();"));
    assert!(migration.contains("table.unique([\"conversation_id\", \"position\"]);"));
    assert!(migration.contains(".create(\"halogen_screens\", |table| {"));
    let screen = project.read("src/models/screen.rs");
    assert!(screen.contains("#[derive(halogen::ScreenStore)]\npub struct Screen {"));
    assert!(has_snippet(&notes, ".conversations::<Conversation>()"), "{notes:?}");
    assert!(has_snippet(&notes, ".screens::<Screen>()"), "{notes:?}");

    let installed = migrations(&project);
    install(
        &project,
        Options {
            assistant: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/conversation.rs"), conversation);
}

#[test]
fn writes_the_import_tables_migrations_once() {
    let project = skeleton();
    let notes = install(
        &project,
        Options {
            imports: true,
            ..Options::default()
        },
    );
    let written = migrations(&project);
    assert_eq!(written.len(), 2, "{written:?}");
    let named = |suffix: &str| {
        written
            .iter()
            .find(|file| file.ends_with(suffix))
            .unwrap_or_else(|| panic!("no migration ends with {suffix}: {written:?}"))
    };
    let (workflow, rows) = (
        named("_create_workflow_tables.rs"),
        named("_create_imported_rows_table.rs"),
    );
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
    install(
        &project,
        Options {
            imports: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
}

#[test]
fn the_workflow_tables_are_left_to_a_migration_that_declares_them() {
    let project = skeleton();
    project.write(
        &format!("{MIGRATIONS}/0001_01_01_000002_create_jobs_table.rs"),
        "laravel::queue::tables!();\n",
    );
    project.write(
        &format!("{MIGRATIONS}/0001_01_01_000003_create_durable_tables.rs"),
        "laravel::workflow::tables!();\n",
    );
    let notes = install(
        &project,
        Options {
            imports: true,
            ..Options::default()
        },
    );
    let written: Vec<String> = migrations(&project)
        .into_iter()
        .filter(|file| !file.starts_with("0001_01_01"))
        .collect();
    let [rows] = &written[..] else {
        panic!("expected the imported rows' migration alone: {written:?}");
    };
    assert!(rows.ends_with("_create_imported_rows_table.rs"), "{rows}");
    assert!(
        !notes
            .iter()
            .any(|note| matches!(note, Note::Warn(message) if message.contains("queue::tables!()"))),
        "a queue migration declares the batches' tables"
    );
}

#[test]
fn writes_the_activity_log_model_and_migration_once() {
    let project = skeleton();

    let notes = install(
        &project,
        Options {
            activity_log: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/activity_entry.rs");
    assert!(model.contains("#[derive(halogen::ActivityLogStore)]\npub struct ActivityEntry {"));
    assert!(model.contains("    pub user_id: Option<i64>,\n"));
    assert!(model.contains("    pub origin: Option<Json<Origin>>,\n    pub changes: Json<Vec<FieldChange>>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod activity_entry;\nmod user;\n\npub use activity_entry::ActivityEntry;\npub use user::User;\n"
    );
    let [migration] = &migrations(&project)[..] else {
        panic!("expected one migration");
    };
    assert!(migration.ends_with("_create_activity_log_table.rs"), "{migration}");
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.foreign_id(\"user_id\").nullable().constrained().null_on_delete();"));
    assert!(migration.contains("table.index([\"panel\", \"resource\", \"record_key\", \"created_at\"]);"));
    assert!(migration.contains("table.index([\"user_id\", \"created_at\"]);"));
    assert!(has_snippet(&notes, ".activity_log::<ActivityEntry>()"), "{notes:?}");

    let installed = migrations(&project);
    install(
        &project,
        Options {
            activity_log: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/activity_entry.rs"), model);
}

#[test]
fn writes_the_discussions_model_and_migration_once() {
    let project = skeleton();
    let notes = install(
        &project,
        Options {
            discussions: true,
            ..Options::default()
        },
    );
    let model = project.read("src/models/discussion_message.rs");
    assert!(model.contains("#[derive(halogen::DiscussionStore)]\npub struct DiscussionMessage {"));
    assert!(model.contains("    pub user_id: Option<i64>,\n"));
    assert!(model.contains("    pub parent_id: Option<Ulid>,\n"));
    assert_eq!(
        project.read(MODELS),
        "mod discussion_message;\nmod discussion_mute;\nmod user;\n\npub use discussion_message::DiscussionMessage;\n\
             pub use discussion_mute::DiscussionMute;\npub use user::User;\n"
    );
    let mute = project.read("src/models/discussion_mute.rs");
    assert!(mute.contains("#[derive(halogen::DiscussionMuteStore)]\npub struct DiscussionMute {"));
    assert!(mute.contains("    pub user_id: i64,\n"));
    // The mutes' table names the messages', so its migration comes after.
    let [migration, mutes] = &migrations(&project)[..] else {
        panic!("expected two migrations");
    };
    assert!(mutes.ends_with("_create_halogen_discussion_mutes_table.rs"), "{mutes}");
    assert!(
        migration.ends_with("_create_halogen_discussion_messages_table.rs"),
        "{migration}"
    );
    let migration = project.read(&format!("{MIGRATIONS}/{migration}"));
    assert!(migration.contains("table.foreign_id(\"user_id\").nullable().constrained().null_on_delete();"));
    assert!(migration.contains(".name(\"halogen_discussion_messages_context_index\");"));
    assert!(has_snippet(&notes, ".discussions::<DiscussionMessage>()"), "{notes:?}");
    assert!(
        has_snippet(&notes, ".discussion_mutes::<DiscussionMute>()"),
        "{notes:?}"
    );

    let installed = migrations(&project);
    install(
        &project,
        Options {
            discussions: true,
            ..Options::default()
        },
    );
    assert_eq!(migrations(&project), installed);
    assert_eq!(project.read("src/models/discussion_message.rs"), model);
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
        let key = UserKey::of(&user(id)).unwrap();
        assert_eq!(
            key.values()[1..],
            [
                ("user_key", ty),
                ("user_key_column", column),
                ("user_reference", "constrained()")
            ],
            "{id}"
        );
    }
    assert_eq!(UserKey::of(&user("i64")).unwrap(), UserKey::default());

    let project = skeleton();
    project.write(USER_MODEL, &user("Uuid"));
    let options = Options {
        notifications: true,
        saved_views: true,
        activity_log: true,
        ..Options::default()
    };
    install(&project, options);
    for (model, key) in [
        ("src/models/database_notification.rs", "pub user_id: Uuid,"),
        ("src/models/saved_view.rs", "pub user_id: Uuid,"),
        ("src/models/activity_entry.rs", "pub user_id: Option<Uuid>,"),
    ] {
        let model = project.read(model);
        assert!(model.contains("use laravel::str::{Ulid, Uuid};\n"), "{model}");
        assert!(model.contains(key), "{model}");
    }
    let files = migrations(&project);
    for (suffix, key) in [
        (
            "_create_notifications_table.rs",
            "table.foreign_uuid(\"user_id\").constrained()",
        ),
        (
            "_create_saved_views_table.rs",
            "table.foreign_uuid(\"user_id\").constrained()",
        ),
        (
            "_create_activity_log_table.rs",
            "table.foreign_uuid(\"user_id\").nullable().constrained()",
        ),
    ] {
        let file = files.iter().find(|file| file.ends_with(suffix)).unwrap();
        let migration = project.read(&format!("{MIGRATIONS}/{file}"));
        assert!(migration.contains(key), "{migration}");
    }

    let error = UserKey::of(&user("UserId")).unwrap_err();
    assert!(error.contains("Can't tell the column of `User::id`"), "{error}");
    assert!(UserKey::of("pub struct Team {}").is_err());
}

#[test]
fn the_user_id_points_at_the_users_own_table() {
    let project = skeleton();
    project.write(
        USER_MODEL,
        "#[model(table = \"members\")]\npub struct User {\n    pub id: i64,\n}\n",
    );
    install(
        &project,
        Options {
            saved_views: true,
            activity_log: true,
            ..Options::default()
        },
    );
    for (suffix, key) in [
        (
            "_create_saved_views_table.rs",
            "table.foreign_id(\"user_id\").references(\"members\").cascade_on_delete()",
        ),
        (
            "_create_activity_log_table.rs",
            "table.foreign_id(\"user_id\").nullable().references(\"members\").null_on_delete()",
        ),
    ] {
        let files = migrations(&project);
        let file = files.iter().find(|file| file.ends_with(suffix)).unwrap();
        let migration = project.read(&format!("{MIGRATIONS}/{file}"));
        assert!(without_layout(&migration).contains(key), "{migration}");
    }
}

#[test]
fn writes_the_agent_skill_once_and_keeps_an_edited_one() {
    let project = skeleton();

    let notes = install(
        &project,
        Options {
            agents: true,
            ..Options::default()
        },
    );
    let skill = project.read(SKILL);
    assert!(skill.starts_with("---\nname: halogen\ndescription: "), "{skill}");
    assert!(
        skill.contains("https://halogenhq.dev/llms.mdx/rust/docs/0.x/llms.txt"),
        "{skill}"
    );
    assert!(
        skill.contains("`~/.cargo/registry/src/*/halogen-<version>/docs`"),
        "{skill}"
    );
    assert_eq!(skill, SKILL_SOURCE);
    assert!(
        notes
            .iter()
            .any(|note| matches!(note, Note::Done(done) if done.starts_with(&format!("Created {SKILL},")))),
        "{notes:?}"
    );
    assert!(
        matches!(notes.last(), Some(Note::Snippet(_, command)) if command == SERVER_COMMAND),
        "{notes:?}"
    );

    let notes = install(
        &project,
        Options {
            agents: true,
            ..Options::default()
        },
    );
    assert_eq!(notes[0], Note::Done("Halogen is already installed.".to_owned()));
    assert_eq!(project.read(SKILL), skill);

    let edited = format!("{skill}\n## Our conventions\n\nPosts are articles.\n");
    project.write(SKILL, &edited);
    let notes = install(
        &project,
        Options {
            agents: true,
            ..Options::default()
        },
    );
    assert_eq!(project.read(SKILL), edited);
    assert!(
        matches!(&notes[..], [Note::Warn(warning), Note::Snippet(..)]
            if warning.starts_with(&format!("Left {SKILL} as it is"))),
        "{notes:?}"
    );
}
