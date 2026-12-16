use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;
use laravel::time::Timestamp;

use super::make_component::{ModuleBuild, imported_packages, vite_config};
use super::model::Crate;
use super::project::{Flags, Note, PANEL, Project, report};
use super::stub::Uses;
use crate::renderer::PanelRenderer;

/// The minor version of Halogen that a crate is written for, such as `0.3`.
pub(super) const HALOGEN_MINOR: &str = concat!(env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"));

/// The packages that a plugin's element cases run on, as `@halogenhq/conformance`'s plugin entry
/// documents them.
const ELEMENT_CASES_PACKAGES: &str =
    "@halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom";

/// Create a plugin of the panel, with its asset module, for the panel's renderer or with `--element`
/// as custom elements: in the application, with the test that it conforms with the panel's renderer,
/// or with `--crate`, as a crate of its own under `packages/` that publishes as it is, and with
/// `--migration`, its table on every engine.
#[command("make:halogen-plugin")]
pub(super) async fn make_plugin(
    renderer: Inject<PanelRenderer>,
    /// The plugin, such as `Redirects`.
    name: String,
    /// Make the plugin a crate under `packages/`, with its tests, CI and release workflows, for other
    /// applications to install.
    #[arg(long = "crate")]
    as_crate: bool,
    /// With `--crate`, the vendor of a community plugin, which names the crate
    /// `<vendor>-halogen-<name>` rather than `halogen-<name>`.
    #[arg(long, requires = "as_crate")]
    vendor: Option<String>,
    /// With `--crate`, the URL of the crate's repository, which its manifest names.
    #[arg(long, requires = "as_crate")]
    repository: Option<String>,
    /// With `--crate`, a migration of the plugin's own table, which the plugin registers, and CI that
    /// runs the tests on SQLite, PostgreSQL, MySQL and MariaDB.
    #[arg(long, requires = "as_crate")]
    migration: bool,
    /// Write the plugin's asset module as custom elements, which every renderer hosts, with a render
    /// hook's notice, rather than for the panel's renderer.
    #[arg(long)]
    element: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let options = as_crate.then_some(CrateOptions {
        vendor: vendor.as_deref(),
        repository: repository.as_deref(),
        migration,
    });
    let made = flags
        .without_model("make:halogen-plugin")
        .and_then(|()| make(&base, &renderer, &name, options.as_ref(), element, flags.force));
    report(console, made)
}

/// What `--crate` names: the vendor of a community plugin, the crate's repository, and whether the
/// crate brings a table of its own.
#[derive(Debug, Default)]
pub(crate) struct CrateOptions<'a> {
    pub(crate) vendor: Option<&'a str>,
    pub(crate) repository: Option<&'a str>,
    pub(crate) migration: bool,
}

/// Writes the plugin under the project at `base`, for `renderer` or, with `element`, as custom
/// elements: in `src/admin/plugins/<name>.rs`, with its asset module in the `dist` directory beside
/// it and `tests/<name>_plugin.rs`, which checks that it conforms with `renderer`, or with `as_crate`,
/// as the crate `packages/halogen-<name>`.
pub(crate) fn make(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    as_crate: Option<&CrateOptions>,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let project = Project { base };
    match as_crate {
        None => make_in_application(&project, renderer, name, element, force),
        Some(options) => make_crate(&project, renderer, name, options, element, force),
    }
}

/// A plugin's names, and the renderer that its asset module is for.
struct Plugin<'a> {
    /// Its type, such as `LinkChecker`.
    name: String,
    title: String,
    snake: String,
    kebab: String,
    /// The variable prefix of its settings, such as `LINK_CHECKER`.
    env: String,
    /// Its ID, which names the namespace that the panel serves its files under, `/vendor/{id}/`.
    id: String,
    /// Its asset module's file, such as `link-checker.js`.
    module: String,
    /// The schema version that its bundle is built for, this Halogen's.
    schema: String,
    renderer: &'a PanelRenderer,
    /// Whether the module registers custom elements, rather than the renderer's components.
    element: bool,
}

impl<'a> Plugin<'a> {
    /// The plugin that the command names, whose ID is its name in kebab case.
    fn named(name: &str, renderer: &'a PanelRenderer, element: bool) -> Self {
        let name = name.studly();
        let (snake, kebab) = (name.snake(), name.kebab());
        Self {
            title: name.headline(),
            env: snake.to_uppercase(),
            id: kebab.clone(),
            module: format!("{kebab}.js"),
            schema: crate::schema::VERSION.to_string(),
            name,
            snake,
            kebab,
            renderer,
            element,
        }
    }

    /// What each template of the plugin may name.
    fn values(&self) -> [(&str, &str); 10] {
        [
            ("plugin", &self.name),
            ("title", &self.title),
            ("snake", &self.snake),
            ("kebab", &self.kebab),
            ("env", &self.env),
            ("id", &self.id),
            ("module", &self.module),
            ("schema", &self.schema),
            ("renderer", self.renderer.path),
            ("renderer_name", last_segment(self.renderer.path)),
        ]
    }

