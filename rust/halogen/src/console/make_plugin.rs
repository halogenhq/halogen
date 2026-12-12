use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;
use laravel::time::Timestamp;

use super::edit;
use super::make_component::{ModuleBuild, imported_packages, vite_config};
use super::model::Crate;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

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
    let plugin = Plugin::named(name);
    match as_crate {
        None => make_in_application(&project, renderer, &plugin, element, force),
        Some(options) => make_crate(&project, renderer, &plugin, options, element, force),
    }
}

/// The plugin's names, from the name that the command takes.
struct Plugin {
    /// Its type, such as `LinkChecker`.
    name: String,
    snake: String,
    kebab: String,
    title: String,
}

impl Plugin {
    fn named(name: &str) -> Self {
        let name = name.studly();
        Self {
            snake: name.snake(),
            kebab: name.kebab(),
            title: name.headline(),
            name,
        }
    }

    /// The type of its render hook's notice, such as `LinkCheckerNotice`.
    fn notice(&self) -> String {
        format!("{}Notice", self.name)
    }
}

/// The `use` lines, the register body and the notice's types of the plugin's source, whose asset
/// module the panel serves under `namespace`.
struct Source {
    uses: String,
    register: String,
    components: String,
    /// The schema version that the plugin's bundle is built for, this Halogen's.
    schema: String,
}

impl Source {
    fn of(
        plugin: &Plugin,
        renderer: &PanelRenderer,
        namespace: &str,
        element: bool,
        as_crate: Option<&CrateOptions>,
    ) -> Self {
        let (name, kebab, title) = (&plugin.name, &plugin.kebab, &plugin.title);
        let (target, mut halogen) = match element {
            true => (
                "CustomElements",
                vec!["AssetModule", "CustomElements", "HookComponent", "RenderHook"],
            ),
            false => (renderer.path, vec!["AssetModule"]),
        };
        // A crate's plugin serves any panel, whatever its ID type.
        match as_crate {
            Some(_) => halogen.extend(["Panel", "PanelId", "PanelUser", "Plugin"]),
            None => halogen.extend(["Panel", "Plugin"]),
        }
        let mut uses = vec![format!("use halogen::{{{}}};", halogen.join(", "))];
        match as_crate {
            None => uses.push("use laravel::config::Section;".into()),
            Some(_) => uses.push("use laravel::config::{Config, Env, Section};".into()),
        }
        if as_crate.is_some_and(|options| options.migration) {
            uses.push("use laravel::container::Registrar;".into());
        }
        uses.push("use laravel::embed::Embedded;".into());
        if element {
            uses.push("use serde::Serialize;".into());
        }
        let schema = crate::schema::VERSION.to_string();
        let (register, components) = match element {
            true => (
                format!(
                    "\n            .render_hook::<{name}Notice>(RenderHook::SidebarNavEnd, {name}NoticeProps {{}})\n            \
                     .asset_module(\n                AssetModule::embedded::<{target}>(\"{namespace}\", BUNDLE, \
                     \"{kebab}.js\")\n                    .components([{name}Notice::COMPONENT])\n                    \
                     .schema({schema}),\n            )"
                ),
                format!(
                    "\n/// What `{name}Notice` receives as `props`, which\n/// \
                     `resources/js/halogen/{kebab}-notice.schema.json` describes.\n#[derive(Serialize)]\n#[serde(\
                     rename_all = \"camelCase\")]\npub struct {name}NoticeProps {{}}\n\n/// The {title} plugin's notice \
                     at the end of the sidebar's navigation, a custom element of the plugin's\n/// module, which every \
                     renderer hosts.\npub struct {name}Notice;\n\nimpl HookComponent for {name}Notice {{\n    const \
                     COMPONENT: &'static str = \"{name}Notice\";\n    type Props = {name}NoticeProps;\n}}\n"
                ),
            ),
            false => (
                format!(
                    "\n            .asset_module(AssetModule::embedded::<{target}>(\"{namespace}\", BUNDLE, \"{kebab}.js\")\
                     .schema({schema}))"
                ),
                String::new(),
            ),
        };
        Self {
            uses: uses.join("\n"),
            register,
            components,
            schema,
        }
    }
}

