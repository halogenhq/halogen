//! `halogen:install`, `halogen:stubs` and the `make:halogen-*` generators as an application runs them, with
//! the fixture renderer, in a new application of the skeleton's layout: their flags, what they print and
//! the formatting of what they write. What each one writes is tested beside it in `src/console`, and CI's
//! skeleton job compiles it in a real application.
#![cfg(feature = "generators")]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use halogen::HalogenServiceProvider;
use laravel::testing::prelude::*;

pub mod support;

use support::renderer::Fixture;

/// The templates without placeholders, compiled as the application has them.
#[path = "../src/console/stubs/policy.admin.verified.rs.stub"]
mod policy;

/// `crate::models`, which the templates import `User` from.
mod models {
    use laravel::auth::Authenticatable;
    use laravel::hash::PasswordHash;
    use laravel::time::Timestamp;
    use serde::Serialize;

    #[derive(Clone, Serialize)]
    pub struct User {
        pub id: i64,
        pub email_verified_at: Option<Timestamp>,
    }

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            self.id
        }

        fn auth_password(&self) -> Option<&PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }
}

/// The files of a new application that the generators read or edit.
const SKELETON: [(&str, &str); 7] = [
    ("rustfmt.toml", "max_width = 120\n"),
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\n\n[dependencies]\nhalogen = \"0.3\"\n",
    ),
    (
        "src/app.rs",
        "\
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = \"database/migrations\");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health(\"/up\");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<support::renderer::Fixture>::new());
        })
}

pub fn create() -> Application {
    configure().create()
}
",
    ),
    ("src/console/mod.rs", "mod inspire;\n"),
    (
        "src/lib.rs",
        "\
mod app;
mod console;
pub mod http;
pub mod models;
pub mod routes;

pub use app::{configure, create};
",
    ),
    ("src/models/mod.rs", "mod user;\n\npub use user::{User, UserFactory};\n"),
    (
        "src/models/user.rs",
        "\
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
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

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            password: \"password\",
        })
    }
}
",
    ),
];

struct Skeleton(PathBuf);

impl Skeleton {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("halogen-console-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for (file, contents) in SKELETON {
            let path = base.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        Self(base)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    fn app(&self) -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_BASE_PATH", self.0.to_string_lossy())
            .with_providers(|providers| {
                providers.add(HalogenServiceProvider::<Fixture>::new());
            })
            .create()
    }

    /// Its Rust files, the generated ones among them.
    fn sources(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let mut directories = vec![self.0.clone()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    directories.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    files.push(path);
                }
            }
        }
        files
    }
}