    /// What the plugin's source imports, beside what its kind of crate does.
    fn uses(&self) -> Uses {
        let mut uses = Uses::default();
        for item in ["AssetModule", "Panel", "Plugin"] {
            uses.add("halogen", item);
        }
        uses.add("laravel::config", "Section");
        uses.add("laravel::embed", "Embedded");
        if self.element {
            for item in ["CustomElements", "HookComponent", "RenderHook"] {
                uses.add("halogen", item);
            }
            uses.add("serde", "Serialize");
        }
        uses
    }

    /// The calls of `fn register` that load its module, and the types of the notice that they render.
    fn parts(&self, project: &Project) -> (String, String) {
        let values = self.values();
        if self.element {
            (
                format!("\n{}", part(project, "plugin.register.element.rs.stub", &values)),
                format!("\n{}", project.render("plugin.notice.rs.stub", &values)),
            )
        } else {
            (
                format!("\n{}", part(project, "plugin.register.rs.stub", &values)),
                String::new(),
            )
        }
    }

    /// Writes its asset module at `files.module`, which registers nothing yet for the panel's renderer,
    /// or, as custom elements, the render hook's notice beside it and the schema of its props.
    fn write_module(&self, project: &Project, files: &ModuleFiles, notes: &mut Vec<Note>) -> Result<(), String> {
        let stub = if self.element {
            "plugin.module.element.js.stub"
        } else {
            "plugin.module.js.stub"
        };
        project.write(&files.module, &project.render(stub, &self.values()))?;
        notes.push(Note::Done(format!("Created {}.", files.module)));
        if !self.element {
            return Ok(());
        }
        let name = format!("{}Notice", self.name);
        let values = [
            ("name", name.as_str()),
            ("props", &format!("{name}Props")),
            ("tag", &format!("{}-notice", self.kebab)),
            ("types", files.types),
            ("title", &self.title),
        ];
        project.write(&files.notice, &project.render("element.hook.js.stub", &values))?;
        notes.push(Note::Done(format!("Created {}.", files.notice)));
        project.write(&files.schema, &project.render("component.schema.json.stub", &values))?;
        notes.push(Note::Done(format!("Created {}.", files.schema)));
        Ok(())
    }
}

/// Where a plugin's asset module goes, and the notice of its custom elements.
struct ModuleFiles<'a> {
    module: String,
    notice: String,
    /// The schema of the notice's props, and its types' path from the notice.
    schema: String,
    types: &'a str,
}

/// The template `name` without its last line break, for a place whose line goes on.
fn part(project: &Project, name: &str, values: &[(&str, &str)]) -> String {
    project.render(name, values).trim_end().to_owned()
}

/// The type that a path such as `my_renderer::Renderer` names.
pub(super) fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// Writes the plugin in `src/admin/plugins/<name>.rs`, adds it to the panel, and writes its test.
fn make_in_application(
    project: &Project,
    renderer: &PanelRenderer,
    name: &str,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let plugin = Plugin::named(name, renderer, element);
    let Plugin {
        name,
        snake,
        kebab,
        module,
        ..
    } = &plugin;
    let krate = Crate::read(project.base);
    let user_module = krate.user_module();
    let file = format!("src/admin/plugins/{snake}.rs");
    let test = format!("tests/{snake}_plugin.rs");
    // The directory that the plugin embeds, by the path that `laravel::embed!` takes, from the crate's root.
    let dist = format!("src/admin/plugins/{snake}/dist");
    // The notice's props schema sits beside the host's components, where its types import it from.
    let files = ModuleFiles {
        module: format!("{dist}/{module}"),
        notice: format!("{dist}/{kebab}-notice.js"),
        schema: format!("resources/js/halogen/{kebab}-notice.schema.json"),
        types: &format!("../../../../../resources/js/halogen/{kebab}-notice.schema"),
    };
    let mut written = vec![&file, &test, &files.module];
    if element {
        written.extend([&files.notice, &files.schema]);
    }
    for path in written {
        project.refuse_existing(path, force)?;
    }

    let uses = plugin.uses().lines();
    let (register, components) = plugin.parts(project);
    let values = [
        &plugin.values()[..],
        &[
            ("uses", uses.as_str()),
            ("user", "User"),
            ("user_module", user_module),
            ("dist", &dist),
            ("register", &register),
            ("components", &components),
        ],
    ]
    .concat();
    project.write(&file, &project.render("plugin.rs.stub", &values))?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];
    plugin.write_module(project, &files, &mut notes)?;

    let (renderer_module, renderer_name) = renderer.path.rsplit_once("::").unwrap_or(("crate", renderer.path));
    let mut uses = Uses::default();
    uses.add("app::admin::plugins", name);
    uses.add(&user_module.replacen("crate::", "app::", 1), "User");
    uses.add("halogen::testing", "assert_plugin_conforms");
    uses.add(renderer_module, renderer_name);
    let uses = uses.lines();
    let values = [&plugin.values()[..], &[("uses", uses.as_str()), ("user", "User")]].concat();
    project.write(&test, &project.render("plugin.test.rs.stub", &values))?;
    notes.push(Note::Done(format!("Created {test}.")));

    project.export("src/admin/plugins/mod.rs", snake, &[name], &mut notes)?;
    let call = format!(".plugin::<plugins::{name}>()");
    project.add_to_panel(PANEL, "plugins", "plugin", name, &call, &mut notes)?;
    if !element {
        notes.push(Note::Warn(format!(
            "Build the plugin's components for {renderer_name} into {dist}, register each in {} with \
             `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.components([..])`.",
            files.module
        )));
    }
    Ok(notes)
}

