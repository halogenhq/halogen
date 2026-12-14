use std::fs;
use std::io::Write;
use std::path::PathBuf;

use app::models::User;
use laravel::testing::prelude::*;

use self::installed_policy::AdminPolicy;

/// The policy that `halogen:install` writes for the skeleton, compiled against the demo's `User`.
#[path = "fixtures/installed/src/policies/admin.rs"]
mod installed_policy;

/// The dashboard that `halogen:install` writes for the skeleton, compiled against the demo's `User`.
#[path = "fixtures/installed/src/admin/dashboard.rs"]
mod installed_dashboard;

// The widgets that `make:halogen-widget` writes, compiled against the demo's models and resources.
#[path = "fixtures/widgets/recent_posts.rs"]
mod recent_posts;
#[path = "fixtures/widgets/sales_chart.rs"]
mod sales_chart;
#[path = "fixtures/widgets/sales_overview.rs"]
mod sales_overview;

// The staff resource that `make:halogen-exporter` and `make:halogen-importer` add to, compiled
// against the demo's `User`.
#[path = "fixtures/resources/users.rs"]
mod users;

// The pages that `make:halogen-page --form` and `--read-only` write, compiled against the demo's `User` and the
// installed policy.
#[path = "fixtures/pages/newsletter.rs"]
mod newsletter;
#[path = "fixtures/pages/usage.rs"]
mod usage;

// The panel that `make:halogen-panel Write` writes beside the installed one, compiled against the demo's `User` and the
// installed policy.
#[path = "fixtures/panels/write.rs"]
mod write_panel;

/// `crate::policies`, which the generated pages import the installed policy from.
mod policies {
    pub use super::installed_policy::AdminPolicy;
}

/// `crate::models`, which the installed policy, the generated widgets and the staff resource import
/// `User` and its policy from.
mod models {
    pub use app::models::{User, UserPolicy};
}

/// `crate::admin::resources`, which the generated table widget imports its resource from.
mod admin {
    pub mod resources {
        pub use app::admin::resources::PostResource;
    }
}

/// The files of a new application that the installer reads or edits, with `HalogenServiceProvider`
/// added to `src/app.rs` as the README says, and the rustfmt settings that the code it writes follows:
/// this repository's, which formats the fixtures that compile here.
const SKELETON: [(&str, &str); 7] = [
    ("rustfmt.toml", "max_width = 120\n"),
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\n\n[dependencies]\nhalogen = \"0.3\"\n",
    ),
    ("src/app.rs", include_str!("fixtures/skeleton/src/app.rs")),
    (
        "src/console/mod.rs",
        include_str!("fixtures/skeleton/src/console/mod.rs"),
    ),
    ("src/lib.rs", include_str!("fixtures/skeleton/src/lib.rs")),
    ("src/models/mod.rs", include_str!("fixtures/skeleton/src/models/mod.rs")),
    (
        "src/models/user.rs",
        include_str!("fixtures/skeleton/src/models/user.rs"),
    ),
];

struct Skeleton(PathBuf);

impl Skeleton {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("halogen-skeleton-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (file, contents) in SKELETON {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        Self(dir)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }

    /// An application for the skeleton, with `HalogenServiceProvider` added as the README says. None
    /// boots without it here: every application in this binary gets the demo's schedule, which runs
    /// `halogen:prune`.
    fn app(&self) -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_BASE_PATH", self.0.to_string_lossy())
            .with_providers(|providers| {
                providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
            })
            .create()
    }
}

