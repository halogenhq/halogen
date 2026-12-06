use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::model::Crate;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// Create a plugin of the panel, with the test that it conforms with the panel's renderer: in the
/// application, or with `--crate`, as a library crate of its own under `packages/`.
#[command("make:halogen-plugin")]
pub async fn make_plugin(
    renderer: Inject<PanelRenderer>,
    /// The plugin, such as `Redirects`.
    name: String,
    /// Make the plugin a library crate under `packages/`, for other applications to install.
    #[arg(long = "crate")]
    as_crate: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-plugin")
        .and_then(|()| make(&base, &renderer, &name, as_crate, flags.force));
    report(console, made)
}

/// Writes the plugin under the project at `base`, in `src/admin/plugins/<name>.rs` or, `as_crate`, in
/// `packages/<name>`, and `tests/<name>_plugin.rs`, which checks that it conforms with `renderer`.
pub(crate) fn make(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    as_crate: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let plugin = name.studly();
    let (snake, kebab) = (plugin.snake(), plugin.kebab());
    let project = Project { base };
    let krate = Crate::read(base);
    let user_module = krate.find("User").map_or("crate::models", |user| user.module.as_str());
    let test = format!("tests/{snake}_plugin.rs");
    let values = [
        ("plugin", plugin.as_str()),
        ("title", &plugin.headline()),
        ("id", &kebab),
        ("snake", &snake),
        ("env", &snake.to_uppercase()),
        ("crate", &snake),
        ("crate_name", &kebab),
        ("user", "User"),
        ("user_module", user_module),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("laravel", laravel::VERSION),
    ];

    let (written, path) = match as_crate {
        false => (
            vec![format!("src/admin/plugins/{snake}.rs")],
            format!("app::admin::plugins::{plugin}"),
        ),
        true => (
            vec![
                format!("packages/{kebab}/Cargo.toml"),
                format!("packages/{kebab}/src/lib.rs"),
            ],
            format!("{snake}::{plugin}"),
        ),
    };
    for file in written.iter().chain([&test]) {
        project.refuse_existing(file, force)?;
    }

    let stubs: &[&str] = match as_crate {
        false => &["plugin.rs.stub"],
        true => &["plugin.crate.toml.stub", "plugin.crate.rs.stub"],
    };
    let mut notes = Vec::new();
    for (file, stub) in written.iter().zip(stubs) {
        project.write(file, &render(&project.stub(stub), &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    let uses = format!(
        "use {}::User;\nuse {path};\nuse {};\nuse halogen::testing::assert_plugin_conforms;",
        user_module.replacen("crate", "app", 1),
        renderer.path,
    );
    let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
    project.write(
        &test,
        &render(
            &project.stub("plugin.test.rs.stub"),
            &[&values[..], &[("uses", &uses), ("renderer", renderer_name)]].concat(),
        ),
    )?;
    notes.push(Note::Done(format!("Created {test}.")));

    let admin = "src/admin/mod.rs";
    match as_crate {
        false => {
            let plugins = "src/admin/plugins/mod.rs";
            let source = project.read(plugins).unwrap_or_default();
            project.write(plugins, &edit::add_module(&source, &snake, &plugin))?;
            let call = format!(".plugin::<plugins::{plugin}>()");
            match project.read(admin) {
                Ok(source) => {
                    let declared = edit::add_public_module(&source, "plugins");
                    match edit::add_to_panel(&declared, &call) {
                        Some(edited) => {
                            project.write(admin, &edited)?;
                            notes.push(Note::Done(format!("Added {plugin} to the panel in {admin}.")));
                        }
                        None => {
                            project.write(admin, &declared)?;
                            notes.push(Note::Snippet(format!("Add the plugin to the panel in {admin}"), call));
                        }
                    }
                }
                Err(_) => notes.push(Note::Snippet("Add the plugin to the panel".into(), call)),
            }
        }
        true => {
            notes.push(Note::Snippet(
                "Add the crate to the application".into(),
                format!("cargo add --path packages/{kebab}"),
            ));
            notes.push(Note::Snippet(
                "Discover its config section from its provider, in `with_providers` of src/app.rs".into(),
                format!("providers.add({snake}::{plugin}ServiceProvider);"),
            ));
            notes.push(Note::Snippet(
                format!("Add the plugin to the panel in {admin}"),
                format!(".plugin::<{path}>()"),
            ));
        }
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::renderer::fixture::Fixture;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-plugin-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write("rustfmt.toml", "max_width = 120\n");
            scratch.write("src/lib.rs", "pub mod admin;\npub mod models;\n");
            scratch.write(
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .resource::<resources::UserResource>()\n}\n",
            );
            scratch.write("src/models/mod.rs", "mod user;\n\npub use user::User;\n");
            scratch.write(
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n}\n",
            );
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
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_plugin_of_the_application_joins_the_panel_and_is_tested() {
        let project = Scratch::new("app");

        let renderer = PanelRenderer::of::<Fixture>();
        make(&project.0, &renderer, "redirects", false, false).unwrap();

        let plugin = project.read("src/admin/plugins/redirects.rs");
        assert!(plugin.contains("use crate::models::User;"), "{plugin}");
        assert!(plugin.contains("pub struct RedirectsConfig {}"), "{plugin}");
        assert!(plugin.contains("impl Plugin<User> for Redirects {"), "{plugin}");
        assert!(plugin.contains(r#"const ID: &'static str = "redirects";"#), "{plugin}");
        assert_eq!(
            project.read("src/admin/plugins/mod.rs"),
            "mod redirects;\n\npub use redirects::Redirects;\n"
        );
        let admin = project.read("src/admin/mod.rs");
        assert!(admin.contains("pub mod plugins;"), "{admin}");
        assert!(
            admin
                .contains("        .resource::<resources::UserResource>()\n        .plugin::<plugins::Redirects>()\n}"),
            "{admin}"
        );
        assert_eq!(
            project.read("tests/redirects_plugin.rs"),
            "//! The Redirects plugin conforms to the panel's plugin contract, which the panel's boot checks.\n\nuse \
             app::admin::plugins::Redirects;\nuse app::models::User;\nuse \
             halogen::testing::assert_plugin_conforms;\nuse support::renderer::Fixture;\n\n#[test]\nfn \
             redirects_conforms() {\n    assert_plugin_conforms::<User, Redirects, Fixture>();\n}\n"
        );
        assert_eq!(
            make(&project.0, &renderer, "Redirects", false, false).unwrap_err(),
            "src/admin/plugins/redirects.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_plugin_crate_discovers_its_section_and_serves_any_panel() {
        let project = Scratch::new("crate");

        let notes = make(&project.0, &PanelRenderer::of::<Fixture>(), "LinkChecker", true, false).unwrap();

        let manifest = project.read("packages/link-checker/Cargo.toml");
        assert!(manifest.contains("name = \"link-checker\""), "{manifest}");
        assert!(
            manifest.contains(&format!("halogen = \"{}\"", env!("CARGO_PKG_VERSION"))),
            "{manifest}"
        );
        assert!(
            manifest.contains(&format!(
                "laravel-rust = {{ version = \"{}\", default-features = false }}",
                laravel::VERSION
            )),
            "{manifest}"
        );
        let lib = project.read("packages/link-checker/src/lib.rs");
        assert!(
            lib.contains("impl ServiceProvider for LinkCheckerServiceProvider {"),
            "{lib}"
        );
        assert!(
            lib.contains("config.discover(env!(\"CARGO_CRATE_NAME\"), env);"),
            "{lib}"
        );
        assert!(lib.contains("impl<U> Plugin<U> for LinkChecker {"), "{lib}");
        assert!(lib.contains(r#"const ID: &'static str = "link-checker";"#), "{lib}");
        let test = project.read("tests/link_checker_plugin.rs");
        assert!(test.contains("use link_checker::LinkChecker;"), "{test}");
        assert!(!project.0.join("src/admin/plugins").exists());
        assert!(!project.read("src/admin/mod.rs").contains("plugin"));
        assert!(notes.contains(&Note::Snippet(
            "Add the crate to the application".into(),
            "cargo add --path packages/link-checker".into()
        )));
    }
}