/// Writes the plugin as the crate `packages/<crate>`, which publishes as it is: its manifest, source,
/// tests, README, changelog, licences, CI and release workflows, its asset module in `dist`, and for
/// the panel's renderer, the build of that module from the renderer's template, or with `element`,
/// its custom elements and their cases of the element contract.
fn make_crate(
    project: &Project,
    renderer: &PanelRenderer,
    name: &str,
    options: &CrateOptions,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let mut plugin = Plugin::named(name, renderer, element);
    // An official plugin is `halogen-<name>`, a community plugin `<vendor>-halogen-<name>`, and the
    // plugin's ID and namespace are the crate's name without `halogen-`, which keeps `/vendor/{id}/`
    // unique.
    let crate_name = match options.vendor {
        Some(vendor) => format!("{}-halogen-{}", vendor.kebab(), plugin.kebab),
        None => format!("halogen-{}", plugin.kebab),
    };
    plugin.id = crate_name.strip_prefix("halogen-").unwrap_or(&crate_name).to_owned();
    let Plugin {
        name,
        snake,
        kebab,
        module,
        ..
    } = &plugin;
    let lib = crate_name.replace('-', "_");
    let root = format!("packages/{crate_name}");
    let path = |file: &str| format!("{root}/{file}");
    let entry = format!("resources/js/{kebab}.ts");
    let (vite, entry_file) = (path("vite.config.ts"), path(&entry));
    let files = ModuleFiles {
        module: path(&format!("dist/{module}")),
        notice: path(&format!("dist/{kebab}-notice.js")),
        schema: path(&format!("resources/js/halogen/{kebab}-notice.schema.json")),
        types: &format!("../resources/js/halogen/{kebab}-notice.schema"),
    };

    let mut templates = vec![
        (path("Cargo.toml"), "plugin.crate.toml.stub"),
        (path("src/lib.rs"), "plugin.crate.rs.stub"),
        (path("tests/plugin.rs"), "plugin.crate.test.rs.stub"),
        (path("README.md"), "plugin.crate.readme.md.stub"),
        (path("CHANGELOG.md"), "plugin.crate.changelog.md.stub"),
        (path("LICENSE-MIT"), "plugin.crate.license-mit.stub"),
        (path("LICENSE-APACHE"), "plugin.crate.license-apache.stub"),
        (path(".gitignore"), "plugin.crate.gitignore.stub"),
        (path(".github/dependabot.yml"), "plugin.crate.dependabot.yml.stub"),
        (path(".github/workflows/ci.yml"), "plugin.crate.ci.yml.stub"),
        (
            path(".github/workflows/compatibility.yml"),
            "plugin.crate.compatibility.yml.stub",
        ),
        (path(".github/workflows/release.yml"), "plugin.crate.release.yml.stub"),
        (path("package.json"), "plugin.crate.package.json.stub"),
    ];
    if element {
        templates.push((path("tests/elements.test.ts"), "plugin.crate.elements.test.ts.stub"));
    }
    if options.migration {
        templates.push((path("build.rs"), "plugin.crate.build.rs.stub"));
        templates.push((migration_file(project, &root, snake), "plugin.crate.migration.rs.stub"));
    }
    let assets = if element {
        [&files.module, &files.notice, &files.schema]
    } else {
        [&files.module, &vite, &entry_file]
    };
    for file in templates.iter().map(|(file, _)| file).chain(assets) {
        project.refuse_existing(file, force)?;
    }

    let mut uses = plugin.uses();
    // A crate's plugin serves any panel, whatever its ID type.
    uses.add("halogen", "PanelId");
    uses.add("halogen", "PanelUser");
    uses.add("laravel::config", "Config");
    uses.add("laravel::config", "Env");
    uses.add("laravel::foundation", "Providers");
    uses.add("laravel::foundation", "ServiceProvider");
    if options.migration {
        uses.add("laravel::container", "Registrar");
    }
    let uses = uses.lines();
    let (register, components) = plugin.parts(project);
    let repository = options
        .repository
        .map(|url| format!("\nrepository = \"{url}\""))
        .unwrap_or_default();
    let frontend = Frontend::of(project, &plugin);
    let database = Database::of(project, &plugin, options.migration);
    // The check runs on every renderer by default, which custom elements take.
    let renderers = if element {
        String::new()
    } else {
        format!("\n      renderers: {}", renderer.id())
    };
    let values = [
        &plugin.values()[..],
        &[
            ("uses", uses.as_str()),
            ("dist", "dist"),
            ("register", &register),
            ("components", &components),
            ("crate_name", &crate_name),
            ("lib", &lib),
            ("table", snake),
            ("halogen", env!("CARGO_PKG_VERSION")),
            ("halogen_minor", HALOGEN_MINOR),
            ("laravel", laravel::VERSION),
            ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
            ("repository", &repository),
            ("serde", frontend.serde),
            ("scripts", &frontend.scripts),
            ("frontend_steps", &frontend.steps),
            ("bundle_check", frontend.bundle_check),
            ("bundle_files", &frontend.bundle_files),
            ("readme_frontend", &frontend.readme),
            ("renderers", &renderers),
            ("test_job", &database.test_job),
            ("include_note", database.include_note),
            ("include_database", database.include),
            ("mysql_driver", database.mysql_driver),
            ("migrations", &database.migrations),
            ("register_migrations", &database.register_migrations),
            ("readme_database", &database.readme),
            ("readme_drivers", database.readme_drivers),
            ("readme_engines", &database.readme_engines),
        ],
    ]
    .concat();

    let mut notes = Vec::new();
    for (file, stub) in &templates {
        project.write(file, &project.render(stub, &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    plugin.write_module(project, &files, &mut notes)?;
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let renderer_name = last_segment(renderer.path);
    let manifest = path("Cargo.toml");
    if element {
        notes.push(Note::Snippet(
            "Add the panel's renderer, which the plugin's tests check it on, to the crate".into(),
            format!("cargo add --dev --manifest-path {manifest} {renderer_crate}"),
        ));
        notes.push(Note::Snippet(
            "Install the packages of the element cases, then run them".into(),
            format!("cd {root}\nnpm install --save-dev {ELEMENT_CASES_PACKAGES}\nnpm test"),
        ));
    } else {
        let config = vite_config(
            project,
            renderer,
            &ModuleBuild {
                entry: &entry,
                out_dir: "dist",
                file_name: module,
                build_script: "build",
                watch_script: "watch",
            },
        );
        project.write(&vite, &config)?;
        notes.push(Note::Done(format!("Created {vite}.")));
        project.write(
            &entry_file,
            &project.render("plugin.crate.entry.ts.stub", &plugin.values()),
        )?;
        notes.push(Note::Done(format!("Created {entry_file}.")));
        notes.push(Note::Snippet(
            "Add the panel's renderer, which the plugin's asset module is built for, to the crate".into(),
            format!("cargo add --manifest-path {manifest} {renderer_crate}"),
        ));
        let packages = std::iter::once(renderer.package)
            .chain(imported_packages(&config))
            .collect::<Vec<_>>()
            .join(" ");
        notes.push(Note::Snippet(
            "Install the renderer's package and the build's, then build the module".into(),
            format!("cd {root}\nnpm install --save-dev {packages}\nnpm run build"),
        ));
        notes.push(Note::Warn(format!(
            "Build the plugin's components for {renderer_name} from {entry_file}, register each with \
             `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's \
             `.components([..])`."
        )));
    }
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}"),
    ));
    notes.push(Note::Snippet(
        format!("Add the plugin to the panel in {PANEL}"),
        format!(".plugin::<{lib}::{name}>()"),
    ));
    if options.repository.is_none() {
        notes.push(Note::Warn(format!(
            "Set the crate's `repository` in {manifest}, which crates.io links to: pass --repository to write it."
        )));
    }
    notes.push(Note::Warn(format!(
        "Publish {root} from a repository of its own, where its CI and release workflows run, after its first \
         release with an API token names that repository as the crate's trusted publisher on crates.io."
    )));
    Ok(notes)
}