impl Drop for Skeleton {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[laravel::test]
async fn a_new_application_installs_the_panel_through_its_commands() {
    let skeleton = Skeleton::new("install");

    let app = skeleton.app();
    app.command("halogen:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Created the panel in src/admin/mod.rs.")
        .assert_error_output_contains("Edit `view_panel` in src/policies/admin.rs");
    // The feature tests check every page against Halogen's contract.
    assert!(
        skeleton
            .read("Cargo.toml")
            .ends_with("\n\n[dev-dependencies]\nhalogen = { version = \"0.3\", features = [\"contract-checks\"] }\n")
    );
    assert_eq!(
        skeleton.read("src/policies/admin.rs"),
        include_str!("fixtures/installed/src/policies/admin.rs")
    );
    assert_eq!(
        skeleton.read("src/policies/mod.rs"),
        "mod admin;\n\npub use admin::AdminPolicy;\n"
    );
    let lib = skeleton.read("src/lib.rs");
    assert!(
        lib.contains("pub mod admin;\nmod app;") && lib.contains("pub mod policies;\npub mod routes;"),
        "{lib}"
    );
    let app_rs = skeleton.read("src/app.rs");
    assert!(
        app_rs.contains(
            "        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
            providers.add(admin::panel());
        })"
        ),
        "{app_rs}"
    );
    assert!(app_rs.contains("use crate::admin;\n"), "{app_rs}");
    // The panel is drawn by the renderer that the provider names, and opens on its dashboard.
    let panel = skeleton.read("src/admin/mod.rs");
    assert!(
        panel.contains(
            "    Panel::new(AdminPolicy::view_panel)
        .renderer::<halogen_react::React>()
        .dashboard::<dashboard::AdminDashboard>()"
        ),
        "{panel}"
    );
    assert_eq!(
        skeleton.read("src/admin/dashboard.rs"),
        include_str!("fixtures/installed/src/admin/dashboard.rs")
    );
    let widgets =
        <installed_dashboard::AdminDashboard as halogen::Dashboard>::widgets(halogen::widgets::Widgets::new());
    assert!(widgets.into_vec().is_empty());
    // The test that the panel boots, which the demo's panel passes in `tests/panel/boot_check.rs`.
    assert_eq!(
        skeleton.read("tests/panel_boots.rs"),
        include_str!("fixtures/installed/tests/panel_boots.rs")
    );

    // The application's own `make:halogen-user`, which the demo's `src/console/make_halogen_user.rs`
    // runs with the staff member's role added.
    assert_eq!(
        skeleton.read("src/console/make_halogen_user.rs"),
        include_str!("fixtures/installed/src/console/make_halogen_user.rs")
    );
    assert!(
        skeleton
            .read("src/console/mod.rs")
            .starts_with("mod inspire;\nmod make_halogen_user;\n")
    );

    app.command("make:halogen-resource -G")
        .expects_question("Which model is the resource for?", "User")
        .await
        .assert_successful()
        .assert_error_output_contains("Created src/admin/resources/users.rs.")
        .assert_error_output_contains("lets every panel user view, create, edit and delete every user");
    let resource = skeleton.read("src/admin/resources/users.rs");
    assert!(
        resource.contains("TextInput::new(User::email).email().required()"),
        "{resource}"
    );
    assert!(resource.contains("use crate::policies::UserPolicy;"), "{resource}");
    let panel = skeleton.read("src/admin/mod.rs");
    assert!(panel.contains(".resource::<resources::UserResource>()"), "{panel}");

    let installed = skeleton.read("src/app.rs");
    app.command("halogen:install")
        .await
        .assert_successful()
        .assert_error_output_contains("Halogen is already installed.");
    assert_eq!(skeleton.read("src/app.rs"), installed);

    // The notifications' model and migration are the demo's own, which compile and migrate.
    app.command("halogen:install --notifications")
        .await
        .assert_successful()
        .assert_error_output_contains("Created src/models/database_notification.rs.");
    assert_eq!(
        skeleton.read("src/models/database_notification.rs"),
        include_str!("../src/models/database_notification.rs")
    );
    let migration = fs::read_dir(skeleton.0.join("database/migrations"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .find(|path| path.to_string_lossy().ends_with("_create_notifications_table.rs"))
        .expect("the notifications migration");
    assert_eq!(
        fs::read_to_string(migration).unwrap(),
        include_str!("../database/migrations/0001_01_01_000016_create_notifications_table.rs")
    );

    // So are the collaborative drafts', whose table keeps a long article's draft on every engine.
    app.command("halogen:install --collaboration")
        .await
        .assert_successful()
        .assert_error_output_contains("Created src/models/collaboration_draft.rs.");
    assert_eq!(
        skeleton.read("src/models/collaboration_draft.rs"),
        include_str!("../src/models/collaboration_draft.rs")
    );
    let migration = fs::read_dir(skeleton.0.join("database/migrations"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .find(|path| {
            path.to_string_lossy()
                .ends_with("_create_halogen_collaboration_drafts_table.rs")
        })
        .expect("the collaborative drafts' migration");
    assert_eq!(
        fs::read_to_string(migration).unwrap(),
        include_str!("../database/migrations/2026_12_08_154823_create_halogen_collaboration_drafts_table.rs")
    );
}

/// Each `make:halogen-*` generator, run on the installed skeleton with the flags that they all take,
/// and what it writes.
const GENERATORS: [&str; 26] = [
    "make:halogen-resource --model User -G -F",
    "make:halogen-exporter --model User -G -F",
    "make:halogen-importer --model User -F",
    "make:halogen-relation-manager User posts --model User -F --path src/models/user.rs",
    "make:halogen-panel Write -F",
    "make:halogen-cluster Website -F",
    "make:halogen-page Reports -F",
    "make:halogen-page Newsletter --form -F",
    "make:halogen-page Usage --read-only -F",
    "make:halogen-page Calendar --custom -F",
    "make:halogen-page Agenda --custom --element -F",
    "make:halogen-widget UsersOverview --model User -F",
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
    "make:halogen-plugin LinkChecker --crate -F",
    "make:halogen-plugin Notices --element -F",
    "make:halogen-theme -F",
];

#[laravel::test]
async fn every_generator_takes_the_same_flags_and_writes_formatted_code() {
    let skeleton = Skeleton::new("generators");
    let app = skeleton.app();
    app.command("halogen:install").await.assert_successful();
    // Every generator that Halogen registers is in the list; `make:halogen-user` is the application's own.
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
        "make:halogen-component MapPicker -F -G",
        "make:halogen-action Reindex --page Reports -F --model User",
        "make:halogen-plugin Redirects -F --model User",
        "make:halogen-theme -F --model User",
    ] {
        app.command(generator)
            .await
            .assert_failed()
            .assert_error_output_contains("reads no model, so it takes no")
            .assert_error_output_missing("unexpected argument");
    }

    let mut files = Vec::new();
    let mut directories = vec![skeleton.0.clone()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => directories.push(path),
                false if path.extension().is_some_and(|extension| extension == "rs") => files.push(path),
                false => {}
            }
        }
    }
    assert!(files.len() > 20, "{files:?}");
    // Through stdin, so that rustfmt checks each file alone rather than the modules it declares.
    let unformatted: Vec<String> = files
        .iter()
        .filter(|file| {
            let mut rustfmt = std::process::Command::new("rustfmt")
                .args(["--check", "--edition", "2024"])
                .current_dir(&skeleton.0)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .expect("rustfmt");
            let source = fs::read(file).unwrap();
            rustfmt.stdin.take().unwrap().write_all(&source).unwrap();
            !rustfmt.wait_with_output().unwrap().status.success()
        })
        .map(|file| file.strip_prefix(&skeleton.0).unwrap().display().to_string())
        .collect();
    assert!(unformatted.is_empty(), "rustfmt would change {unformatted:?}");

    // The React renderer's templates: components in TypeScript, typed by core's props, registered by
    // loaders that import nothing of a framework, and a theme over the renderer's stylesheet.
    let control = skeleton.read("resources/js/halogen/components/map-picker.tsx");
    assert!(
        control.contains("import type { CustomFieldProps } from '@halogenhq/core';"),
        "{control}"
    );
    let page = skeleton.read("resources/js/halogen/pages/calendar.tsx");
    assert!(
        page.contains("import type { CustomPageProps } from '@halogenhq/core';"),
        "{page}"
    );
    let extensions = skeleton.read("resources/js/halogen-extensions.ts");
    assert!(
        extensions
            .contains("import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/core/registry';"),
        "{extensions}"
    );
    assert!(
        extensions.contains("registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));")
    );
    assert!(extensions.contains("registerHalogenPage('Calendar', () => import('./halogen/pages/calendar'));"));
    assert!(!extensions.contains("react"), "{extensions}");
    // Built by the renderer's Vite configuration through the project's scripts, and loaded in the panel.
    let config = skeleton.read("vite.halogen.config.ts");
    assert!(config.contains("import react from '@vitejs/plugin-react';"), "{config}");
    assert!(
        config.contains("external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', 'react',"),
        "{config}"
    );
    let package: serde_json::Value = serde_json::from_str(&skeleton.read("package.json")).unwrap();
    assert_eq!(
        package["scripts"]["build:halogen"],
        "vite build --config vite.halogen.config.ts"
    );
    assert_eq!(
        package["scripts"]["watch:halogen"],
        "vite build --config vite.halogen.config.ts --watch"
    );
    let panel = skeleton.read("src/admin/mod.rs");
    // rustfmt breaks a long call after its parenthesis.
    let unwrapped: String = panel.split_whitespace().collect();
    assert_eq!(
        unwrapped.matches(".asset_module(AssetModule::new::<").count()
            + unwrapped.matches(".asset_module(halogen::AssetModule::new::<").count(),
        2,
        "{panel}"
    );
    assert!(panel.contains("\"/build/halogen-extensions/extensions.js\""), "{panel}");
    assert!(panel.contains("\"/halogen/elements.js\""), "{panel}");
    // One compile of the renderer's stylesheet and the host's sources, its components and custom elements, with no
    // second `tailwindcss` import, whose utilities would come after Halogen's and beat its variants.
    let theme = skeleton.read("resources/css/halogen/theme.css");
    assert!(theme.contains("@import '@halogenhq/react/app.css';"), "{theme}");
    assert!(theme.contains("@source '../../js/halogen';"), "{theme}");
    assert!(theme.contains("@source '../../../public/halogen';"), "{theme}");
    assert!(!theme.contains("@import 'tailwindcss"), "{theme}");

    // The custom elements, which import no framework and need no build, registered in one module that every
    // renderer hosts.
    let elements = skeleton.read("public/halogen/elements.js");
    assert!(
        elements.contains("import { registerHalogenElement } from '@halogenhq/core/registry';"),
        "{elements}"
    );
    for registration in [
        "registerHalogenElement('Rating', 'app-rating', () => import('./components/rating.js'));",
        "registerHalogenElement('Location', 'app-location', () => import('./components/location.js'));",
        "registerHalogenElement('Byline', 'app-byline', () => import('./components/byline.js'));",
        "registerHalogenElement('Readers', 'app-readers', () => import('./components/readers.js'));",
        "registerHalogenElement('Announcement', 'app-announcement', () => import('./components/announcement.js'));",
        "registerHalogenElement('Agenda', 'app-agenda-page', () => import('./pages/agenda.js'));",
    ] {
        assert!(elements.contains(registration), "{elements}");
    }
    for (file, contract, tag) in [
        ("components/rating.js", "HalogenFieldElement", "app-rating"),
        ("components/location.js", "HalogenColumnElement", "app-location"),
        ("components/byline.js", "HalogenEntryElement", "app-byline"),
        ("components/readers.js", "HalogenWidgetElement", "app-readers"),
        ("components/announcement.js", "HalogenHookElement", "app-announcement"),
        ("pages/agenda.js", "HalogenPageElement", "app-agenda-page"),
    ] {
        let element = skeleton.read(&format!("public/halogen/{file}"));
        assert!(
            element.contains(&format!("import('@halogenhq/core').{contract}<")),
            "{element}"
        );
        assert!(
            element.contains(&format!("customElements.define('{tag}', ")),
            "{element}"
        );
        assert!(!element.contains("{{") && !element.contains("react"), "{element}");
    }
    // A custom page's header action, authorized by the page.
    let action = skeleton.read("src/admin/actions/share_calendar.rs");
    assert!(
        action.contains("impl PageAction<CalendarPage> for ShareCalendar {"),
        "{action}"
    );
    assert!(action.contains("CalendarPage::authorize(user).await"), "{action}");
    // A plugin's module of custom elements, which it embeds, with its render hook's notice.
    let plugin = skeleton.read("src/admin/plugins/notices.rs");
    assert!(
        plugin.contains(r#"AssetModule::embedded::<CustomElements>("notices", BUNDLE, "notices.js")"#),
        "{plugin}"
    );
    let notice = skeleton.read("src/admin/plugins/notices/dist/notices-notice.js");
    assert!(
        notice.contains("customElements.define('notices-notice', NoticesNotice);"),
        "{notice}"
    );
    // A plugin for the renderer embeds a module for it, built for this Halogen's schema version.
    let redirects = skeleton.read("src/admin/plugins/redirects.rs");
    assert!(
        redirects.contains(
            r#"panel.asset_module(AssetModule::embedded::<halogen_react::React>("redirects", BUNDLE, "redirects.js").schema(1))"#
        ),
        "{redirects}"
    );
}

#[laravel::test]
async fn halogen_stubs_publishes_halogens_and_the_renderers_templates() {
    let skeleton = Skeleton::new("stubs");
    let app = skeleton.app();
    app.command("halogen:stubs")
        .await
        .assert_successful()
        .assert_error_output_contains("Copied 73 templates to stubs/halogen.");
    assert!(skeleton.0.join("stubs/halogen/page.custom.rs.stub").exists());
    assert!(skeleton.0.join("stubs/halogen/element.page.js.stub").exists());
    for stub in [
        "component.field.tsx.stub",
        "component.column.tsx.stub",
        "component.entry.tsx.stub",
        "page.custom.tsx.stub",
        "extensions.vite.config.stub",
        "theme.css.stub",
    ] {
        assert!(skeleton.0.join("stubs/halogen").join(stub).exists(), "{stub}");
    }
    // The generators write from the application's copy.
    fs::write(
        skeleton.0.join("stubs/halogen/component.field.tsx.stub"),
        "// ours: {{ name }}\n",
    )
    .unwrap();
    app.command("make:halogen-component Rating").await.assert_successful();
    assert_eq!(
        skeleton.read("resources/js/halogen/components/rating.tsx"),
        "// ours: Rating\n"
    );
}

/// Whether the installed policy lets `user` into the panel of an application whose `APP_ENV` is `env`.
/// The users come from the test's own application, since `refresh_database` only runs in `testing`.
async fn lets_in(env: &str, user: &User) -> bool {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_ENV", env)
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
        .create()
        .scope(async || AdminPolicy::view_panel(user))
        .await
}

#[laravel::test(app = app::testing::create)]
async fn the_installed_policy_lets_verified_users_in_locally_and_in_tests() -> laravel::Result<()> {
    let verified = User::factory().create().await?;
    let unverified = User::factory().unverified().create().await?;

    for env in ["local", "testing"] {
        assert!(lets_in(env, &verified).await, "{env}");
        assert!(!lets_in(env, &unverified).await, "{env}");
    }
    for env in ["production", "staging"] {
        assert!(!lets_in(env, &verified).await, "{env}");
    }
    Ok(())
}

#[laravel::test]
async fn make_halogen_widget_writes_each_kind_of_widget() {
    let base = std::env::temp_dir().join(format!("halogen-make-widget-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
        .create();
    let generated = |file: &str| fs::read_to_string(base.join("src/admin/widgets").join(file)).unwrap();

    app.command("make:halogen-widget SalesOverview")
        .await
        .assert_successful();
    app.command("make:halogen-widget SalesChart --chart")
        .await
        .assert_successful();
    app.command("make:halogen-widget RecentPosts --table --resource PostResource")
        .await
        .assert_successful()
        .assert_error_output_contains("widgets.add::<crate::admin::widgets::RecentPosts>()");
    app.command("make:halogen-widget Broken --table").await.assert_failed();

    assert_eq!(
        generated("sales_overview.rs"),
        include_str!("fixtures/widgets/sales_overview.rs")
    );
    assert_eq!(
        generated("sales_chart.rs"),
        include_str!("fixtures/widgets/sales_chart.rs")
    );
    assert_eq!(
        generated("recent_posts.rs"),
        include_str!("fixtures/widgets/recent_posts.rs")
    );
    let _ = fs::remove_dir_all(&base);
    // A resource's page lists them as its widgets.
    let widgets = halogen::widgets::Widgets::<User>::new()
        .add::<sales_overview::SalesOverview>()
        .add::<sales_chart::SalesChart>()
        .add::<recent_posts::RecentPosts>();
    assert_eq!(widgets.into_vec().len(), 3);
}

#[laravel::test]
async fn make_halogen_page_writes_a_form_and_a_read_only_page_with_their_tests() {
    use halogen::Page;

    let base = std::env::temp_dir().join(format!("halogen-make-page-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("rustfmt.toml"), "max_width = 120\n").unwrap();
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
        .create();
    let read = |file: &str| fs::read_to_string(base.join(file)).unwrap();

    app.command("make:halogen-page Newsletter --form")
        .await
        .assert_successful()
        .assert_error_output_contains("Created tests/newsletter_page.rs.");
    app.command("make:halogen-page Usage --read-only")
        .await
        .assert_successful();
    app.command("make:halogen-page Broken --form --read-only")
        .await
        .assert_failed();

    assert_eq!(
        read("src/admin/pages/newsletter.rs"),
        include_str!("fixtures/pages/newsletter.rs")
    );
    assert_eq!(
        read("src/admin/pages/usage.rs"),
        include_str!("fixtures/pages/usage.rs")
    );
    let test = read("tests/newsletter_page.rs");
    assert!(test.contains(".submit::<NewsletterPage>("), "{test}");
    assert!(!read("tests/usage_page.rs").contains(".submit::<"));
    let _ = fs::remove_dir_all(&base);
    // The panel takes them as its pages: the form's with a submit, the read-only one's without.
    const { assert!(<newsletter::NewsletterPage as Page>::HAS_SUBMIT) };
    const { assert!(!<usage::UsagePage as Page>::HAS_SUBMIT) };
}

#[laravel::test]
async fn make_halogen_panel_writes_another_panel_beside_the_admin_panel() {
    let skeleton = Skeleton::new("panel");
    let app = skeleton.app();
    app.command("halogen:install").await.assert_successful();

    app.command("make:halogen-panel Write")
        .await
        .assert_successful()
        .assert_error_output_contains("Created the Write panel in src/write/mod.rs.")
        .assert_error_output_contains("Registered the panel in src/app.rs.");
    assert_eq!(
        skeleton.read("src/write/mod.rs"),
        include_str!("fixtures/panels/write.rs")
    );
    let app_rs = skeleton.read("src/app.rs");
    assert!(app_rs.contains("use crate::write;\n"), "{app_rs}");
    assert!(
        app_rs.contains("            providers.add(admin::panel());\n            providers.add(write::panel());\n"),
        "{app_rs}"
    );
    assert!(skeleton.read("src/lib.rs").contains("pub mod write;\n"));
    app.command("make:halogen-panel Admin").await.assert_failed();

    // Another panel of the same user, typed by its ID.
    let _: halogen::Panel<User, write_panel::Write> = write_panel::panel();
    assert_eq!(<write_panel::Write as halogen::PanelId>::ID, "write");
}

/// A resource of the skeleton's users, whose table shows their name and email, as a host writes it.
const USERS: &str = "use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, record_title_attribute = User::name)]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            TextInput::new(User::email).email().required(),
            DateTimePicker::new(User::email_verified_at),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name).searchable(),
            TextColumn::new(User::email).searchable(),
        ))
    }
}
";