impl Drop for Skeleton {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Whether rustfmt leaves `file` as it is with the settings of the application at `base`. It reads the file
/// from its standard input, so that it checks that file alone rather than the modules that it declares.
fn is_formatted(base: &Path, file: &Path) -> bool {
    let mut rustfmt = Command::new("rustfmt")
        .args(["--check", "--edition", "2024"])
        .current_dir(base)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("rustfmt");
    let source = fs::read(file).unwrap();
    rustfmt.stdin.take().unwrap().write_all(&source).unwrap();
    rustfmt.wait().unwrap().success()
}

#[laravel::test]
async fn a_new_application_installs_the_panel_and_a_resource() {
    let skeleton = Skeleton::new("install");
    let app = skeleton.app();

    app.command("halogen:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Created the panel in src/admin/mod.rs.")
        .assert_error_output_contains("Edit `view_panel` in src/policies/admin.rs")
        .assert_error_output_contains("Registered the panel in src/app.rs.");
    let app_rs = skeleton.read("src/app.rs");
    assert!(
        app_rs.contains(
            "            providers.add(halogen::HalogenServiceProvider::<support::renderer::Fixture>::new());\n            \
             providers.add(admin::panel());\n        })"
        ),
        "{app_rs}"
    );

    app.command("make:halogen-resource")
        .expects_question("Which model is the resource for?", "User")
        .expects_choice("Who may view, create, update and delete users?", false)
        .await
        .assert_successful()
        .assert_error_output_contains("Created src/admin/resources/users.rs.")
        .assert_error_output_contains("refuses everyone until you say who may view, create, update and delete users");
    let resource = skeleton.read("src/admin/resources/users.rs");
    assert!(
        resource.contains("TextInput::new(User::email).email().required()"),
        "{resource}"
    );
    let panel = skeleton.read("src/admin/mod.rs");
    assert!(panel.contains(".resource::<resources::UserResource>()"), "{panel}");

    app.command("halogen:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Halogen is already installed.");
    assert_eq!(skeleton.read("src/app.rs"), app_rs);

    // The flags of what only some panels need.
    app.command(
        "halogen:install --notifications --saved-views --dashboard-layouts --activity-log --discussions --collaboration --imports --ai",
    )
    .await
    .assert_successful();
    for model in [
        "database_notification",
        "saved_view",
        "dashboard_layout",
        "activity_entry",
        "discussion_message",
        "collaboration_draft",
        "access_token",
        "oauth_client",
        "oauth_consent",
        "oauth_authorization_code",
        "oauth_token",
        "oauth_identity",
    ] {
        let source = skeleton.read(&format!("src/models/{model}.rs"));
        assert!(!source.contains("{{"), "{source}");
    }
    let migrations: Vec<PathBuf> = fs::read_dir(skeleton.0.join("database/migrations"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(migrations.len(), 10, "{migrations:?}");
    // The Forge's suite migrates the same tables on every engine.
    for (suffix, migrated) in THE_FORGES_MIGRATIONS {
        let file = migrations
            .iter()
            .find(|file| file.to_string_lossy().ends_with(suffix))
            .unwrap_or_else(|| panic!("no migration ends with {suffix}: {migrations:?}"));
        assert_eq!(fs::read_to_string(file).unwrap(), migrated, "{suffix}");
    }
    let unformatted: Vec<PathBuf> = skeleton
        .sources()
        .into_iter()
        .filter(|file| !is_formatted(&skeleton.0, file))
        .collect();
    assert!(unformatted.is_empty(), "rustfmt would change {unformatted:?}");
}

#[laravel::test]
async fn an_installed_application_adds_what_the_doctor_and_the_skill_ask_for() {
    let skeleton = Skeleton::new("add-ons");
    let app = skeleton.app();
    app.command("halogen:install").await.assert_successful();
    let panel = skeleton.read("src/admin/mod.rs");

    // What `halogen:doctor` and the skill's warning tell the user to run, each alone.
    app.command("halogen:install --imports")
        .await
        .assert_successful()
        .assert_error_output_contains("_create_imported_rows_table.rs. Run `migrate` to create the table.");
    app.command("halogen:install --agents")
        .await
        .assert_successful()
        .assert_error_output_contains("Created .agents/skills/halogen/SKILL.md");
    assert_eq!(skeleton.read("src/admin/mod.rs"), panel);
}

/// The migrations of The Forge that `halogen:install` writes as they are, by the end of their files' names.
const THE_FORGES_MIGRATIONS: [(&str, &str); 9] = [
    (
        "_create_notifications_table.rs",
        include_str!("../../examples/demo/database/migrations/0001_01_01_000016_create_notifications_table.rs"),
    ),
    (
        "_create_saved_views_table.rs",
        include_str!("../../examples/demo/database/migrations/0001_01_01_000019_create_saved_views_table.rs"),
    ),
    (
        "_create_dashboard_layouts_table.rs",
        include_str!("../../examples/demo/database/migrations/2026_12_27_090000_create_dashboard_layouts_table.rs"),
    ),
    (
        "_create_activity_log_table.rs",
        include_str!("../../examples/demo/database/migrations/0001_01_01_000015_create_activity_log_table.rs"),
    ),
    (
        "_create_halogen_discussion_messages_table.rs",
        include_str!(
            "../../examples/demo/database/migrations/2026_12_08_154823_create_halogen_discussion_messages_table.rs"
        ),
    ),
    (
        "_create_halogen_discussion_mutes_table.rs",
        include_str!(
            "../../examples/demo/database/migrations/2027_01_01_090000_create_halogen_discussion_mutes_table.rs"
        ),
    ),
    (
        "_create_halogen_collaboration_drafts_table.rs",
        include_str!(
            "../../examples/demo/database/migrations/2026_12_08_154823_create_halogen_collaboration_drafts_table.rs"
        ),
    ),
    (
        "_create_halogen_access_tokens_table.rs",
        include_str!("../../examples/demo/database/migrations/2026_12_09_160000_create_halogen_access_tokens_table.rs"),
    ),
    (
        "_create_halogen_oauth_tables.rs",
        include_str!("../../examples/demo/database/migrations/2026_12_09_120000_create_halogen_oauth_tables.rs"),
    ),
];

/// Each `make:halogen-*` generator, run on the installed skeleton with the flags that they all take, and
/// with each option that writes other templates.
const GENERATORS: [&str; 40] = [
    "make:halogen-resource --model User --view --simple -F",
    "make:halogen-resource --model User -F",
    "make:halogen-exporter --model User -F",
    "make:halogen-importer --model User -F",
    "make:halogen-relation-manager User posts --model User -F --path src/models/user.rs",
    "make:halogen-panel Write -F",
    "make:halogen-resource --model User --panel Write -F",
    "make:halogen-dashboard Desk --home --panel Write -F",
    "make:halogen-cluster Website -F",
    "make:halogen-page Reports -F",
    "make:halogen-page Newsletter --form -F",
    "make:halogen-page Usage --read-only -F",
    "make:halogen-page Calendar --custom -F",
    "make:halogen-page Agenda --custom --element -F",
    "make:halogen-dashboard Home --home -F",
    "make:halogen-dashboard Sales -F",
    "make:halogen-widget SalesOverview -F",
    "make:halogen-widget SalesChart --chart -F",
    "make:halogen-widget UsersOverview --model User -F",
    "make:halogen-widget Totals --model User --model User -F",
    "make:halogen-widget UsersChart --chart --model User -F",
    "make:halogen-widget RecentUsers --table --resource UserResource -F",
    "make:halogen-component MapPicker -F",
    "make:halogen-component Rating --element -F",
    "make:halogen-component Location --column --element -F",
    "make:halogen-component Byline --entry --element -F",
    "make:halogen-component Readers --widget --element -F",
    "make:halogen-component Announcement --hook --element -F",
    "make:halogen-action Verify --resource UserResource --input -F",
    "make:halogen-action VerifySelected --resource UserResource --bulk -F",
    "make:halogen-action Reindex --page Reports -F",
    "make:halogen-action ShareCalendar --page Calendar -F",
    "make:halogen-plugin Redirects -F",
    "make:halogen-plugin Notices --element -F",
    "make:halogen-plugin LinkChecker --crate -F",
    "make:halogen-plugin Banners --crate --element --migration -F",
    "make:halogen-theme -F",
    "make:halogen-theme Dusk --crate -F",
    "make:halogen-icon-set Phosphor -F",
    "make:halogen-panel Read -F",
];

#[laravel::test]
async fn every_generator_takes_the_same_flags_and_writes_formatted_code() {
    let skeleton = Skeleton::new("generators");
    let app = skeleton.app();
    app.command("halogen:install").await.assert_successful();
    // The generators write from the application's copies of the templates, which `halogen:stubs` lists in full.
    app.command("halogen:stubs")
        .await
        .assert_successful()
        .assert_error_output_contains("templates to stubs/halogen.");

    // `make:halogen-user` is the application's own.
    let listed = app.command("list").await;
    let commands: Vec<&str> = listed
        .output()
        .split_whitespace()
        .filter(|word| word.starts_with("make:halogen-") && *word != "make:halogen-user")
        .collect();
    assert!(commands.len() >= 9, "{commands:?}");
    for command in commands {
        assert!(
            GENERATORS
                .iter()
                .any(|generator| generator.split(' ').next() == Some(command)),
            "{command}"
        );
    }

    for generator in GENERATORS {
        let ran = app.command(generator).await;
        // The relation manager needs a relation, which the skeleton's `User` hasn't got.
        if generator.starts_with("make:halogen-relation-manager") {
            ran.assert_failed()
                .assert_error_output_contains("`User` has no field `posts`.")
                .assert_error_output_missing("unexpected argument");
        } else {
            ran.assert_successful();
        }
    }
    // The generators that write no model's code refuse the model flags, which they parse as the others do.
    for generator in [
        "make:halogen-panel Write -F --model User",
        "make:halogen-cluster Website -F --model User",
        "make:halogen-page Reports -F --model User",
        "make:halogen-component MapPicker -F --model User",
        "make:halogen-action Reindex --page Reports -F --model User",
        "make:halogen-plugin Redirects -F --model User",
        "make:halogen-theme -F --model User",
        "make:halogen-icon-set Phosphor -F --model User",
    ] {
        app.command(generator)
            .await
            .assert_failed()
            .assert_error_output_contains("reads no model, so it takes no")
            .assert_error_output_missing("unexpected argument");
    }
    for generator in [
        "make:halogen-page Broken --form --read-only",
        "make:halogen-widget Broken --table",
        "make:halogen-panel Admin",
        "make:halogen-importer User",
    ] {
        app.command(generator).await.assert_failed();
    }

    let sources = skeleton.sources();
    assert!(sources.len() > 30, "{sources:?}");
    let mut wrong = Vec::new();
    for file in &sources {
        // What a template leaves to fill in.
        if fs::read_to_string(file).unwrap().contains("{{ ") || !is_formatted(&skeleton.0, file) {
            wrong.push(file);
        }
    }
    assert!(
        wrong.is_empty(),
        "rustfmt would change, or a placeholder is left in, {wrong:?}"
    );
}

/// Whether the installed policy lets `user` into the panel of an application whose `APP_ENV` is `env`.
async fn lets_in(env: &str, user: &models::User) -> bool {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_ENV", env)
        .create()
        .scope(async || policy::AdminPolicy::view_panel(user))
        .await
}

#[laravel::test]
async fn the_installed_policy_lets_verified_users_in_locally_and_in_tests() {
    let unverified = models::User {
        id: 1,
        email_verified_at: None,
    };
    let verified = models::User {
        email_verified_at: Some(laravel::time::Timestamp::now()),
        ..unverified.clone()
    };

    for env in ["local", "testing"] {
        assert!(lets_in(env, &verified).await, "{env}");
        assert!(!lets_in(env, &unverified).await, "{env}");
    }
    for env in ["production", "staging"] {
        assert!(!lets_in(env, &verified).await, "{env}");
    }
}