/// Where a crate's migration of its own table goes: the one that a run with `--force` wrote, or a new
/// one named as `make:migration` names it.
fn migration_file(project: &Project, root: &str, table: &str) -> String {
    let directory = format!("{root}/database/migrations");
    let suffix = format!("_create_{table}_table.rs");
    let written = std::fs::read_dir(project.base.join(&directory)).ok().and_then(|files| {
        files
            .flatten()
            .map(|file| file.file_name().to_string_lossy().into_owned())
            .find(|file| file.ends_with(&suffix))
    });
    let file = written.unwrap_or_else(|| format!("{}{suffix}", Timestamp::now().strftime("%Y_%m_%d_%H%M%S")));
    format!("{directory}/{file}")
}

/// What a table of the crate's own adds to its manifest, its source, its CI and its README: the
/// migrations it publishes and registers, MySQL's driver for its tests, and the test legs of every
/// engine, or nothing.
#[derive(Default)]
struct Database {
    test_job: String,
    include_note: &'static str,
    include: &'static str,
    mysql_driver: &'static str,
    migrations: String,
    register_migrations: String,
    readme: String,
    readme_drivers: &'static str,
    readme_engines: String,
}

impl Database {
    fn of(project: &Project, plugin: &Plugin, migration: bool) -> Self {
        if !migration {
            return Self {
                test_job: project.render("plugin.crate.ci.test.yml.stub", &[]),
                readme_drivers: "SQLite's and PostgreSQL's",
                ..Self::default()
            };
        }
        let values = plugin.values();
        Self {
            test_job: project.render("plugin.crate.ci.test.engines.yml.stub", &[]),
            include_note: ", and the migrations in `database` with `build.rs`, which watches them",
            include: ", \"/database\", \"/build.rs\"",
            mysql_driver: ", \"database-mysql\"",
            migrations: format!("\n\n{}", part(project, "plugin.crate.migrations.rs.stub", &values)),
            register_migrations: format!(
                "\n\n{}",
                part(project, "plugin.crate.register-migrations.rs.stub", &values)
            ),
            readme: format!("\n{}", project.render("plugin.crate.readme.database.md.stub", &values)),
            readme_drivers: "SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too,",
            readme_engines: format!("\n{}", part(project, "plugin.crate.readme.engines.md.stub", &values)),
        }
    }
}