#[laravel::test]
async fn make_halogen_exporter_and_importer_add_to_a_resource() {
    let base = std::env::temp_dir().join(format!("halogen-make-export-import-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    for (file, contents) in [
        ("src/lib.rs", include_str!("fixtures/skeleton/src/lib.rs")),
        ("src/models/mod.rs", include_str!("fixtures/skeleton/src/models/mod.rs")),
        (
            "src/models/user.rs",
            include_str!("fixtures/skeleton/src/models/user.rs"),
        ),
        ("src/admin/resources/users.rs", USERS),
    ] {
        let path = base.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
        .create();

    app.command("make:halogen-exporter User --generate --xlsx")
        .await
        .assert_successful()
        .assert_error_output_contains("Added `fn export` to UserResource in src/admin/resources/users.rs.")
        .assert_error_output_contains("the panel needs `database_notifications`");
    app.command("make:halogen-importer User")
        .await
        .assert_successful()
        .assert_error_output_contains("Added `fn import` to UserResource in src/admin/resources/users.rs.");
    app.command("make:halogen-importer User").await.assert_failed();

    let resource = fs::read_to_string(base.join("src/admin/resources/users.rs")).unwrap();
    let _ = fs::remove_dir_all(&base);
    assert_eq!(resource, include_str!("fixtures/resources/users.rs"));
    let users = users::UserResource::new();
    let importer = halogen::ResourceImports::<User>::importer(&users).expect("the import");
    assert_eq!(importer.names(), ["name", "email", "email_verified_at"]);
}

/// The demo's application, whose test database has The Forge's migrated tables, with its generators
/// writing into the skeleton that `Skeleton::new("tables")` makes.
fn with_tables() -> Application {
    let base = std::env::temp_dir().join(format!("halogen-skeleton-tables-{}", std::process::id()));
    for file in [
        "public/build/halogen-extensions/extensions.js",
        "public/build/halogen-extensions/manifest.json",
        "public/build/halogen/theme.css",
    ] {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file);
        let target = base.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(source, target).unwrap();
    }
    app::testing::configure()
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .create()
}

/// `--generate` on the magazine's own venues and meetups, whose tables the test's database migrated: the lengths,
/// unique indexes and long text come from the tables, and the list and JSON columns get their fields or a note.
#[laravel::test(app = with_tables)]
async fn generate_reads_the_tables_and_fills_the_list_and_json_columns_in(app: Application) {
    let skeleton = Skeleton::new("tables");
    for (file, contents) in [
        (
            "src/models/mod.rs",
            "mod agenda_item;\nmod meetup;\nmod user;\nmod venue;\n\npub use agenda_item::{AgendaItem, \
             AgendaItemPolicy};\npub use meetup::{Audience, Level, Meetup, MeetupKind, MeetupPolicy, Speaker};\npub \
             use user::{User, UserFactory};\npub use venue::{Amenity, Venue, VenuePolicy};\n",
        ),
        (
            "src/models/agenda_item.rs",
            include_str!("../src/models/agenda_item.rs"),
        ),
        ("src/models/venue.rs", include_str!("../src/models/venue.rs")),
        ("src/models/meetup.rs", include_str!("../src/models/meetup.rs")),
    ] {
        fs::write(skeleton.0.join(file), contents).unwrap();
    }
    let unwrapped = |file: &str| -> String { skeleton.read(file).split_whitespace().collect() };
    let has = |code: &str, line: &str| {
        let line: String = line.split_whitespace().collect();
        assert!(code.contains(&line), "{line} in {code}");
    };
    // SQLite's `varchar` keeps no length.
    let max_length = |length: usize| match cfg!(feature = "sqlite") {
        true => String::new(),
        false => format!(".max_length({length})"),
    };

    // The name and the country code are `varchar(255)` and `varchar(2)`; the amenities are four options, the
    // details a map of text, and the location the map picker's own `Location`, which the generator leaves out.
    app.command("make:halogen-resource Venue -G")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "No form field for `location`: Halogen can't edit its type yet, so add one by hand if you need it",
        );
    let venues = unwrapped("src/admin/resources/venues.rs");
    for line in [
        format!("TextInput::new(Venue::name).required(){},", max_length(255)),
        format!("TextInput::new(Venue::country_code).required(){},", max_length(2)),
        format!("TextInput::new(Venue::postal_code){},", max_length(255)),
        "CheckboxList::new(Venue::amenities).enum_options(),".to_owned(),
        "KeyValue::new(Venue::details),".to_owned(),
    ] {
        has(&venues, &line);
    }

    // The cancellation's reason is `text`, which the form edits in a textarea and the list leaves out, and the
    // description is the editor's document.
    app.command("make:halogen-resource Meetup -G")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "No form field for `speakers`: the generator writes no field for a list of `Speaker`",
        );
    let meetups = unwrapped("src/admin/resources/meetups.rs");
    for line in [
        format!("TextInput::new(Meetup::title).required(){},", max_length(255)),
        "Textarea::new(Meetup::cancellation_reason),".to_owned(),
        "CheckboxList::new(Meetup::audiences).enum_options(),".to_owned(),
        "RichEditor::new(Meetup::description),".to_owned(),
        "KeyValue::new(Meetup::slide_names),".to_owned(),
    ] {
        has(&meetups, &line);
    }
    assert!(
        !meetups.contains("TextColumn::new(Meetup::cancellation_reason)"),
        "{meetups}"
    );
    // The agenda's manager reads its related model's table too.
    has(
        &unwrapped("src/admin/relation_managers/agenda_items.rs"),
        &format!("TextInput::new(AgendaItem::title).required(){},", max_length(255)),
    );

    // The email's unique index makes the field check it.
    app.command("make:halogen-resource User -G").await.assert_successful();
    has(
        &unwrapped("src/admin/resources/users.rs"),
        &format!(
            "TextInput::new(User::email).email().required(){}.unique(),",
            max_length(255)
        ),
    );
}
