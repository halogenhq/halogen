use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;
use laravel::time::Timestamp;

use super::make_component::{ModuleBuild, imported_packages, vite_config};
use super::model::Crate;
use super::project::{Flags, Note, PANEL, PanelModule, Project, report};
use super::stub::Uses;
use super::unreleased::Unreleased;
use crate::renderer::PanelRenderer;

/// The minor version of Halogen that a crate is written for, such as `0.3`.
pub(super) const HALOGEN_MINOR: &str = concat!(env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"));

/// The packages that a plugin's element cases run on, as `@halogenhq/conformance`'s plugin entry
/// documents them.
const ELEMENT_CASES_PACKAGES: &str =
    "@halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom";

/// Create a plugin of the panel, with its asset module, for the panel's renderer or with `--element`
/// as custom elements: in the application, with the test that it conforms with the panel's renderer,
/// or with `--crate`, as a repository of its own under `packages/`, whose crate publishes as it is, and
/// with `--migration`, its table on every engine.
#[command("make:halogen-plugin")]
pub(super) async fn make_plugin(
    renderer: Inject<PanelRenderer>,
    /// The plugin, such as `Redirects`.
    name: String,
    /// Make the plugin a repository under `packages/`, with its crate in `rust/`, its frontend in `ui/` and
    /// its CI, release and compatibility workflows, for other applications to install.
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

impl CrateOptions<'_> {
    /// What the README's and SECURITY.md's links start with: the repository's URL, or the way to it from a file of
    /// its root on GitHub.
    pub(super) fn repository_url(&self) -> &str {
        self.repository.map_or("../..", |url| {
            let url = url.trim_end_matches('/');
            url.strip_suffix(".git").unwrap_or(url)
        })
    }
}

/// Writes the plugin under the project at `base`, for `renderer` or, with `element`, as custom
/// elements: in `src/admin/plugins/<name>.rs`, with its asset module in the `dist` directory beside
/// it and `tests/admin/<name>_plugin.rs`, which checks that it conforms with `renderer`, or with `as_crate`,
/// as the repository `packages/halogen-<name>`.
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
    fn values(&self) -> [(&str, &str); 11] {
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
            ("renderer_id", self.renderer.id()),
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
        } else {
            uses.add("halogen", "RendererId");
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
            "plugin/module.element.js.stub"
        } else {
            "plugin/module.renderer.js.stub"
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
pub(super) fn part(project: &Project, name: &str, values: &[(&str, &str)]) -> String {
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
    let test = project.test_file(&PanelModule::of(None), &format!("{snake}_plugin"));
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
    project.declare_test(&test, &mut notes)?;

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

/// Writes the plugin as the repository `packages/<crate>`, in the layout that each language's generator
/// writes: the crate in `rust`, the frontend in `ui`, whose build `rust/dist` is a copy of, and beside them
/// the README, the changelog, the licence and the workflows. The frontend is the build of the panel's
/// renderer's asset module, or with `element`, the custom elements and their cases of the element contract.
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
    let types = format!("../resources/js/halogen/{kebab}-notice.schema");
    let files = |directory: &str, dist: &str| ModuleFiles {
        module: path(&format!("{directory}/{dist}/{module}")),
        notice: path(&format!("{directory}/{dist}/{kebab}-notice.js")),
        schema: path(&format!("{directory}/resources/js/halogen/{kebab}-notice.schema.json")),
        types: &types,
    };
    let (source, embedded) = (files("ui", "src"), files("rust", "dist"));
    let entry = format!("src/{kebab}.ts");
    let (vite, entry_file) = (path("ui/vite.config.ts"), path(&format!("ui/{entry}")));
    let kept = ["ui", "rust"].map(|directory| path(&format!("{directory}/resources/js/halogen/.gitkeep")));

    let mut templates = repository_files(&root);
    templates.extend(ui_files(&root));
    templates.extend([
        (path("rust/Cargo.toml"), "plugin.crate.toml.stub"),
        (path("rust/src/lib.rs"), "plugin.crate.rs.stub"),
        (path("rust/tests/plugin.rs"), "plugin.crate.test.rs.stub"),
        (path("rust/README.md"), "plugin.crate.readme.md.stub"),
        (path(".github/workflows/rust.yml"), "plugin.crate.ci.yml.stub"),
        (path(".github/workflows/ui.yml"), "plugin/ui.yml.stub"),
        (
            path(".github/workflows/compatibility.yml"),
            "plugin/compatibility.yml.stub",
        ),
    ]);
    if element {
        templates.push((path("ui/package.json"), "plugin/package.element.json.stub"));
        templates.push((path("ui/tests/elements.test.ts"), "plugin/elements.test.ts.stub"));
    } else {
        templates.push((path("ui/package.json"), "plugin/package.renderer.json.stub"));
        templates.push((entry_file.clone(), "plugin/entry.ts.stub"));
    }
    if options.migration {
        templates.push((path("rust/build.rs"), "plugin.crate.build.rs.stub"));
        templates.push((
            migration_file(project, &path("rust"), snake),
            "plugin.crate.migration.rs.stub",
        ));
    }
    let assets = if element {
        vec![
            &source.module,
            &source.notice,
            &source.schema,
            &embedded.module,
            &embedded.notice,
            &embedded.schema,
        ]
    } else {
        vec![&vite, &embedded.module]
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
    let database = Database::of(project, &plugin, options.migration);
    let renderer_crate = renderer.path.split("::").next().unwrap_or(renderer.path);
    let unreleased = Unreleased::of(project.base, renderer_crate);
    // The check runs on every renderer by default, which custom elements take.
    let renderers = if element {
        String::new()
    } else {
        format!("\n      renderers: {}", renderer.id())
    };
    let bundle_files = if element {
        format!(" dist/{kebab}-notice.js")
    } else {
        String::new()
    };
    let values = [
        &plugin.values()[..],
        &[
            ("uses", uses.as_str()),
            ("dist", "dist"),
            ("register", &register),
            ("components", &components),
            ("name", &crate_name),
            ("kind", "plugin"),
            ("lib", &lib),
            ("table", snake),
            ("halogen", env!("CARGO_PKG_VERSION")),
            ("halogen_minor", HALOGEN_MINOR),
            ("laravel", laravel::VERSION),
            ("rust_version", env!("CARGO_PKG_RUST_VERSION")),
            ("repository", &repository),
            ("renderer_dev_dependency", &unreleased.renderer),
            ("halogen_patch", &unreleased.patch),
            // A crate's custom element serializes its props, which nothing else of the crate does.
            (
                "serde",
                if element {
                    "\nserde = { version = \"1\", features = [\"derive\"] }"
                } else {
                    ""
                },
            ),
            ("bundle", if element { "src" } else { "dist" }),
            ("bundle_files", &bundle_files),
            ("renderers", &renderers),
            ("mode", ""),
            ("test_job", &database.test_job),
            ("include_note", database.include_note),
            ("include_database", database.include),
            ("mysql_driver", database.mysql_driver),
            ("migrations", &database.migrations),
            ("register_migrations", &database.register_migrations),
            ("readme_database", &database.readme),
            ("engines", &database.engines),
            ("language", "rust"),
            ("repository_url", options.repository_url()),
            (
                "advisory_check",
                " `halogen:doctor --advisories` then warns applications on an affected version.",
            ),
        ],
    ]
    .concat();
    let frontend = if element {
        "plugin/contributing.element.md.stub"
    } else {
        "plugin/contributing.renderer.md.stub"
    };
    let parts = [
        (
            "readme_languages",
            part(project, "plugin.crate.readme.language.md.stub", &values),
        ),
        (
            "contributing_tests",
            format!(
                "{}\n{}",
                part(project, "plugin.crate.contributing.md.stub", &values),
                part(project, "plugin.crate.contributing.databases.md.stub", &values)
            ),
        ),
        ("frontend", part(project, frontend, &values)),
        (
            "contributing_release",
            part(project, "plugin.crate.contributing.release.md.stub", &values),
        ),
        (
            "contributing_first_release",
            part(project, "plugin.crate.contributing.first-release.md.stub", &values),
        ),
        (
            "advisory_languages",
            part(project, "plugin.crate.security.md.stub", &values),
        ),
        ("dependabot_languages", dependabot_with_ui(project, &values)),
        (
            "compatibility_languages",
            part(project, "plugin.crate.compatibility.yml.stub", &values),
        ),
        (
            "release_checks",
            part(project, "plugin.crate.release.check.yml.stub", &values),
        ),
        ("release_jobs", part(project, "plugin.crate.release.yml.stub", &values)),
        ("copies", part(project, "plugin/package.copy.json.stub", &values)),
    ];
    let values: Vec<_> = values
        .into_iter()
        .chain(parts.iter().map(|(key, part)| (*key, part.as_str())))
        .collect();

    let mut notes = Vec::new();
    for (file, stub) in &templates {
        project.write(file, &project.render(stub, &values))?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    copy_rustfmt(project, &root, &mut notes)?;
    if element {
        plugin.write_module(project, &source, &mut notes)?;
    } else {
        for file in &kept {
            project.write(file, "")?;
        }
    }
    plugin.write_module(project, &embedded, &mut notes)?;
    let renderer_name = last_segment(renderer.path);
    let manifest = path("rust/Cargo.toml");
    unreleased.notes(
        &manifest,
        renderer_crate,
        "which the plugin's tests check it on",
        &mut notes,
    );
    if element {
        notes.push(Note::Snippet(
            "Install the packages of the element cases, then run them".into(),
            format!("cd {root}/ui\nnpm install --save-dev {ELEMENT_CASES_PACKAGES}\nnpm test"),
        ));
        notes.push(Note::Snippet(
            "Copy the elements into the crate after each change".into(),
            format!("cd {root}/ui\nnpm run build"),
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
        let packages = std::iter::once(renderer.package)
            .chain(imported_packages(&config))
            .collect::<Vec<_>>()
            .join(" ");
        notes.push(Note::Snippet(
            "Install the renderer's package and the build's, then build the module and copy it into the crate".into(),
            format!("cd {root}/ui\nnpm install --save-dev {packages}\nnpm run build"),
        ));
        notes.push(Note::Warn(format!(
            "Build the plugin's components for {renderer_name} from {entry_file}, register each with \
             `registerHalogenComponent` from `@halogenhq/core/registry`, and list it in the module's \
             `.components([..])`."
        )));
    }
    notes.push(Note::Snippet(
        "Add the crate to the application".into(),
        format!("cargo add --path {root}/rust"),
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
        "Publish {root} from a repository of its own, where its workflows run. The crate's first version goes out by \
         hand with an API token; then name that repository as its trusted publisher on crates.io, and a tag `vX.Y.Z` \
         releases the next ones."
    )));
    Ok(notes)
}

/// The files of a repository that a plugin and a theme have the same, whichever languages it holds, but
/// for the parts that each language adds to them.
pub(super) fn repository_files(root: &str) -> Vec<(String, &'static str)> {
    [
        ("README.md", "plugin/readme.md.stub"),
        ("CHANGELOG.md", "plugin/changelog.md.stub"),
        ("CONTRIBUTING.md", "plugin/contributing.md.stub"),
        ("SECURITY.md", "plugin/security.md.stub"),
        ("LICENSE", "plugin/license.stub"),
        (".github/dependabot.yml", "plugin/dependabot.yml.stub"),
        (".github/workflows/release.yml", "plugin/release.yml.stub"),
        (".github/workflows/zizmor.yml", "plugin/zizmor.yml.stub"),
        // crates.io's archive holds the crate's directory alone.
        ("rust/LICENSE", "plugin/license.stub"),
        ("rust/.gitignore", "plugin.crate.gitignore.stub"),
        ("rust/deny.toml", "plugin.crate.deny.toml.stub"),
    ]
    .map(|(file, stub)| (format!("{root}/{file}"), stub))
    .into()
}

/// The files of a repository whose frontend `ui` builds, a plugin's or a theme's.
pub(super) fn ui_files(root: &str) -> Vec<(String, &'static str)> {
    [
        ("stylelint.config.mjs", "plugin/stylelint.config.mjs.stub"),
        ("ui/.gitignore", "plugin/gitignore.stub"),
    ]
    .map(|(file, stub)| (format!("{root}/{file}"), stub))
    .into()
}

/// The updates of the crate's dependencies and of the frontend's in `ui`.
pub(super) fn dependabot_with_ui(project: &Project, values: &[(&str, &str)]) -> String {
    format!(
        "{}\n{}",
        part(project, "plugin.crate.dependabot.yml.stub", values),
        part(project, "plugin/dependabot.ui.yml.stub", values)
    )
}

/// Writes the application's `rustfmt.toml` beside the crate, whose source is formatted with it.
pub(super) fn copy_rustfmt(project: &Project, root: &str, notes: &mut Vec<Note>) -> Result<(), String> {
    if project.exists("rustfmt.toml") {
        let file = format!("{root}/rust/rustfmt.toml");
        project.write(&file, &project.read("rustfmt.toml")?)?;
        notes.push(Note::Done(format!("Created {file}.")));
    }
    Ok(())
}

/// Where a crate's migration of its own table goes: the one that a run with `--force` wrote, or a new
/// one named as `make:migration` names it.
fn migration_file(project: &Project, crate_root: &str, table: &str) -> String {
    let directory = format!("{crate_root}/database/migrations");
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

/// What a table of the crate's own adds to its manifest, its source, its CI, its README and its CONTRIBUTING.md: the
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
    engines: String,
}

impl Database {
    fn of(project: &Project, plugin: &Plugin, migration: bool) -> Self {
        if !migration {
            return Self {
                test_job: project.render("plugin.crate.ci.test.yml.stub", &[]),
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
            engines: format!(
                "\n{}",
                part(project, "plugin.crate.contributing.engines.md.stub", &values)
            ),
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
                "        panel.asset_module(AssetModule::embedded(RendererId(\"fixture\"), \"redirects\", BUNDLE, \
                 \"redirects.js\").schema(1))\n"
            ),
            "{plugin}"
        );
        let module = project.read("src/admin/plugins/redirects/dist/redirects.js");
        assert!(module.contains("Built for the `fixture` renderer,"), "{module}");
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
            project.read("tests/admin/redirects_plugin.rs"),
            "//! The Redirects plugin conforms to the panel's plugin contract, which the panel's boot checks.\n\nuse \
             app::admin::plugins::Redirects;\nuse app::models::User;\nuse \
             halogen::testing::assert_plugin_conforms;\nuse support::renderer::Fixture;\n\n#[test]\nfn \
             redirects_conforms() {\n    assert_plugin_conforms::<User, Fixture>(Redirects);\n}\n"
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
        let manifest = project.read(&format!("{root}/rust/Cargo.toml"));
        for line in [
            "name = \"halogen-link-checker\"",
            "description = \"The Link Checker plugin of Halogen panels.\"",
            &format!("rust-version = \"{}\"", env!("CARGO_PKG_RUST_VERSION")),
            "license = \"MIT\"\nrepository = \"https://github.com/halogenhq/halogen-link-checker\"",
            "keywords = [\"halogen\", \"halogen-plugin\"]",
            "categories = [\"web-programming\"]",
            "include = [\"/src\", \"/dist\", \"/resources\", \"/README.md\", \"/LICENSE\"]",
            &format!(
                "halogen = {{ version = \"{}\", default-features = false }}",
                env!("CARGO_PKG_VERSION")
            ),
            &format!(
                "laravel-rust = {{ version = \"{}\", default-features = false }}",
                laravel::VERSION
            ),
            "features = [\"database-sqlite\", \"database-postgres\"]",
            "[features]\ndatabase-sqlite = [\"laravel-rust/database-sqlite\"]",
            "[package.metadata.docs.rs]\nfeatures = [\"database-sqlite\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }
        assert!(!manifest.contains("{{"), "{manifest}");

        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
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
                r#"AssetModule::embedded(RendererId("fixture"), "link-checker", BUNDLE, "link-checker.js").schema(1),"#
            ),
            "{lib}"
        );

        // Its own tests, on Halogen's plugin harness.
        let test = project.read(&format!("{root}/rust/tests/plugin.rs"));
        for line in [
            "use halogen_link_checker::LinkChecker;",
            "use support::renderer::Fixture;",
            "assert_plugin_conforms::<FixtureUser, Fixture>(LinkChecker);",
            "plugin_app(env!(\"CARGO_MANIFEST_DIR\"), panel)",
            "app.get(\"/vendor/link-checker/link-checker.js\").await.assert_ok();",
        ] {
            assert!(test.contains(line), "{line}\n{test}");
        }
        assert!(!project.exists("tests"), "the application's tests stay as they are");

        // The crate's README, and the repository's, with the crate's row in its table of languages.
        let readme = project.read(&format!("{root}/rust/README.md"));
        assert!(readme.contains("cargo add halogen-link-checker"), "{readme}");
        assert!(
            readme.contains(&format!(
                "| halogen | halogen-link-checker |\n|---|---|\n| {HALOGEN_MINOR} | 0.1 |"
            )),
            "{readme}"
        );
        let readme = project.read(&format!("{root}/README.md"));
        for line in [
            "The Link Checker plugin for your [Halogen]",
            "| Laravel | Command | Setup |\n|---|---|---|\n| Rust | `cargo add halogen-link-checker` | [Guide](rust/README.md) |\n",
            "https://github.com/halogenhq/halogen-link-checker/issues",
        ] {
            assert!(readme.contains(line), "{line}\n{readme}");
        }
        // What only its maintainers read, for the crate and the renderer's build.
        let contributing = project.read(&format!("{root}/CONTRIBUTING.md"));
        for line in [
            "DATABASE_URL=postgres://127.0.0.1/link_checker cargo test\n```",
            "components for the `fixture` renderer",
            "npm run watch -- --outDir ../rust/dist",
            "set the version in `rust/Cargo.toml` and `rust/Cargo.lock`",
            "cargo publish --locked --features database-sqlite",
        ] {
            assert!(contributing.contains(line), "{line}\n{contributing}");
        }
        assert!(!contributing.contains("npm test"), "{contributing}");
        assert!(!contributing.contains("mysql"), "{contributing}");
        let security = project.read(&format!("{root}/SECURITY.md"));
        for line in [
            "(https://github.com/halogenhq/halogen-link-checker/security/advisories/new)",
            "`halogen:doctor --advisories`",
            "- **Rust:** send it to [RustSec]",
        ] {
            assert!(security.contains(line), "{line}\n{security}");
        }
        assert!(
            project
                .read(&format!("{root}/CHANGELOG.md"))
                .contains("## [Unreleased]")
        );
        // The licence at the root, and in the crate, whose archive holds its own directory alone.
        let license = project.read(&format!("{root}/LICENSE"));
        assert!(license.starts_with("Copyright (c) The halogen-link-checker contributors\n"));
        assert_eq!(project.read(&format!("{root}/rust/LICENSE")), license);
        // The settings that the crate's source is formatted with, which its workflow checks.
        assert_eq!(
            project.read(&format!("{root}/rust/rustfmt.toml")),
            project.read("rustfmt.toml")
        );

        // The crate's workflow: the lints with a driver and the dependencies' rules, the tests on SQLite and PostgreSQL,
        // the package once the manifest patches nothing, and the API's semver.
        let ci = project.read(&format!("{root}/.github/workflows/rust.yml"));
        for line in [
            "    working-directory: rust\n",
            "cargo clippy --all-targets --locked --features database-sqlite -- -D warnings",
            "run: cargo machete",
            "run: cargo deny --locked check advisories licenses sources",
            "run: cargo deny --locked --exclude-dev check bans",
            "database: [sqlite, postgres]",
            "run: cargo test --locked",
            "if grep -q '^\\[patch\\.crates-io\\]' Cargo.toml; then",
            "    needs: manifest\n    if: needs.manifest.outputs.patched == 'false'\n",
            "for file in dist/link-checker.js; do",
            "run: cargo package --locked --features database-sqlite",
            "obi1kenobi/cargo-semver-checks-action@",
            "manifest-path: rust/Cargo.toml",
            "fetch-depth: 0",
            "${{ github.event.pull_request.base.sha }}",
        ] {
            assert!(ci.contains(line), "{line}\n{ci}");
        }
        assert!(manifest.contains("[package.metadata.cargo-machete.renamed]\nlaravel-rust = \"laravel\"\n"));
        let ui = project.read(&format!("{root}/.github/workflows/ui.yml"));
        for line in [
            "run: npm run build",
            "changed=$(git status --porcelain --ignored --untracked-files=all -- rust go php)",
            "run: npx --yes stylelint@18.2.0 --allow-empty-input '**/*.css'",
        ] {
            assert!(ui.contains(line), "{line}\n{ui}");
        }
        assert!(
            project
                .read(&format!("{root}/.github/workflows/zizmor.yml"))
                .contains("zizmorcore/zizmor-action@")
        );
        // The plugin directory's check in a workflow of its own, which doesn't fail the crate's.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.contains("uses: halogenhq/plugins/.github/workflows/compatibility.yml@v2 "),
            "{compatibility}"
        );
        // It installs Halogen's releases, so it waits for the one that the crate requires.
        assert!(
            compatibility.contains(
                "  rust:\n    needs: rust-manifest\n    if: needs.rust-manifest.outputs.patched == 'false'\n"
            ),
            "{compatibility}"
        );
        assert!(
            compatibility.ends_with(
                "    with:\n      language: rust\n      package: halogen-link-checker\n      \
                 plugin: halogen_link_checker::LinkChecker\n      renderers: fixture\n"
            ),
            "{compatibility}"
        );
        // One tag, which releases the crate once its version is the tag's and it packages.
        let release = project.read(&format!("{root}/.github/workflows/release.yml"));
        for line in [
            "tags: ['v*']",
            "grep -qF \"## [${TAG#v}]\" CHANGELOG.md",
            "echo \"::error::rust/Cargo.toml is at $version, and the tag is $TAG.\"",
            "echo \"::error::rust/Cargo.toml patches crates.io: require a Halogen release, and drop the patch.\"",
            "  rust:\n    needs: check\n",
            "rust-lang/crates-io-auth-action@",
            "id-token: write",
            "https://crates.io/api/v1/crates/halogen-link-checker/${TAG#v}",
            "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
        ] {
            assert!(release.contains(line), "{line}\n{release}");
        }
        let dependabot = project.read(&format!("{root}/.github/dependabot.yml"));
        assert!(
            dependabot.contains("- package-ecosystem: cargo\n    directory: /rust\n"),
            "{dependabot}"
        );
        for (file, _) in repository_files(root).into_iter().chain(ui_files(root)) {
            let text = project.read(&file);
            assert!(!text.replace("${{", "").contains("{{"), "{file}\n{text}");
        }

        // The asset module's build, from the renderer's template, whose output `npm run build` copies into the crate.
        let package: serde_json::Value =
            serde_json::from_str(&project.read(&format!("{root}/ui/package.json"))).unwrap();
        assert_eq!(package["private"], true);
        assert_eq!(
            package["scripts"]["build"],
            "vite build && npm run copy:rust --if-present && npm run copy:go --if-present && npm run copy:php --if-present"
        );
        assert_eq!(
            package["scripts"]["copy:rust"],
            "rm -rf ../rust/dist ../rust/resources/js && cp -R dist ../rust/dist && cp -R resources/js \
             ../rust/resources/js"
        );
        assert!(package["scripts"].get("copy:go").is_none(), "{package}");
        let vite = project.read(&format!("{root}/ui/vite.config.ts"));
        for line in [
            "outDir: 'dist',",
            "entry: 'src/link-checker.ts',",
            "fileName: () => 'link-checker.js'",
            "manifest: 'manifest.json'",
        ] {
            assert!(vite.contains(line), "{line}\n{vite}");
        }
        assert!(project.exists(&format!("{root}/ui/src/link-checker.ts")));
        assert!(project.exists(&format!("{root}/rust/dist/link-checker.js")));
        for directory in ["ui", "rust"] {
            assert!(project.exists(&format!("{root}/{directory}/resources/js/halogen/.gitkeep")));
        }

        assert!(!project.exists("src/admin/plugins"));
        assert!(!project.read("src/admin/mod.rs").contains("plugin"));
        // The renderer of its tests is in its manifest between two releases of Halogen, and `cargo add`'s otherwise.
        let unreleased = Unreleased::of(&project.0, "support");
        assert!(
            manifest.contains(&format!("[dev-dependencies]{}\n", unreleased.renderer)),
            "{manifest}"
        );
        assert!(
            manifest.ends_with(&format!("laravel-rust = \"laravel\"\n{}", unreleased.patch)),
            "{manifest}"
        );
        assert!(notes.contains(&Note::Snippet(
            "Write the crate's lock file, which its workflows build on, and commit it".into(),
            format!("cargo generate-lockfile --manifest-path {root}/rust/Cargo.toml")
        )));
        assert_eq!(
            project.read(&format!("{root}/rust/deny.toml")),
            super::super::stub::builtin("plugin.crate.deny.toml.stub")
        );
        assert!(notes.contains(&Note::Snippet(
            "Add the crate to the application".into(),
            format!("cargo add --path {root}/rust")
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
        let migrations = project.0.join(format!("{root}/rust/database/migrations"));
        let migration = std::fs::read_dir(&migrations)
            .unwrap()
            .flatten()
            .map(|file| file.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(
            matches!(migration.as_slice(), [file] if file.ends_with("_create_link_checker_table.rs") && file.len() == 46),
            "{migration:?}"
        );
        let migration = project.read(&format!("{root}/rust/database/migrations/{}", migration[0]));
        assert!(
            migration.contains(".create(\"link_checker\", move |table| {"),
            "{migration}"
        );
        assert!(migration.contains("tx.driver()"), "{migration}");
        assert!(!migration.contains("{{"), "{migration}");
        assert_eq!(
            project.read(&format!("{root}/rust/build.rs")),
            "// `laravel::db::migrations!` reads `database/migrations` as the crate compiles, so Cargo compiles it \
             again when a\n// migration there is added, changed or renamed.\nfn main() {\n    \
             println!(\"cargo::rerun-if-changed=database/migrations\");\n}\n"
        );

        let manifest = project.read(&format!("{root}/rust/Cargo.toml"));
        for line in [
            "include = [\"/src\", \"/dist\", \"/database\", \"/build.rs\", \"/resources\",",
            "features = [\"database-sqlite\", \"database-postgres\", \"database-mysql\"]",
        ] {
            assert!(manifest.contains(line), "{line}\n{manifest}");
        }
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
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
        let ci = project.read(&format!("{root}/.github/workflows/rust.yml"));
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

        let readme = project.read(&format!("{root}/rust/README.md"));
        assert!(
            readme.contains("\n```\n\nThen run `laravel migrate`, which creates the plugin's table.\n\nThe plugin"),
            "{readme}"
        );
        let contributing = project.read(&format!("{root}/CONTRIBUTING.md"));
        for line in [
            "DATABASE_URL=mariadb://root@127.0.0.1/link_checker cargo test\n```",
            "npm test\nnpm run build",
        ] {
            assert!(contributing.contains(line), "{line}\n{contributing}");
        }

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
        assert!(!project.exists(&format!("{root}/rust/database")));
        assert!(!project.exists(&format!("{root}/rust/build.rs")));
        let manifest = project.read(&format!("{root}/rust/Cargo.toml"));
        assert!(
            manifest.contains("include = [\"/src\", \"/dist\", \"/resources\", \"/README.md\", \"/LICENSE\"]"),
            "{manifest}"
        );
        assert!(!manifest.contains("database-mysql"), "{manifest}");
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        assert!(!lib.contains("migrations"), "{lib}");
        assert!(!lib.contains("Registrar"), "{lib}");
        let ci = project.read(&format!("{root}/.github/workflows/rust.yml"));
        assert!(ci.contains("database: [sqlite, postgres]"), "{ci}");
        assert!(!ci.contains("mysql"), "{ci}");
        // Custom elements are checked on every renderer.
        let compatibility = project.read(&format!("{root}/.github/workflows/compatibility.yml"));
        assert!(
            compatibility.ends_with("      plugin: halogen_rating::Rating\n"),
            "{compatibility}"
        );
        let readme = project.read(&format!("{root}/rust/README.md"));
        assert!(!readme.contains("migrate"), "{readme}");
        assert!(!project.read(&format!("{root}/CONTRIBUTING.md")).contains("mysql"));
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
                .read(&format!("{root}/rust/Cargo.toml"))
                .contains("name = \"acme-halogen-rating\"")
        );
        assert!(!project.read(&format!("{root}/rust/Cargo.toml")).contains("repository"));
        // GitHub reads the links from the file's place in the repository, whose URL the crate doesn't know.
        assert!(
            project
                .read(&format!("{root}/SECURITY.md"))
                .contains("(../../security/advisories/new)")
        );
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        assert!(
            lib.contains(r#"const ID: &'static str = "acme-halogen-rating";"#),
            "{lib}"
        );
        assert!(
            lib.contains(r#"AssetModule::embedded(CustomElements, "acme-halogen-rating", BUNDLE, "rating.js")"#),
            "{lib}"
        );
        assert!(
            notes.contains(&Note::Warn(format!(
                "Set the crate's `repository` in {root}/rust/Cargo.toml, which crates.io links to: pass --repository to \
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
            plugin.contains(r#"AssetModule::embedded(CustomElements, "link-checker", BUNDLE, "link-checker.js")"#),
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
                .read("tests/admin/link_checker_plugin.rs")
                .contains("assert_plugin_conforms::<User, Fixture>(LinkChecker);")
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
        let lib = project.read(&format!("{root}/rust/src/lib.rs"));
        assert!(lib.contains("impl HookComponent for ShopNotice {"), "{lib}");
        // The elements in `ui`, and the crate's copy of them.
        for file in [
            "src/shop.js",
            "src/shop-notice.js",
            "resources/js/halogen/shop-notice.schema.json",
        ] {
            assert_eq!(
                project.read(&format!("{root}/ui/{file}")),
                project.read(&format!("{root}/rust/{}", file.replacen("src/", "dist/", 1))),
                "{file}"
            );
        }
        assert!(
            project
                .read(&format!("{root}/rust/dist/shop-notice.js"))
                .contains("import('../resources/js/halogen/shop-notice.schema').ShopNoticeProps")
        );
        assert!(
            project
                .read(&format!("{root}/rust/resources/js/halogen/shop-notice.schema.json"))
                .contains(r#""title": "ShopNoticeProps""#)
        );
        assert!(notes.contains(&Note::Done(format!("Created {root}/rust/dist/shop-notice.js."))));
        // Its custom elements run on every renderer and need no bundler: `ui`'s workflow runs their cases of the
        // element contract, and the crate takes the renderer for its tests alone.
        let cases = project.read(&format!("{root}/ui/tests/elements.test.ts"));
        assert!(cases.contains("load: () => import('../src/shop.js'),"), "{cases}");
        assert!(cases.contains("component: 'ShopNotice',"), "{cases}");
        let package: serde_json::Value =
            serde_json::from_str(&project.read(&format!("{root}/ui/package.json"))).unwrap();
        assert_eq!(package["scripts"]["test"], "vitest run");
        assert!(!project.exists(&format!("{root}/ui/vite.config.ts")));
        let ci = project.read(&format!("{root}/.github/workflows/rust.yml"));
        assert!(ci.contains("for file in dist/shop.js dist/shop-notice.js; do"), "{ci}");
        assert!(
            project
                .read(&format!("{root}/.github/workflows/ui.yml"))
                .contains("run: npm run test --if-present")
        );
        assert!(notes.contains(&Note::Snippet(
            "Write the crate's lock file, which its workflows build on, and commit it".into(),
            format!("cargo generate-lockfile --manifest-path {root}/rust/Cargo.toml")
        )));
    }
}
