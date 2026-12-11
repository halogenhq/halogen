use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::model::Crate;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// Create a plugin of the panel, with its asset module, for the panel's renderer or with `--element`
/// as custom elements, and the test that it conforms with the panel's renderer: in the application,
/// or with `--crate`, as a library crate of its own under `packages/`.
#[command("make:halogen-plugin")]
pub(super) async fn make_plugin(
    renderer: Inject<PanelRenderer>,
    /// The plugin, such as `Redirects`.
    name: String,
    /// Make the plugin a library crate under `packages/`, for other applications to install.
    #[arg(long = "crate")]
    as_crate: bool,
    /// Write the plugin's asset module as custom elements, which every renderer hosts, with a render
    /// hook's notice, rather than for the panel's renderer.
    #[arg(long)]
    element: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-plugin")
        .and_then(|()| make(&base, &renderer, &name, as_crate, element, flags.force));
    report(console, made)
}

/// Writes the plugin under the project at `base`, in `src/admin/plugins/<name>.rs` or, `as_crate`, in
/// `packages/<name>`, with its asset module in the `dist` directory beside it, for `renderer` or, with
/// `element`, as custom elements, and `tests/<name>_plugin.rs`, which checks that it conforms with
/// `renderer`.
pub(crate) fn make(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    as_crate: bool,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let plugin = name.studly();
    let (snake, kebab, title) = (plugin.snake(), plugin.kebab(), plugin.headline());
    let project = Project { base };
    let krate = Crate::read(base);
    let user_module = krate.find("User").map_or("crate::models", |user| user.module.as_str());
    let test = format!("tests/{snake}_plugin.rs");
    // The directory that the plugin embeds, by the path that `laravel::embed!` takes, from the crate's root.
    let (embedded, dist) = match as_crate {
        false => (
            format!("src/admin/plugins/{snake}/dist"),
            format!("src/admin/plugins/{snake}/dist"),
        ),
        true => ("dist".to_owned(), format!("packages/{kebab}/dist")),
    };
    let module = format!("{dist}/{kebab}.js");
    let notice = format!("{dist}/{kebab}-notice.js");
    // The notice's props schema sits beside the host's components, where its types import it from.
    let props_schema = match as_crate {
        false => format!("resources/js/halogen/{kebab}-notice.schema.json"),
        true => format!("packages/{kebab}/resources/js/halogen/{kebab}-notice.schema.json"),
    };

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
    let element_files = [&notice, &props_schema];
    for file in written
        .iter()
        .chain([&test, &module])
        .chain(element.then_some(element_files).into_iter().flatten())
    {
        project.refuse_existing(file, force)?;
    }

    let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
    let (target, mut halogen) = match element {
        true => (
            "CustomElements",
            vec!["AssetModule", "CustomElements", "HookComponent", "RenderHook"],
        ),
        false => (renderer.path, vec!["AssetModule"]),
    };
    // A crate's plugin serves any panel, whatever its ID type.
    match as_crate {
        true => halogen.extend(["Panel", "PanelId", "Plugin"]),
        false => halogen.extend(["Panel", "Plugin"]),
    }
    let mut uses = vec![format!("use halogen::{{{}}};", halogen.join(", "))];
    match as_crate {
        false => uses.push("use laravel::config::Section;".into()),
        true => uses.extend([
            "use laravel::auth::Authenticatable;".into(),
            "use laravel::config::{Config, Env, Section};".into(),
        ]),
    }
    uses.push("use laravel::embed::Embedded;".into());
    if as_crate {
        uses.push("use laravel::foundation::ServiceProvider;".into());
    }
    if element || as_crate {
        uses.push("use serde::Serialize;".into());
    }
    // The plugin and its module say the schema version that its bundle is built for, this Halogen's.
    let schema = crate::schema::VERSION.to_string();
    let (register, components) = match element {
        true => (
            format!(
                "\n            .render_hook::<{plugin}Notice>(RenderHook::SidebarNavEnd, {plugin}NoticeProps {{}})\n            \
                 .asset_module(\n                AssetModule::embedded::<{target}>(\"{kebab}\", BUNDLE, \"{kebab}.js\")\n                    \
                 .components([{plugin}Notice::COMPONENT])\n                    .schema({schema}),\n            )"
            ),
            format!(
                "\n/// What `{plugin}Notice` receives as `props`, which\n/// \
                 `resources/js/halogen/{kebab}-notice.schema.json` describes.\n#[derive(Serialize)]\n#[serde(\
                 rename_all = \"camelCase\")]\npub struct {plugin}NoticeProps {{}}\n\n/// The {title} plugin's notice at \
                 the end of the sidebar's navigation, a custom element of the plugin's\n/// module, which every \
                 renderer hosts.\npub struct {plugin}Notice;\n\nimpl HookComponent for {plugin}Notice {{\n    const \
                 COMPONENT: &'static str = \"{plugin}Notice\";\n    type Props = {plugin}NoticeProps;\n}}\n"
            ),
        ),
        false => (
            format!(
                "\n            .asset_module(AssetModule::embedded::<{target}>(\"{kebab}\", BUNDLE, \"{kebab}.js\").schema({schema}))"
            ),
            String::new(),
        ),
    };
    let uses = uses.join("\n");
    let values = [
        ("plugin", plugin.as_str()),
        ("title", &title),
        ("id", &kebab),
        ("snake", &snake),
        ("env", &snake.to_uppercase()),
        ("crate", &snake),
        ("crate_name", &kebab),
        ("user", "User"),
        ("user_module", user_module),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("laravel", laravel::VERSION),
        ("uses", &uses),
        ("dist", &embedded),
        ("register", &register),
        ("schema", &schema),
        ("components", &components),
    ];

    let stubs: &[&str] = match as_crate {
        false => &["plugin.rs.stub"],
        true => &["plugin.crate.toml.stub", "plugin.crate.rs.stub"],
    };
    let mut notes = Vec::new();
    for (file, stub) in written.iter().zip(stubs) {
        project.write(file, &render(&project.stub(stub), &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    write_module(
        &project,
        &module,
        &notice,
        &props_schema,
        &plugin,
        &title,
        &kebab,
        element,
        renderer,
    )?;
    notes.push(Note::Done(format!("Created {module}.")));
    if element {
        notes.push(Note::Done(format!("Created {notice}.")));
        notes.push(Note::Done(format!("Created {props_schema}.")));
    }
    let uses = format!(
        "use {}::User;\nuse {path};\nuse {};\nuse halogen::testing::assert_plugin_conforms;",
        user_module.replacen("crate", "app", 1),
        renderer.path,
    );
    let values: Vec<_> = values
        .into_iter()
        .filter(|(key, _)| *key != "uses")
        .chain([("uses", uses.as_str()), ("renderer", renderer_name)])
        .collect();
    project.write(&test, &render(&project.stub("plugin.test.rs.stub"), &values))?;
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
            // The renderer's crate, by the name its path starts with, which `cargo add` translates to the
            // package's own, whichever of `-` and `_` it is spelt with.
            if !element {
                let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
                notes.push(Note::Snippet(
                    "Add the panel's renderer, which the plugin's asset module is built for, to the crate".into(),
                    format!("cargo add --manifest-path packages/{kebab}/Cargo.toml {renderer_crate}"),
                ));
            }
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
    if !element {
        notes.push(Note::Warn(format!(
            "Build the plugin's components for {renderer_name} into {dist}, register each in {module} with \
             `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.components([..])`."
        )));
    }
    Ok(notes)
}

/// Writes the plugin's asset module at `module`, which registers nothing yet for the panel's
/// `renderer`, or with `element`, registers the render hook's notice, the custom element at `notice`
/// whose props `schema` describes.
#[expect(clippy::too_many_arguments, reason = "the plugin's names and files, each one value")]
fn write_module(
    project: &Project,
    module: &str,
    notice: &str,
    schema: &str,
    plugin: &str,
    title: &str,
    kebab: &str,
    element: bool,
    renderer: &PanelRenderer,
) -> Result<(), String> {
    let header = format!(
        "// The {title} plugin's asset module, which the plugin embeds with the files it imports, and which the panel \
         serves\n// at `/vendor/{kebab}/`."
    );
    if !element {
        let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
        return project.write(
            module,
            &format!(
                "{header} Built for the panel's renderer, {renderer_name}, it registers each component that the \
                 plugin renders\n// with `registerHalogenComponent` from `@halogenhq/core/registry`.\n"
            ),
        );
    }
    project.write(
        module,
        &format!(
            "{header} A plain ES module that imports no framework, so that the plugin runs on\n// whatever renderer \
             draws the panel, which loads each element's module the first time a page shows it.\nimport {{ \
             registerHalogenElement }} from '@halogenhq/core/registry';\n\nregisterHalogenElement('{plugin}Notice', \
             '{kebab}-notice', () => import('./{kebab}-notice.js'));\n"
        ),
    )?;
    let types = match module.starts_with("packages/") {
        true => format!("../resources/js/halogen/{kebab}-notice.schema"),
        false => format!("../../../../../resources/js/halogen/{kebab}-notice.schema"),
    };
    let tag = format!("{kebab}-notice");
    let name = format!("{plugin}Notice");
    let props = format!("{plugin}NoticeProps");
    project.write(
        schema,
        &render(
            &project.stub("component.schema.json.stub"),
            &[("name", &name), ("props", &props)],
        ),
    )?;
    project.write(
        notice,
        &render(
            &project.stub("element.hook.js.stub"),
            &[
                ("name", &name),
                ("tag", &tag),
                ("types", &types),
                ("props", &props),
                ("title", title),
            ],
        ),
    )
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
        make(&project.0, &renderer, "redirects", false, false, false).unwrap();

        let plugin = project.read("src/admin/plugins/redirects.rs");
        assert!(plugin.contains("use crate::models::User;"), "{plugin}");
        assert!(plugin.contains("pub struct RedirectsConfig {}"), "{plugin}");
        assert!(plugin.contains("impl Plugin<User> for Redirects {"), "{plugin}");
        assert!(plugin.contains(r#"const ID: &'static str = "redirects";"#), "{plugin}");
        // Its asset module, for the panel's renderer, which it embeds.
        assert!(
            plugin.contains(r#"const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/redirects/dist");"#),
            "{plugin}"
        );
        assert!(
            plugin.contains(
                "        panel.asset_module(\n            AssetModule::embedded::<support::renderer::Fixture>(\"redirects\", BUNDLE, \
                 \"redirects.js\").schema(1),\n        )\n"
            ),
            "{plugin}"
        );
        let module = project.read("src/admin/plugins/redirects/dist/redirects.js");
        assert!(module.contains("Built for the panel's renderer, Fixture,"), "{module}");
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
            make(&project.0, &renderer, "Redirects", false, false, false).unwrap_err(),
            "src/admin/plugins/redirects.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_plugin_crate_discovers_its_section_and_serves_any_panel() {
        let project = Scratch::new("crate");

        let notes = make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "LinkChecker",
            true,
            false,
            false,
        )
        .unwrap();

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
        assert!(
            lib.contains("impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for LinkChecker {"),
            "{lib}"
        );
        assert!(
            lib.contains(r#"const BUNDLE: Embedded = laravel::embed!("dist");"#),
            "{lib}"
        );
        assert!(project.0.join("packages/link-checker/dist/link-checker.js").exists());
        assert!(lib.contains(r#"const ID: &'static str = "link-checker";"#), "{lib}");
        let test = project.read("tests/link_checker_plugin.rs");
        assert!(test.contains("use link_checker::LinkChecker;"), "{test}");
        assert!(!project.0.join("src/admin/plugins").exists());
        assert!(!project.read("src/admin/mod.rs").contains("plugin"));
        // The asset module targets the panel's renderer, whose crate the plugin's crate adds.
        assert!(!manifest.contains("support"), "{manifest}");
        assert!(notes.contains(&Note::Snippet(
            "Add the panel's renderer, which the plugin's asset module is built for, to the crate".into(),
            "cargo add --manifest-path packages/link-checker/Cargo.toml support".into()
        )));
        assert!(notes.contains(&Note::Snippet(
            "Add the crate to the application".into(),
            "cargo add --path packages/link-checker".into()
        )));
    }

    #[test]
    fn an_element_plugin_keeps_a_components_props_schema_of_its_notices_name() {
        let project = Scratch::new("notice-schema-collision");
        project.write(
            "resources/js/halogen/reports-notice.schema.json",
            r#"{ "title": "ReportsNoticeProps" }"#,
        );
        let renderer = PanelRenderer::of::<Fixture>();

        assert_eq!(
            make(&project.0, &renderer, "Reports", false, true, false).unwrap_err(),
            "resources/js/halogen/reports-notice.schema.json already exists. Pass --force to overwrite it."
        );
        assert!(!project.0.join("src/admin/plugins/reports.rs").exists());
        assert_eq!(
            project.read("resources/js/halogen/reports-notice.schema.json"),
            r#"{ "title": "ReportsNoticeProps" }"#
        );
    }

    #[test]
    fn an_element_plugin_runs_on_every_renderer_with_its_notice() {
        let project = Scratch::new("element");

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = make(&project.0, &renderer, "LinkChecker", false, true, false).unwrap();

        let plugin = project.read("src/admin/plugins/link_checker.rs");
        assert!(
            plugin.starts_with(
                "use halogen::{AssetModule, CustomElements, HookComponent, Panel, Plugin, RenderHook};\nuse \
                 laravel::config::Section;\nuse laravel::embed::Embedded;\nuse serde::Serialize;\n\nuse \
                 crate::models::User;\n"
            ),
            "{plugin}"
        );
        assert!(
            plugin.contains(".render_hook::<LinkCheckerNotice>(RenderHook::SidebarNavEnd, LinkCheckerNoticeProps {})"),
            "{plugin}"
        );
        assert!(
            plugin.contains(r#"AssetModule::embedded::<CustomElements>("link-checker", BUNDLE, "link-checker.js")"#),
            "{plugin}"
        );
        assert!(
            plugin.contains(".components([LinkCheckerNotice::COMPONENT])"),
            "{plugin}"
        );
        assert!(
            plugin.contains("impl HookComponent for LinkCheckerNotice {"),
            "{plugin}"
        );
        assert!(
            project
                .read("resources/js/halogen/link-checker-notice.schema.json")
                .contains(r#""title": "LinkCheckerNoticeProps""#)
        );
        let dist = "src/admin/plugins/link_checker/dist";
        let module = project.read(&format!("{dist}/link-checker.js"));
        assert!(
            module.ends_with(
                "import { registerHalogenElement } from '@halogenhq/core/registry';\n\n\
                 registerHalogenElement('LinkCheckerNotice', 'link-checker-notice', () => \
                 import('./link-checker-notice.js'));\n"
            ),
            "{module}"
        );
        let notice = project.read(&format!("{dist}/link-checker-notice.js"));
        assert!(
            notice.contains("class LinkCheckerNotice extends HTMLElement {"),
            "{notice}"
        );
        assert!(
            notice.contains(
                "HalogenHookElement<import('../../../../../resources/js/halogen/link-checker-notice.schema').\
                 LinkCheckerNoticeProps>"
            ),
            "{notice}"
        );
        assert!(
            notice.ends_with("customElements.define('link-checker-notice', LinkCheckerNotice);\n"),
            "{notice}"
        );
        assert!(!notice.contains("{{"), "{notice}");
        // It conforms on the panel's renderer, as on any.
        assert!(
            project
                .read("tests/link_checker_plugin.rs")
                .contains("assert_plugin_conforms::<User, LinkChecker, Fixture>();")
        );
        assert!(!notes.iter().any(|note| matches!(note, Note::Warn(_))), "{notes:?}");

        let notes = make(&project.0, &renderer, "Shop", true, true, false).unwrap();
        let lib = project.read("packages/shop/src/lib.rs");
        assert!(lib.contains("impl HookComponent for ShopNotice {"), "{lib}");
        assert!(
            project
                .read("packages/shop/dist/shop-notice.js")
                .contains("import('../resources/js/halogen/shop-notice.schema').ShopNoticeProps")
        );
        assert!(
            project
                .read("packages/shop/resources/js/halogen/shop-notice.schema.json")
                .contains(r#""title": "ShopNoticeProps""#)
        );
        assert!(notes.contains(&Note::Done("Created packages/shop/dist/shop-notice.js.".into())));
        // Its custom elements run on every renderer, so it needs none.
        assert!(
            !notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains("--manifest-path"))),
            "{notes:?}"
        );
    }
}