/// What a crate's frontend adds to its manifests, its CI and its README: a build of the renderer's
/// asset module, or the cases of its custom elements.
struct Frontend {
    serde: &'static str,
    scripts: String,
    steps: String,
    bundle_check: &'static str,
    bundle_files: String,
    readme: String,
}

impl Frontend {
    fn of(project: &Project, plugin: &Plugin) -> Self {
        let values = plugin.values();
        let (kind, readme) = if plugin.element {
            ("element", "plugin.crate.readme.element.md.stub")
        } else {
            ("frontend", "plugin.crate.readme.frontend.md.stub")
        };
        let frontend = Self {
            serde: "",
            scripts: part(project, &format!("plugin.crate.package.{kind}.json.stub"), &values),
            steps: format!(
                "\n{}",
                part(project, &format!("plugin.crate.ci.{kind}.yml.stub"), &values)
            ),
            bundle_check: "its sources rebuild it as it is committed",
            bundle_files: String::new(),
            readme: format!("\n\n{}", part(project, readme, &values)),
        };
        if !plugin.element {
            return frontend;
        }
        Self {
            // A crate's custom element serializes its props, which nothing else of the crate does.
            serde: "\nserde = { version = \"1\", features = [\"derive\"] }",
            bundle_check: "its custom elements pass the element contract's cases",
            bundle_files: format!(" dist/{}-notice.js", plugin.kebab),
            ..frontend
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;
    use crate::renderer::fixture::Fixture;

    fn panel() -> Scratch {
        Scratch::new(&[
            ("rustfmt.toml", "max_width = 120\n"),
            ("src/lib.rs", "pub mod admin;\npub mod models;\n"),
            (
                "src/admin/mod.rs",
                "pub mod resources;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n        .resource::<resources::UserResource>()\n}\n",
            ),
            ("src/models/mod.rs", "mod user;\n\npub use user::User;\n"),
            (
                "src/models/user.rs",
                "#[model]\npub struct User {\n    pub id: i64,\n}\n",
            ),
        ])
    }

    #[test]
    fn a_plugin_of_the_application_joins_the_panel_and_is_tested() {
        let project = panel();

        let renderer = PanelRenderer::of::<Fixture>();
        make(&project.0, &renderer, "redirects", None, false, false).unwrap();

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
            make(&project.0, &renderer, "Redirects", None, false, false).unwrap_err(),
            "src/admin/plugins/redirects.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn a_plugin_crate_publishes_as_it_is_and_serves_any_panel() {
        let project = panel();
        let options = CrateOptions {
            vendor: None,
            repository: Some("https://github.com/halogenhq/halogen-link-checker"),
            migration: false,
        };

        let notes = make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "LinkChecker",
            Some(&options),
            false,
            false,
        )
        .unwrap();

        let root = "packages/halogen-link-checker";
        let manifest = project.read(&format!("{root}/Cargo.toml"));
        for line in [
            "name = \"halogen-link-checker\"",
            "description = \"The Link Checker plugin of Halogen panels.\"",
            &format!("rust-version = \"{}\"", env!("CARGO_PKG_RUST_VERSION")),
            "license = \"MIT OR Apache-2.0\"\nrepository = \"https://github.com/halogenhq/halogen-link-checker\"",
            "keywords = [\"halogen\", \"halogen-plugin\"]",
            "categories = [\"web-programming\"]",
            "include = [\"/src\", \"/dist\", \"/resources\", \"/README.md\", \"/CHANGELOG.md\", \"/LICENSE-MIT\", \"/LICENSE-APACHE\"]",
            &format!(
                "halogen = {{ version = \"{}\", default-features = false }}",
                env!("CARGO_PKG_VERSION")
            ),
            &format!(
                "laravel-rust = {{ version = \"{}\", default-features = false }}",
                laravel::VERSION
            ),
            "features = [\"database-sqlite\", \"database-postgres\"]",
            "[package.metadata.docs.rs]\nfeatures = [\"laravel-rust/database-sqlite\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }
        assert!(!manifest.contains("{{"), "{manifest}");

        let lib = project.read(&format!("{root}/src/lib.rs"));
        assert!(
            lib.contains("impl<U: PanelUser, P: PanelId> Plugin<U, P> for LinkChecker {"),
            "{lib}"
        );
        assert!(
            lib.contains("const VERSION: Option<&'static str> = Some(env!(\"CARGO_PKG_VERSION\"));"),
            "{lib}"
        );
        assert!(
            lib.contains("const MANIFEST_DIR: Option<&'static str> = Some(env!(\"CARGO_MANIFEST_DIR\"));"),
            "{lib}"
        );
        assert!(
            lib.contains("config.discover(env!(\"CARGO_CRATE_NAME\"), env);"),
            "{lib}"
        );
        assert!(lib.contains("providers.add(LinkCheckerServiceProvider);"), "{lib}");
        assert!(
            lib.contains(r#"const BUNDLE: Embedded = laravel::embed!("dist");"#),
            "{lib}"
        );
        // Its ID and namespace are the crate's name without `halogen-`.
        assert!(lib.contains(r#"const ID: &'static str = "link-checker";"#), "{lib}");
        assert!(
            lib.contains(
                r#"AssetModule::embedded::<support::renderer::Fixture>("link-checker", BUNDLE, "link-checker.js")"#
            ),
            "{lib}"
        );

        // Its own tests, on Halogen's plugin harness.
        let test = project.read(&format!("{root}/tests/plugin.rs"));
        for line in [
            "use halogen_link_checker::LinkChecker;",
            "use support::renderer::Fixture;",
            "assert_plugin_conforms::<FixtureUser, LinkChecker, Fixture>();",
            "plugin_app(env!(\"CARGO_MANIFEST_DIR\"), panel)",
            "app.get(\"/vendor/link-checker/link-checker.js\").await.assert_ok();",
        ] {
            assert!(test.contains(line), "{line}\n{test}");
        }
        assert!(!project.exists("tests"), "the application's tests stay as they are");

        // Its README, changelog and licences.
        let readme = project.read(&format!("{root}/README.md"));
        assert!(readme.contains("cargo add halogen-link-checker"), "{readme}");
        assert!(
            readme.contains(&format!(
                "| halogen | halogen-link-checker |\n|---|---|\n| {} | 0.1 |",
                env!("CARGO_PKG_VERSION").rsplit_once('.').unwrap().0
            )),
            "{readme}"
        );
        assert!(readme.contains("npm run build"), "{readme}");
        assert!(readme.contains("`halogen:doctor --advisories`"), "{readme}");
        assert!(
            project
                .read(&format!("{root}/CHANGELOG.md"))
                .contains("## [Unreleased]")
        );
        assert!(
            project
                .read(&format!("{root}/LICENSE-MIT"))
                .starts_with("Copyright (c) The halogen-link-checker contributors\n")
        );
        assert!(
            project
                .read(&format!("{root}/LICENSE-APACHE"))
                .contains("Version 2.0, January 2004")
        );

        // Its CI: the lints with a driver, the tests on SQLite and PostgreSQL, the bundle rebuilt and
        // packaged, the API's semver, the advisories and the workflows, and its release.
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        for line in [
            "cargo clippy --all-targets --features laravel-rust/database-sqlite -- -D warnings",
            "database: [sqlite, postgres]",
            "run: cargo test",
            "run: npm run build",
            "run: git diff --exit-code -- dist",
            "for file in dist/link-checker.js; do",
            "run: cargo package --features laravel-rust/database-sqlite",
            "obi1kenobi/cargo-semver-checks-action@",
            "rustsec/audit-check@",
            "zizmorcore/zizmor-action@",
            "${{ github.event.pull_request.base.sha }}",
        ] {
            assert!(ci.contains(line), "{line}\n{ci}");
        }
        // The plugin directory's check in a workflow of its own, which doesn't fail the crate's CI.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.contains("uses: halogenhq/plugins/.github/workflows/compatibility.yml@v1 "),
            "{compatibility}"
        );
        assert!(
            compatibility.ends_with(
                "    with:\n      edition: rust\n      package: halogen-link-checker\n      \
                 plugin: halogen_link_checker::LinkChecker\n      renderers: fixture\n"
            ),
            "{compatibility}"
        );
        let release = project.read(&format!("{root}/.github/workflows/release.yml"));
        assert!(release.contains("rust-lang/crates-io-auth-action@"), "{release}");
        assert!(release.contains("id-token: write"), "{release}");
        assert!(
            release.contains("CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}"),
            "{release}"
        );
        assert!(project.exists(&format!("{root}/.github/dependabot.yml")));
        assert_eq!(project.read(&format!("{root}/.gitignore")), "/target\n/node_modules\n");

        // The asset module's build, from the renderer's template, into the directory that the crate embeds.
        let package: serde_json::Value = serde_json::from_str(&project.read(&format!("{root}/package.json"))).unwrap();
        assert_eq!(package["private"], true);
        assert_eq!(package["scripts"]["build"], "vite build --config vite.config.ts");
        let vite = project.read(&format!("{root}/vite.config.ts"));
        for line in [
            "outDir: 'dist',",
            "entry: 'resources/js/link-checker.ts',",
            "fileName: () => 'link-checker.js'",
            "manifest: 'manifest.json'",
        ] {
            assert!(vite.contains(line), "{line}\n{vite}");
        }
        assert!(project.exists(&format!("{root}/resources/js/link-checker.ts")));
        assert!(project.exists(&format!("{root}/dist/link-checker.js")));

        assert!(!project.exists("src/admin/plugins"));
        assert!(!project.read("src/admin/mod.rs").contains("plugin"));
        assert!(notes.contains(&Note::Snippet(
            "Add the panel's renderer, which the plugin's asset module is built for, to the crate".into(),
            format!("cargo add --manifest-path {root}/Cargo.toml support")
        )));
        assert!(notes.contains(&Note::Snippet(
            "Add the crate to the application".into(),
            format!("cargo add --path {root}")
        )));
        assert!(notes.contains(&Note::Snippet(
            "Add the plugin to the panel in src/admin/mod.rs".into(),
            ".plugin::<halogen_link_checker::LinkChecker>()".into()
        )));
        assert!(
            !notes
                .iter()
                .any(|note| matches!(note, Note::Warn(warning) if warning.starts_with("Set the crate's `repository`"))),
            "{notes:?}"
        );
    }

    #[test]
    fn a_plugin_crate_with_a_table_migrates_it_and_tests_on_every_engine() {
        let project = panel();
        let options = CrateOptions {
            migration: true,
            ..CrateOptions::default()
        };

        make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "LinkChecker",
            Some(&options),
            true,
            false,
        )
        .unwrap();

        let root = "packages/halogen-link-checker";
        let migrations = project.0.join(format!("{root}/database/migrations"));
        let migration = std::fs::read_dir(&migrations)
            .unwrap()
            .flatten()
            .map(|file| file.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(
            matches!(migration.as_slice(), [file] if file.ends_with("_create_link_checker_table.rs") && file.len() == 46),
            "{migration:?}"
        );
        let migration = project.read(&format!("{root}/database/migrations/{}", migration[0]));
        assert!(
            migration.contains(".create(\"link_checker\", move |table| {"),
            "{migration}"
        );
        assert!(migration.contains("tx.driver()"), "{migration}");
        assert!(!migration.contains("{{"), "{migration}");
        assert_eq!(
            project.read(&format!("{root}/build.rs")),
            "// `laravel::db::migrations!` reads `database/migrations` as the crate compiles, so Cargo compiles it \
             again when a\n// migration there is added, changed or renamed.\nfn main() {\n    \
             println!(\"cargo::rerun-if-changed=database/migrations\");\n}\n"
        );

        let manifest = project.read(&format!("{root}/Cargo.toml"));
        for line in [
            "include = [\"/src\", \"/dist\", \"/database\", \"/build.rs\", \"/resources\",",
            "features = [\"database-sqlite\", \"database-postgres\", \"database-mysql\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }
        let lib = project.read(&format!("{root}/src/lib.rs"));
        for line in [
            "use laravel::container::Registrar;",
            "laravel::db::migrations!(fn migrations = \"database/migrations\");",
            "    fn register(&self, app: &mut Registrar) {\n        app.migrations().add(migrations());\n    }",
            "    fn providers(&self, providers: &mut Providers) {\n        \
             providers.add(LinkCheckerServiceProvider);\n    }",
        ] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }

        // Its tests on each engine, every leg with the one service it names.
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        for line in [
            "name: test (${{ matrix.name }})",
            "          - name: SQLite\n            url: 'sqlite::memory:'",
            "            postgres: postgres:19",
            "            mysql: mysql:9.7",
            "            mysql: mariadb:12.3",
            "url: mariadb://root:password@127.0.0.1:3306/plugin",
            "image: ${{ matrix.postgres || '' }}",
            "image: ${{ matrix.mysql || '' }}",
            "--health-cmd \"${{ matrix.health }}\"",
            "DATABASE_URL: ${{ matrix.url }}",
        ] {
            assert!(ci.contains(line), "{line}\n{ci}");
        }
        assert!(!ci.contains("database: [sqlite, postgres]"), "{ci}");
        assert!(!ci.replace("${{ ", "").contains("{{ "), "{ci}");

        let readme = project.read(&format!("{root}/README.md"));
        assert!(readme.contains("\n## Migrations\n"), "{readme}");
        assert!(
            readme.contains("DATABASE_URL=mariadb://root@127.0.0.1/link_checker cargo test"),
            "{readme}"
        );

        // A second run with `--force` writes the same migration again, rather than a second one.
        make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "LinkChecker",
            Some(&options),
            true,
            true,
        )
        .unwrap();
        assert_eq!(std::fs::read_dir(&migrations).unwrap().count(), 1);
    }

    #[test]
    fn a_plugin_crate_without_a_table_keeps_to_sqlite_and_postgres() {
        let project = panel();

        make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "Rating",
            Some(&CrateOptions::default()),
            true,
            false,
        )
        .unwrap();

        let root = "packages/halogen-rating";
        assert!(!project.exists(&format!("{root}/database")));
        assert!(!project.exists(&format!("{root}/build.rs")));
        let manifest = project.read(&format!("{root}/Cargo.toml"));
        assert!(
            manifest.contains(
                "include = [\"/src\", \"/dist\", \"/resources\", \"/README.md\", \"/CHANGELOG.md\", \"/LICENSE-MIT\", \
                 \"/LICENSE-APACHE\"]"
            ),
            "{manifest}"
        );
        assert!(!manifest.contains("database-mysql"), "{manifest}");
        let lib = project.read(&format!("{root}/src/lib.rs"));
        assert!(!lib.contains("migrations"), "{lib}");
        assert!(!lib.contains("Registrar"), "{lib}");
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        assert!(ci.contains("database: [sqlite, postgres]"), "{ci}");
        assert!(!ci.contains("mysql"), "{ci}");
        // Custom elements are checked on every renderer.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.ends_with("      plugin: halogen_rating::Rating\n"),
            "{compatibility}"
        );
        let readme = project.read(&format!("{root}/README.md"));
        assert!(!readme.contains("## Migrations"), "{readme}");
        assert!(
            readme.contains("enable SQLite's and PostgreSQL's in its dev-dependencies"),
            "{readme}"
        );
    }

    #[test]
    fn a_community_plugin_crate_carries_its_vendors_name() {
        let project = panel();
        let options = CrateOptions {
            vendor: Some("Acme"),
            repository: None,
            migration: false,
        };

        let notes = make(
            &project.0,
            &PanelRenderer::of::<Fixture>(),
            "Rating",
            Some(&options),
            true,
            false,
        )
        .unwrap();

        let root = "packages/acme-halogen-rating";
        assert!(
            project
                .read(&format!("{root}/Cargo.toml"))
                .contains("name = \"acme-halogen-rating\"")
        );
        assert!(!project.read(&format!("{root}/Cargo.toml")).contains("repository"));
        let lib = project.read(&format!("{root}/src/lib.rs"));
        assert!(
            lib.contains(r#"const ID: &'static str = "acme-halogen-rating";"#),
            "{lib}"
        );
        assert!(
            lib.contains(r#"AssetModule::embedded::<CustomElements>("acme-halogen-rating", BUNDLE, "rating.js")"#),
            "{lib}"
        );
        assert!(
            notes.contains(&Note::Warn(format!(
                "Set the crate's `repository` in {root}/Cargo.toml, which crates.io links to: pass --repository to \
                 write it."
            ))),
            "{notes:?}"
        );
    }

    #[test]
    fn an_element_plugin_keeps_a_components_props_schema_of_its_notices_name() {
        let project = panel();
        project.write(
            "resources/js/halogen/reports-notice.schema.json",
            r#"{ "title": "ReportsNoticeProps" }"#,
        );
        let renderer = PanelRenderer::of::<Fixture>();

        assert_eq!(
            make(&project.0, &renderer, "Reports", None, true, false).unwrap_err(),
            "resources/js/halogen/reports-notice.schema.json already exists. Pass --force to overwrite it."
        );
        assert!(!project.exists("src/admin/plugins/reports.rs"));
        assert_eq!(
            project.read("resources/js/halogen/reports-notice.schema.json"),
            r#"{ "title": "ReportsNoticeProps" }"#
        );
    }

    #[test]
    fn an_element_plugin_runs_on_every_renderer_with_its_notice() {
        let project = panel();

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = make(&project.0, &renderer, "LinkChecker", None, true, false).unwrap();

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

        let notes = make(
            &project.0,
            &renderer,
            "Shop",
            Some(&CrateOptions::default()),
            true,
            false,
        )
        .unwrap();
        let root = "packages/halogen-shop";
        let lib = project.read(&format!("{root}/src/lib.rs"));
        assert!(lib.contains("impl HookComponent for ShopNotice {"), "{lib}");
        assert!(
            project
                .read(&format!("{root}/dist/shop-notice.js"))
                .contains("import('../resources/js/halogen/shop-notice.schema').ShopNoticeProps")
        );
        assert!(
            project
                .read(&format!("{root}/resources/js/halogen/shop-notice.schema.json"))
                .contains(r#""title": "ShopNoticeProps""#)
        );
        assert!(notes.contains(&Note::Done(format!("Created {root}/dist/shop-notice.js."))));
        // Its custom elements run on every renderer and need no build: its CI runs their cases of the
        // element contract, and the crate takes the renderer for its tests alone.
        let cases = project.read(&format!("{root}/tests/elements.test.ts"));
        assert!(cases.contains("load: () => import('../dist/shop.js'),"), "{cases}");
        assert!(cases.contains("component: 'ShopNotice',"), "{cases}");
        let package: serde_json::Value = serde_json::from_str(&project.read(&format!("{root}/package.json"))).unwrap();
        assert_eq!(package["scripts"]["test"], "vitest run");
        assert!(!project.0.join(root).join("vite.config.ts").exists());
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        assert!(ci.contains("run: npm test"), "{ci}");
        assert!(ci.contains("for file in dist/shop.js dist/shop-notice.js; do"), "{ci}");
        assert!(!ci.contains("git diff"), "{ci}");
        assert!(notes.contains(&Note::Snippet(
            "Add the panel's renderer, which the plugin's tests check it on, to the crate".into(),
            format!("cargo add --dev --manifest-path {root}/Cargo.toml support")
        )));
    }
}