/// Writes the plugin in `src/admin/plugins/<name>.rs`, adds it to the panel, and writes its test.
fn make_in_application(
    project: &Project,
    renderer: &PanelRenderer,
    plugin: &Plugin,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let (name, snake, kebab, title) = (&plugin.name, &plugin.snake, &plugin.kebab, &plugin.title);
    let krate = Crate::read(project.base);
    let user_module = krate.find("User").map_or("crate::models", |user| user.module.as_str());
    let file = format!("src/admin/plugins/{snake}.rs");
    let test = format!("tests/{snake}_plugin.rs");
    // The directory that the plugin embeds, by the path that `laravel::embed!` takes, from the crate's root.
    let dist = format!("src/admin/plugins/{snake}/dist");
    let module = format!("{dist}/{kebab}.js");
    let notice = format!("{dist}/{kebab}-notice.js");
    // The notice's props schema sits beside the host's components, where its types import it from.
    let props_schema = format!("resources/js/halogen/{kebab}-notice.schema.json");
    let element_files = [&notice, &props_schema];
    for path in [&file, &test, &module]
        .into_iter()
        .chain(element.then_some(element_files).into_iter().flatten())
    {
        project.refuse_existing(path, force)?;
    }

    let source = Source::of(plugin, renderer, kebab, element, None);
    let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
    let values = [
        ("plugin", name.as_str()),
        ("title", title),
        ("id", kebab),
        ("snake", snake),
        ("env", &snake.to_uppercase()),
        ("user", "User"),
        ("user_module", user_module),
        ("uses", &source.uses),
        ("dist", &dist),
        ("register", &source.register),
        ("schema", &source.schema),
        ("components", &source.components),
    ];
    let mut notes = Vec::new();
    project.write(&file, &render(&project.stub("plugin.rs.stub"), &values))?;
    notes.push(Note::Done(format!("Created {file}.")));
    write_module(
        project,
        &module,
        &notice,
        &props_schema,
        plugin,
        kebab,
        element,
        renderer,
    )?;
    notes.push(Note::Done(format!("Created {module}.")));
    if element {
        notes.push(Note::Done(format!("Created {notice}.")));
        notes.push(Note::Done(format!("Created {props_schema}.")));
    }
    let uses = format!(
        "use {}::User;\nuse app::admin::plugins::{name};\nuse {};\nuse halogen::testing::assert_plugin_conforms;",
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
    let plugins = "src/admin/plugins/mod.rs";
    let existing = project.read(plugins).unwrap_or_default();
    project.write(plugins, &edit::add_module(&existing, snake, name))?;
    let call = format!(".plugin::<plugins::{name}>()");
    match project.read(admin) {
        Ok(source) => {
            let declared = edit::add_public_module(&source, "plugins");
            match edit::add_to_panel(&declared, &call) {
                Some(edited) => {
                    project.write(admin, &edited)?;
                    notes.push(Note::Done(format!("Added {name} to the panel in {admin}.")));
                }
                None => {
                    project.write(admin, &declared)?;
                    notes.push(Note::Snippet(format!("Add the plugin to the panel in {admin}"), call));
                }
            }
        }
        Err(_) => notes.push(Note::Snippet("Add the plugin to the panel".into(), call)),
    }
    if !element {
        notes.push(Note::Warn(format!(
            "Build the plugin's components for {renderer_name} into {dist}, register each in {module} with \
             `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's `.components([..])`."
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
    plugin: &Plugin,
    options: &CrateOptions,
    element: bool,
    force: bool,
) -> Result<Vec<Note>, String> {
    let (name, snake, kebab, title) = (&plugin.name, &plugin.snake, &plugin.kebab, &plugin.title);
    // An official plugin is `halogen-<name>`, a community plugin `<vendor>-halogen-<name>`, and the
    // plugin's ID and namespace are the crate's name without `halogen-`, which keeps `/vendor/{id}/`
    // unique.
    let crate_name = match options.vendor {
        Some(vendor) => format!("{}-halogen-{kebab}", vendor.kebab()),
        None => format!("halogen-{kebab}"),
    };
    let id = crate_name.strip_prefix("halogen-").unwrap_or(&crate_name);
    let lib = crate_name.replace('-', "_");
    let root = format!("packages/{crate_name}");
    let path = |file: &str| format!("{root}/{file}");
    let module_file = format!("{kebab}.js");
    let module = path(&format!("dist/{module_file}"));
    let notice = path(&format!("dist/{kebab}-notice.js"));
    let props_schema = path(&format!("resources/js/halogen/{kebab}-notice.schema.json"));
    let entry = format!("resources/js/{kebab}.ts");
    let (vite, entry_file) = (path("vite.config.ts"), path(&entry));

    let mut files = vec![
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
        (path(".github/workflows/release.yml"), "plugin.crate.release.yml.stub"),
        (path("package.json"), "plugin.crate.package.json.stub"),
    ];
    if element {
        files.push((path("tests/elements.test.ts"), "plugin.crate.elements.test.ts.stub"));
    }
    if options.migration {
        files.push((path("build.rs"), "plugin.crate.build.rs.stub"));
        files.push((migration_file(project, &root, snake), "plugin.crate.migration.rs.stub"));
    }
    let assets = match element {
        true => [&module, &notice, &props_schema],
        false => [&module, &vite, &entry_file],
    };
    for file in files.iter().map(|(file, _)| file).chain(assets) {
        project.refuse_existing(file, force)?;
    }

    let source = Source::of(plugin, renderer, id, element, Some(options));
    let renderer_name = renderer.path.rsplit("::").next().unwrap_or(renderer.path);
    let halogen_minor = env!("CARGO_PKG_VERSION")
        .rsplit_once('.')
        .map_or(env!("CARGO_PKG_VERSION"), |(minor, _)| minor);
    let repository = options
        .repository
        .map(|url| format!("\nrepository = \"{url}\""))
        .unwrap_or_default();
    // A crate's custom element serializes its props, which nothing else of the crate does.
    let serde = match element {
        true => "\nserde = { version = \"1\", features = [\"derive\"] }",
        false => "",
    };
    let frontend = match element {
        true => Frontend {
            scripts: "        \"test\": \"vitest run\"".to_owned(),
            steps: "\n      - name: Check the custom elements against the element contract\n        run: npm test".to_owned(),
            bundle_check: "its custom elements pass the element contract's cases".to_owned(),
            bundle_files: format!(" dist/{kebab}-notice.js"),
            readme: "\n\nThe custom elements in `dist/` are plain ES modules, which need no build. Their cases run \
                     against the element contract with `@halogenhq/conformance`:\n\n```shell\nnpm install\nnpm test\n```"
                .to_owned(),
        },
        false => Frontend {
            scripts: "        \"build\": \"vite build --config vite.config.ts\",\n        \"watch\": \"vite build \
                      --config vite.config.ts --watch\""
                .to_owned(),
            steps: "\n      - run: npm run build\n      - name: Check that the bundle is the one that its sources build\n        \
                    run: git diff --exit-code -- dist"
                .to_owned(),
            bundle_check: "its sources rebuild it as it is committed".to_owned(),
            bundle_files: String::new(),
            readme: format!(
                "\n\nThe asset module's source is `{entry}`, which Vite builds into `dist/` with the renderer's \
                 configuration, `vite.config.ts`. Rebuild it after each change, and commit `dist/`, which the crate \
                 publishes and CI checks against its sources:\n\n```shell\nnpm install\nnpm run build\n```"
            ),
        },
    };
    let database = Database::of(options.migration);
    let test_job = project.stub(database.test_job);
    let values = [
        ("test_job", test_job.as_str()),
        ("plugin", name.as_str()),
        ("title", title),
        ("id", id),
        ("snake", snake),
        ("table", snake),
        ("env", &snake.to_uppercase()),
        ("crate_name", &crate_name),
        ("lib", &lib),
        ("halogen", env!("CARGO_PKG_VERSION")),
        ("halogen_minor", halogen_minor),
        ("laravel", laravel::VERSION),
        ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
        ("repository", &repository),
        ("serde", serde),
        ("uses", &source.uses),
        ("dist", "dist"),
        ("register", &source.register),
        ("schema", &source.schema),
        ("components", &source.components),
        ("renderer", renderer.path),
        ("renderer_name", renderer_name),
        ("module", &module_file),
        ("scripts", &frontend.scripts),
        ("frontend_steps", &frontend.steps),
        ("bundle_check", &frontend.bundle_check),
        ("bundle_files", &frontend.bundle_files),
        ("readme_frontend", &frontend.readme),
        ("include_note", database.include_note),
        ("include_database", database.include),
        ("mysql_driver", database.mysql_driver),
        ("migrations", database.migrations),
        ("services", database.services),
        ("readme_database", database.readme),
        ("readme_drivers", database.readme_drivers),
        ("readme_engines", &database.readme_engines(snake)),
    ];

    let mut notes = Vec::new();
    for (file, stub) in &files {
        project.write(file, &render(&project.stub(stub), &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    write_module(project, &module, &notice, &props_schema, plugin, id, element, renderer)?;
    notes.push(Note::Done(format!("Created {module}.")));
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let manifest = path("Cargo.toml");
    match element {
        true => {
            notes.push(Note::Done(format!("Created {notice}.")));
            notes.push(Note::Done(format!("Created {props_schema}.")));
            notes.push(Note::Snippet(
                "Add the panel's renderer, which the plugin's tests check it on, to the crate".into(),
                format!("cargo add --dev --manifest-path {manifest} {renderer_crate}"),
            ));
            notes.push(Note::Snippet(
                "Install the packages of the element cases, then run them".into(),
                format!("cd {root}\nnpm install --save-dev {ELEMENT_CASES_PACKAGES}\nnpm test"),
            ));
        }
        false => {
            let config = vite_config(
                project,
                renderer,
                &ModuleBuild {
                    entry: &entry,
                    out_dir: "dist",
                    file_name: &module_file,
                    chunks: "[name].js",
                    build_script: "build",
                    watch_script: "watch",
                },
            );
            project.write(&vite, &config)?;
            notes.push(Note::Done(format!("Created {vite}.")));
            project.write(
                &entry_file,
                &format!(
                    "// The {title} plugin's asset module for {renderer_name}, which `npm run build` bundles into \
                     `dist/{module_file}`: it registers\n// each component that the plugin renders with \
                     `registerHalogenComponent` from `@halogenhq/core/registry`.\nexport {{}};\n"
                ),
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
    }
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}"),
    ));
    notes.push(Note::Snippet(
        "Add the plugin to the panel in src/admin/mod.rs".into(),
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
struct Database {
    test_job: &'static str,
    include_note: &'static str,
    include: &'static str,
    mysql_driver: &'static str,
    migrations: &'static str,
    services: &'static str,
    readme: &'static str,
    readme_drivers: &'static str,
}

impl Database {
    fn of(migration: bool) -> Self {
        match migration {
            false => Self {
                test_job: "plugin.crate.ci.test.yml.stub",
                include_note: "",
                include: "",
                mysql_driver: "",
                migrations: "",
                services: "",
                readme: "",
                readme_drivers: "SQLite's and PostgreSQL's",
            },
            true => Self {
                test_job: "plugin.crate.ci.test.engines.yml.stub",
                include_note: ", and the migrations in `database` with `build.rs`, which watches them",
                include: ", \"/database\", \"/build.rs\"",
                mysql_driver: ", \"database-mysql\"",
                migrations: "\n\n// The plugin's tables, whose migrations `migrate` runs with the application's, in the order of their \
                             names.\nlaravel::db::migrations!(fn migrations = \"database/migrations\");",
                services: "\n\n    fn services(&self, app: &mut Registrar) {\n        app.migrations().add(migrations());\n    }",
                readme: "\n## Migrations\n\nThe plugin's tables come from its migrations in `database/migrations`, which the \
                         plugin registers, so the application's `migrate` creates them with its own, in the order of \
                         their names. They run on the application's engine, whichever it is, and its CI runs the tests \
                         on SQLite, PostgreSQL, MySQL and MariaDB.\n",
                readme_drivers: "SQLite's, PostgreSQL's and MySQL's, which serves MariaDB too,",
            },
        }
    }

    /// The README's commands that run the tests on MySQL and MariaDB.
    fn readme_engines(&self, snake: &str) -> String {
        match self.mysql_driver.is_empty() {
            true => String::new(),
            false => format!(
                "\nDATABASE_URL=mysql://root@127.0.0.1/{snake} cargo test\nDATABASE_URL=mariadb://root@127.0.0.1/{snake} \
                 cargo test"
            ),
        }
    }
}

/// What a crate's frontend adds to its manifest, its CI and its README: a build of the renderer's
/// asset module, or the cases of its custom elements.
struct Frontend {
    scripts: String,
    steps: String,
    bundle_check: String,
    bundle_files: String,
    readme: String,
}

/// Writes the plugin's asset module at `module`, which the panel serves under `namespace` and which
/// registers nothing yet for the panel's `renderer`, or with `element`, registers the render hook's
/// notice, the custom element at `notice` whose props `schema` describes.
#[expect(clippy::too_many_arguments, reason = "the plugin's names and files, each one value")]
fn write_module(
    project: &Project,
    module: &str,
    notice: &str,
    schema: &str,
    plugin: &Plugin,
    namespace: &str,
    element: bool,
    renderer: &PanelRenderer,
) -> Result<(), String> {
    let (title, kebab) = (&plugin.title, &plugin.kebab);
    let header = format!(
        "// The {title} plugin's asset module, which the plugin embeds with the files it imports, and which the panel \
         serves\n// at `/vendor/{namespace}/`."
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
    let name = plugin.notice();
    project.write(
        module,
        &format!(
            "{header} A plain ES module that imports no framework, so that the plugin runs on\n// whatever renderer \
             draws the panel, which loads each element's module the first time a page shows it.\nimport {{ \
             registerHalogenElement }} from '@halogenhq/core/registry';\n\nregisterHalogenElement('{name}', \
             '{kebab}-notice', () => import('./{kebab}-notice.js'));\n"
        ),
    )?;
    let types = match module.starts_with("packages/") {
        true => format!("../resources/js/halogen/{kebab}-notice.schema"),
        false => format!("../../../../../resources/js/halogen/{kebab}-notice.schema"),
    };
    let tag = format!("{kebab}-notice");
    let props = format!("{name}Props");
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
        let project = Scratch::new("crate");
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
        assert!(!lib.contains("ServiceProvider"), "{lib}");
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
        assert!(
            !project.0.join("tests").exists(),
            "the application's tests stay as they are"
        );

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
        let release = project.read(&format!("{root}/.github/workflows/release.yml"));
        assert!(release.contains("rust-lang/crates-io-auth-action@"), "{release}");
        assert!(release.contains("id-token: write"), "{release}");
        assert!(
            release.contains("CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}"),
            "{release}"
        );
        assert!(project.0.join(format!("{root}/.github/dependabot.yml")).exists());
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
            "chunkFileNames: '[name].js'",
        ] {
            assert!(vite.contains(line), "{line}\n{vite}");
        }
        assert!(project.0.join(format!("{root}/resources/js/link-checker.ts")).exists());
        assert!(project.0.join(format!("{root}/dist/link-checker.js")).exists());

        assert!(!project.0.join("src/admin/plugins").exists());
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
        let project = Scratch::new("migration");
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
        let migration = fs::read_dir(&migrations)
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
            "    fn services(&self, app: &mut Registrar) {\n        app.migrations().add(migrations());\n    }",
        ] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }

        // Its tests on each engine, every leg with the one service it names.
        let ci = project.read(&format!("{root}/.github/workflows/ci.yml"));
        for line in [
            "name: test (${{ matrix.name }})",
            "          - name: SQLite\n            url: 'sqlite::memory:'",
            "            postgres: postgres:18",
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
        assert_eq!(fs::read_dir(&migrations).unwrap().count(), 1);
    }

    #[test]
    fn a_plugin_crate_without_a_table_keeps_to_sqlite_and_postgres() {
        let project = Scratch::new("no-migration");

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
        assert!(!project.0.join(format!("{root}/database")).exists());
        assert!(!project.0.join(format!("{root}/build.rs")).exists());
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
        let readme = project.read(&format!("{root}/README.md"));
        assert!(!readme.contains("## Migrations"), "{readme}");
        assert!(
            readme.contains("enable SQLite's and PostgreSQL's in its dev-dependencies"),
            "{readme}"
        );
    }

    #[test]
    fn a_community_plugin_crate_carries_its_vendors_name() {
        let project = Scratch::new("vendor");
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
        let project = Scratch::new("notice-schema-collision");
        project.write(
            "resources/js/halogen/reports-notice.schema.json",
            r#"{ "title": "ReportsNoticeProps" }"#,
        );
        let renderer = PanelRenderer::of::<Fixture>();

        assert_eq!(
            make(&project.0, &renderer, "Reports", None, true, false).unwrap_err(),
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
