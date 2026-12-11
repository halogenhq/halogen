use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;
use serde_json::{Map, Value};

use super::edit;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// The host's asset module of the panel's renderer, which registers its components and pages, and
/// which the panel loads through `Panel::asset_module` once it is built.
pub(super) const EXTENSIONS: &str = "resources/js/halogen-extensions.ts";

/// The Vite configuration that builds [`EXTENSIONS`], from the renderer's `extensions.vite.config`
/// template, and the URL of what it builds, in the public directory.
const VITE_CONFIG: &str = "vite.halogen.config.ts";
const BUILT: &str = "/build/halogen-extensions.js";

/// The host's custom-element module, which registers its components and pages written as custom
/// elements, a plain ES module that needs no build, and which the panel loads on every renderer.
pub(super) const ELEMENTS: &str = "public/halogen/elements.js";

const PANEL: &str = "src/admin/mod.rs";
const PACKAGE: &str = "package.json";

/// Create a field, column or entry whose component is the host's own, written for the panel's
/// renderer, or with `--element`, a field, column, entry, widget or render hook written as a custom
/// element, which every renderer hosts.
#[command("make:halogen-component")]
pub(super) async fn make_component(
    renderer: Inject<PanelRenderer>,
    /// The component, such as `MapPicker`.
    name: String,
    /// Make a table column rather than a form field.
    #[arg(long, conflicts_with_all = ["entry", "widget", "hook"])]
    column: bool,
    /// Make an entry rather than a form field.
    #[arg(long, conflicts_with_all = ["widget", "hook"])]
    entry: bool,
    /// Make a widget's component, a custom element, rather than a form field.
    #[arg(long, requires = "element", conflicts_with = "hook")]
    widget: bool,
    /// Make a render hook's component, a custom element, rather than a form field.
    #[arg(long, requires = "element")]
    hook: bool,
    /// Write the component as a custom element, which imports no framework, rather than for the
    /// panel's renderer.
    #[arg(long)]
    element: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (column, entry, widget, hook) {
        (true, ..) => Kind::Column,
        (_, true, ..) => Kind::Entry,
        (_, _, true, _) => Kind::Widget,
        (.., true) => Kind::Hook,
        _ => Kind::Field,
    };
    let target = match element {
        true => Module::Elements,
        false => Module::Extensions(&renderer),
    };
    report(
        console,
        flags
            .without_model("make:halogen-component")
            .and_then(|()| make(&base, &target, &name, kind, flags.force)),
    )
}

/// What a custom component is in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Field,
    Column,
    Entry,
    /// A widget's content, which only a custom element renders here: the renderer's contract has no
    /// widget of its own.
    Widget,
    /// A render hook's component, which only a custom element renders here, as a widget.
    Hook,
}

impl Kind {
    /// The kind's Rust trait, by its path, its sentence's start, and the contract's name of its stub.
    fn parts(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Field => ("halogen::custom::CustomField", "A form field whose control", "field"),
            Self::Column => ("halogen::custom::CustomColumn", "A table column whose cells", "column"),
            Self::Entry => ("halogen::custom::CustomEntry", "An entry whose value", "entry"),
            Self::Widget => ("halogen::widgets::CustomWidget", "A widget whose content", "widget"),
            Self::Hook => ("halogen::HookComponent", "A render hook whose component", "hook"),
        }
    }
}

/// The asset module that registers a generated component or page: the host's module for the
/// panel's renderer, or its custom-element module.
pub(crate) enum Module<'a> {
    Extensions(&'a PanelRenderer),
    Elements,
}

impl Module<'_> {
    /// The file of a component or page `kebab` in `directory`, `components` or `pages`.
    pub(super) fn file(&self, directory: &str, kebab: &str) -> String {
        match self {
            Self::Extensions(renderer) => format!("resources/js/halogen/{directory}/{kebab}.{}", renderer.extension),
            Self::Elements => format!("public/halogen/{directory}/{kebab}.js"),
        }
    }

    /// Registers the component or page `name`, written at `file`, with the registry's `function`, or as
    /// a custom element `tag`, with the import the module needs, and loads the module in the panel whose
    /// file is `panel`. A missing module is created, with what builds it (`create`).
    #[expect(clippy::too_many_arguments, reason = "each says where the registration goes")]
    pub(super) fn register(
        &self,
        project: &Project,
        panel: &str,
        function: &str,
        name: &str,
        tag: &str,
        file: &str,
        notes: &mut Vec<Note>,
    ) -> Result<(), String> {
        let (entry, directory) = match self {
            Self::Extensions(_) => (EXTENSIONS, "resources/js/"),
            Self::Elements => (ELEMENTS, "public/halogen/"),
        };
        let import = file.strip_prefix(directory).unwrap_or(file);
        let (function, registration) = match self {
            // Vite resolves the component's extension, as the renderer's own imports leave it out.
            Self::Extensions(_) => {
                let import = import.rsplit_once('.').map_or(import, |(path, _)| path);
                (function, format!("{function}('{name}', () => import('./{import}'));"))
            }
            Self::Elements => (
                "registerHalogenElement",
                format!("registerHalogenElement('{name}', '{tag}', () => import('./{import}'));"),
            ),
        };
        let source = match project.read(entry) {
            Ok(source) => source,
            Err(_) => self.create(project, notes)?,
        };
        self.load_in(project, panel, notes)?;
        register_in(project, entry, &source, function, &registration, notes)
    }

    /// The header of a new module. For the renderer's module, it writes the Vite configuration that
    /// builds it from the renderer's template, with the panel's modules left external, and the scripts
    /// that run it.
    fn create(&self, project: &Project, notes: &mut Vec<Note>) -> Result<String, String> {
        match self {
            Self::Extensions(renderer) => {
                // The specifiers that the panel's import map resolves, so the build can't drift from it.
                let external = renderer
                    .shared_modules()
                    .map(|(specifier, _)| format!("'{specifier}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let config = render(
                    &project.renderer_stub(renderer, "extensions.vite.config"),
                    &[("external", &external)],
                );
                if !project.exists(VITE_CONFIG) {
                    project.write(VITE_CONFIG, &config)?;
                    notes.push(Note::Done(format!("Created {VITE_CONFIG}.")));
                }
                add_scripts(project, notes)?;
                let packages = std::iter::once(renderer.package)
                    .chain(imported_packages(&config))
                    .collect::<Vec<_>>()
                    .join(" ");
                notes.push(Note::Snippet(
                    "Install the renderer's package and the build's, then build the module".into(),
                    format!("npm install --save-dev {packages}\nnpm run build:halogen"),
                ));
                Ok(
                    "// Registers the host's components and pages with the panel, which loads it through \
                    `Panel::asset_module`.\n"
                        .to_owned(),
                )
            }
            Self::Elements => Ok(
                "// Registers the host's components and pages written as custom elements, which every renderer \
                hosts. A plain ES\n// module that imports no framework and needs no build, which the panel \
                loads through `Panel::asset_module`.\n"
                    .to_owned(),
            ),
        }
    }

    /// Loads the module in the panel whose file is `panel`, unless the panel loads it already.
    fn load_in(&self, project: &Project, panel: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        match self {
            Self::Extensions(renderer) => load_in_panel(
                project,
                panel,
                &format!(
                    r#".asset_module(halogen::AssetModule::new::<{}>("{BUILT}"))"#,
                    renderer.path
                ),
                BUILT,
                notes,
            ),
            Self::Elements => load_in_panel(
                project,
                panel,
                r#".asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))"#,
                "/halogen/elements.js",
                notes,
            ),
        }
    }
}

/// Adds the scripts that build the renderer's module once and on each change, `build:halogen` and
/// `watch:halogen`, to the project's `package.json`, which it creates as an ES module package when
/// there is none, in the indentation that the file has.
fn add_scripts(project: &Project, notes: &mut Vec<Note>) -> Result<(), String> {
    let source = project.read(PACKAGE).ok();
    let mut manifest: Map<String, Value> = match &source {
        Some(source) => serde_json::from_str(source).map_err(|error| format!("{PACKAGE} isn't JSON: {error}."))?,
        None => Map::from_iter([
            ("private".to_owned(), Value::Bool(true)),
            ("type".to_owned(), Value::from("module")),
        ]),
    };
    let scripts = manifest
        .entry("scripts")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| format!("The scripts of {PACKAGE} aren't an object."))?;
    let build = format!("vite build --config {VITE_CONFIG}");
    let mut added = Vec::new();
    for (script, command) in [
        ("build:halogen", build.clone()),
        ("watch:halogen", format!("{build} --watch")),
    ] {
        if !scripts.contains_key(script) {
            scripts.insert(script.to_owned(), Value::from(command));
            added.push(script);
        }
    }
    if added.is_empty() {
        return Ok(());
    }
    // npm's own two spaces, unless the file indents otherwise.
    let indent = source
        .as_deref()
        .and_then(|source| source.lines().nth(1))
        .map(|line| &line[..line.len() - line.trim_start().len()])
        .filter(|indent| !indent.is_empty())
        .unwrap_or("  ");
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(indent.as_bytes());
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    serde::Serialize::serialize(&manifest, &mut serializer).map_err(|error| error.to_string())?;
    project.write(PACKAGE, &(String::from_utf8_lossy(&out).into_owned() + "\n"))?;
    notes.push(Note::Done(format!(
        "Added {} to the scripts of {PACKAGE}.",
        added.join(" and ")
    )));
    Ok(())
}

/// The npm packages that the module `source` imports, such as `vite` and `@scope/plugin` from
/// `import plugin from '@scope/plugin/sub'`, in their order, without Node's own modules.
fn imported_packages(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .filter(|line| line.starts_with("import "))
        .filter_map(|line| line.rsplit_once(" from "))
        .map(|(_, specifier)| specifier.trim().trim_end_matches(';').trim_matches(['\'', '"']))
        .filter(|specifier| !specifier.starts_with('.') && !specifier.starts_with("node:"))
        .map(|specifier| {
            let parts = if specifier.starts_with('@') { 2 } else { 1 };
            let end = specifier
                .match_indices('/')
                .nth(parts - 1)
                .map_or(specifier.len(), |(at, _)| at);
            &specifier[..end]
        })
}

/// Adds `call`, which loads the module at `url`, to the panel whose file is `panel`, unless the panel
/// loads that URL already; a note gives the call when there's no panel to add it to.
fn load_in_panel(project: &Project, panel: &str, call: &str, url: &str, notes: &mut Vec<Note>) -> Result<(), String> {
    let source = project.read(panel).ok();
    if source
        .as_deref()
        .is_some_and(|source| source.contains(&format!("\"{url}\"")))
    {
        return Ok(());
    }
    match source.as_deref().and_then(|source| edit::add_to_panel(source, call)) {
        Some(edited) => {
            project.write(panel, &edited)?;
            notes.push(Note::Done(format!("Loaded the module in the panel in {panel}.")));
        }
        None => notes.push(Note::Snippet(
            format!("Load the module in the panel in {panel}"),
            call.to_owned(),
        )),
    }
    Ok(())
}

/// The tag of the host's custom element `kebab`: Angular's `app-` prefix for an application's own
/// elements, which gives a one-word name the hyphen that every custom element's name has.
pub(super) fn app_tag(kebab: &str) -> String {
    format!("app-{kebab}")
}

/// Writes `src/admin/components/<name>.rs` and its component, from the renderer's template or the
/// custom element's, under the project at `base`, and registers the component in `module`.
pub(crate) fn make(base: &Path, module: &Module, name: &str, kind: Kind, force: bool) -> Result<Vec<Note>, String> {
    let (studly, snake, kebab) = (name.studly(), name.snake(), name.kebab());
    let project = Project { base };
    let file = format!("src/admin/components/{snake}.rs");
    let component = module.file("components", &kebab);
    let schema = format!("resources/js/halogen/{kebab}.schema.json");
    for file in [&file, &component, &schema] {
        project.refuse_existing(file, force)?;
    }

    let (trait_path, what, contract) = kind.parts();
    let trait_name = trait_path.rsplit("::").next().unwrap_or(trait_path);
    let props = match kind {
        Kind::Widget => studly.clone(),
        _ => format!("{studly}Props"),
    };
    let tag = app_tag(&kebab);
    let types = format!("../../../resources/js/halogen/{kebab}.schema");
    let title = studly.headline();
    let values = [
        ("name", studly.as_str()),
        ("kebab", &kebab),
        ("trait", trait_name),
        ("trait_path", trait_path),
        ("what", what),
        ("props", &props),
        ("tag", &tag),
        ("types", &types),
        ("title", &title),
    ];
    let mut notes = Vec::new();
    let rust_stub = match kind {
        Kind::Widget => "component.widget.rs.stub",
        _ => "component.rs.stub",
    };
    project.write(&file, &render(&project.stub(rust_stub), &values))?;
    notes.push(Note::Done(format!("Created {file}.")));
    project.write(&schema, &render(&project.stub("component.schema.json.stub"), &values))?;
    notes.push(Note::Done(format!("Created {schema}.")));
    let components = "src/admin/components/mod.rs";
    let source = project.read(components).unwrap_or_default();
    let exported = match kind {
        Kind::Widget => studly.clone(),
        _ => format!("{{{studly}, {props}}}"),
    };
    project.write(components, &edit::add_module(&source, &snake, &exported))?;
    if let Ok(source) = project.read("src/admin/mod.rs") {
        let declared = edit::add_public_module(&source, "components");
        if declared != source {
            project.write("src/admin/mod.rs", &declared)?;
        }
    }

    let template = match module {
        Module::Extensions(renderer) => project.renderer_stub(renderer, &format!("component.{contract}")),
        Module::Elements => project.stub(&format!("element.{contract}.js.stub")),
    };
    project.write(&component, &render(&template, &values))?;
    notes.push(Note::Done(format!("Created {component}.")));
    module.register(
        &project,
        PANEL,
        "registerHalogenComponent",
        &studly,
        &tag,
        &component,
        &mut notes,
    )?;
    let (entry, built) = match module {
        Module::Extensions(_) => (EXTENSIONS, ", run `npm run build:halogen`"),
        Module::Elements => (ELEMENTS, ""),
    };
    let using = match kind {
        Kind::Widget => format!("as the `Content` of a `Widget`, with `{trait_name}` in scope"),
        Kind::Hook => format!("as `panel.render_hook::<{studly}>(RenderHook::BodyEnd, {props} {{}})`"),
        _ => format!("as `{studly}::new(Model::column, {props} {{}})`, with `{trait_name}` in scope"),
    };
    notes.push(Note::Warn(format!(
        "Describe `{props}` in resources/js/halogen/{kebab}.schema.json, from which `npx json2ts -i \
         'resources/js/halogen/*.schema.json' -o resources/js/halogen` generates its TypeScript{built}, and use the \
         component {using}. {entry} registers it."
    )));
    Ok(notes)
}

/// Adds `registration`, a call of the registry's `function`, to the module `entry`, whose `source` is
/// as it stands or as it starts, with the import it needs.
fn register_in(
    project: &Project,
    entry: &str,
    source: &str,
    function: &str,
    registration: &str,
    notes: &mut Vec<Note>,
) -> Result<(), String> {
    if source.contains(registration) {
        return Ok(());
    }
    let mut lines: Vec<String> = source.trim_end().lines().map(str::to_owned).collect();
    let imports_end = |lines: &[String]| {
        lines.iter().rposition(|line| line.starts_with("import ")).map_or_else(
            || lines.iter().take_while(|line| line.starts_with("//")).count(),
            |i| i + 1,
        )
    };
    match lines
        .iter()
        .position(|line| line.ends_with(&format!("from '{REGISTRY}';")))
    {
        Some(at) => {
            let names = lines[at]
                .split(['{', '}'])
                .nth(1)
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .chain([function])
                .collect::<std::collections::BTreeSet<_>>();
            lines[at] = format!(
                "import {{ {} }} from '{REGISTRY}';",
                names.into_iter().collect::<Vec<_>>().join(", ")
            );
        }
        None => {
            let at = imports_end(&lines);
            lines.insert(at, format!("import {{ {function} }} from '{REGISTRY}';"));
        }
    }
    let at = imports_end(&lines);
    if lines.get(at).is_none_or(|line| !line.is_empty()) {
        lines.insert(at, String::new());
    }
    lines.push(registration.into());
    project.write(entry, &(lines.join("\n") + "\n"))?;
    notes.push(Note::Done(format!("Registered it in {entry}.")));
    Ok(())
}

/// The module of the register functions, which the panel's import map resolves to its own.
const REGISTRY: &str = "@halogenhq/core/registry";

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::renderer::fixture::Fixture;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-component-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let scratch = Self(dir);
            scratch.write("src/admin/mod.rs", "pub mod resources;\n\nuse halogen::Panel;\n");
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
    fn a_field_has_typed_props_a_control_and_a_registration() {
        let project = Scratch::new("field");

        let renderer = PanelRenderer::of::<Fixture>();
        let module = Module::Extensions(&renderer);
        let notes = make(&project.0, &module, "MapPicker", Kind::Field, false).unwrap();

        let rust = project.read("src/admin/components/map_picker.rs");
        assert!(rust.contains("use halogen::custom::CustomField;\n"), "{rust}");
        assert!(rust.contains("impl CustomField for MapPicker {"), "{rust}");
        assert!(rust.contains(r#"const COMPONENT: &'static str = "MapPicker";"#));
        assert!(
            project
                .read("resources/js/halogen/map-picker.schema.json")
                .contains(r#""title": "MapPickerProps""#)
        );
        assert_eq!(
            project.read("src/admin/components/mod.rs"),
            "mod map_picker;\n\npub use map_picker::{MapPicker, MapPickerProps};\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod components;"));
        // The renderer's template, in its extension.
        let control = project.read("resources/js/halogen/components/map-picker.js");
        assert_eq!(
            control,
            render(renderer.stub("component.field").unwrap().1, &[("name", "MapPicker")])
        );
        // A loader, which imports nothing of a framework.
        assert_eq!(
            project.read(EXTENSIONS),
            "// Registers the host's components and pages with the panel, which loads it through \
             `Panel::asset_module`.\nimport { registerHalogenComponent } from '@halogenhq/core/registry';\n\n\
             registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));\n"
        );
        // With no panel to add the call to, a note gives it.
        assert!(notes.iter().any(|note| matches!(note, Note::Snippet(_, code)
            if code.contains("AssetModule::new::<support::renderer::Fixture>(\"/build/halogen-extensions.js\")"))));
        // The build, from the renderer's template, leaves external every specifier of the import map, Halogen's
        // and the renderer's, and its scripts run it.
        let config = project.read(VITE_CONFIG);
        assert!(
            config.contains(
                "external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@halogenhq/fixture']"
            ),
            "{config}"
        );
        assert_eq!(
            project.read(PACKAGE),
            "{\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": {\n    \"build:halogen\": \"vite build \
             --config vite.halogen.config.ts\",\n    \"watch:halogen\": \"vite build --config vite.halogen.config.ts \
             --watch\"\n  }\n}\n"
        );
        // The renderer's package, and what the build's configuration imports.
        assert!(notes.contains(&Note::Snippet(
            "Install the renderer's package and the build's, then build the module".into(),
            "npm install --save-dev @halogenhq/fixture vite\nnpm run build:halogen".into()
        )));

        let notes = make(&project.0, &module, "MapPicker", Kind::Field, true).unwrap();
        assert_eq!(project.read(EXTENSIONS).matches("'MapPicker'").count(), 1);
        assert!(
            !notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(title, _) if title.starts_with("Install"))),
            "the module exists now"
        );
    }

    #[test]
    fn a_new_module_is_built_by_the_projects_scripts_and_loaded_in_its_panel() {
        let project = Scratch::new("pipeline");
        project.write(
            PANEL,
            "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        \
             .resource::<resources::PostResource>()\n}\n",
        );
        project.write(
            PACKAGE,
            "{\n    \"name\": \"forge\",\n    \"scripts\": {\n        \"build:theme\": \"tailwindcss\",\n        \
             \"watch:halogen\": \"ours\"\n    },\n    \"devDependencies\": {}\n}\n",
        );
        project.write(VITE_CONFIG, "// ours\n");

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = make(
            &project.0,
            &Module::Extensions(&renderer),
            "MapPicker",
            Kind::Field,
            false,
        )
        .unwrap();

        // As rustfmt formats the call.
        assert!(project.read(PANEL).contains(
            "        .resource::<resources::PostResource>()\n        \
             .asset_module(halogen::AssetModule::new::<support::renderer::Fixture>(\n            \
             \"/build/halogen-extensions.js\",\n        ))\n}"
        ));
        assert!(notes.contains(&Note::Done(format!("Loaded the module in the panel in {PANEL}."))));
        // The project's own configuration and scripts stay, in their order and indentation.
        assert_eq!(project.read(VITE_CONFIG), "// ours\n");
        assert_eq!(
            project.read(PACKAGE),
            "{\n    \"name\": \"forge\",\n    \"scripts\": {\n        \"build:theme\": \"tailwindcss\",\n        \
             \"watch:halogen\": \"ours\",\n        \"build:halogen\": \"vite build --config vite.halogen.config.ts\"\n    \
             },\n    \"devDependencies\": {}\n}\n"
        );
        assert!(notes.contains(&Note::Done(
            "Added build:halogen to the scripts of package.json.".into()
        )));

        // A panel that loads the module already keeps its call.
        fs::remove_file(project.0.join(EXTENSIONS)).unwrap();
        let panel = project.read(PANEL);
        make(&project.0, &Module::Extensions(&renderer), "Rating", Kind::Entry, false).unwrap();
        assert_eq!(project.read(PANEL), panel);
    }

    #[test]
    fn a_component_keeps_the_props_schema_of_a_page_of_its_name() {
        let project = Scratch::new("schema-collision");
        project.write(
            "resources/js/halogen/reports.schema.json",
            r#"{ "title": "ReportsProps" }"#,
        );

        assert_eq!(
            make(&project.0, &Module::Elements, "Reports", Kind::Field, false).unwrap_err(),
            "resources/js/halogen/reports.schema.json already exists. Pass --force to overwrite it."
        );
        assert!(!project.0.join("src/admin/components/reports.rs").exists());
        assert_eq!(
            project.read("resources/js/halogen/reports.schema.json"),
            r#"{ "title": "ReportsProps" }"#
        );
    }

    #[test]
    fn the_packages_of_a_build_are_what_its_configuration_imports() {
        let config = "// Builds it.\nimport legacy from '@vitejs/plugin-legacy';\nimport { defineConfig } from \"vite\";\n\
                      import { join } from 'node:path';\nimport tokens from './tokens';\nimport x from '@scope/kit/sub';\n";
        assert_eq!(
            imported_packages(config).collect::<Vec<_>>(),
            ["@vitejs/plugin-legacy", "vite", "@scope/kit"]
        );
    }

    #[test]
    fn columns_and_entries_implement_their_traits() {
        let project = Scratch::new("kinds");
        let renderer = PanelRenderer::of::<Fixture>();
        let module = Module::Extensions(&renderer);

        make(&project.0, &module, "Sparkline", Kind::Column, false).unwrap();
        make(&project.0, &module, "Rating", Kind::Entry, false).unwrap();

        assert!(
            project
                .read("src/admin/components/sparkline.rs")
                .contains("impl CustomColumn for Sparkline {")
        );
        assert!(
            project
                .read("resources/js/halogen/components/sparkline.js")
                .contains("A cell of the `Sparkline` column.")
        );
        assert!(
            project
                .read("src/admin/components/rating.rs")
                .contains("impl CustomEntry for Rating {")
        );
        assert!(
            project
                .read("resources/js/halogen/components/rating.js")
                .contains("The `Rating` entry.")
        );
        assert_eq!(
            make(&project.0, &module, "Rating", Kind::Entry, false).unwrap_err(),
            "src/admin/components/rating.rs already exists. Pass --force to overwrite it."
        );
    }

    #[test]
    fn an_element_is_a_framework_free_module_that_every_renderer_hosts() {
        let project = Scratch::new("element");

        let notes = make(&project.0, &Module::Elements, "MapPicker", Kind::Field, false).unwrap();

        assert!(
            project
                .read("src/admin/components/map_picker.rs")
                .contains("impl CustomField for MapPicker {")
        );
        let element = project.read("public/halogen/components/map-picker.js");
        assert!(element.contains("class MapPicker extends HTMLElement {"), "{element}");
        assert!(
            element.contains("import('@halogenhq/core').HalogenFieldElement<import('../../../resources/js/halogen/map-picker.schema').MapPickerProps>"),
            "{element}"
        );
        assert!(element.contains("new CustomEvent('halogen-change', { bubbles: true, detail: this.#input.value })"));
        assert!(
            element.ends_with("customElements.define('app-map-picker', MapPicker);\n"),
            "{element}"
        );
        assert!(!element.contains("{{"), "{element}");
        // Registered with its tag by a loader, in a module that needs no build, on every renderer.
        let elements = project.read(ELEMENTS);
        assert!(
            elements.ends_with(
                "import { registerHalogenElement } from '@halogenhq/core/registry';\n\nregisterHalogenElement('MapPicker', \
                 'app-map-picker', () => import('./components/map-picker.js'));\n"
            ),
            "{elements}"
        );
        assert!(!project.0.join(EXTENSIONS).exists());
        assert!(notes.contains(&Note::Snippet(
            format!("Load the module in the panel in {PANEL}"),
            r#".asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))"#.into()
        )));

        // Each kind has its element; a one-word name takes the application's prefix for its tag's hyphen.
        for (name, kind, rust, element) in [
            (
                "Sparkline",
                Kind::Column,
                "impl CustomColumn for Sparkline {",
                "HalogenColumnElement<",
            ),
            (
                "Rating",
                Kind::Entry,
                "impl CustomEntry for Rating {",
                "HalogenEntryElement<",
            ),
            (
                "SalesMap",
                Kind::Widget,
                "impl CustomWidget for SalesMap {",
                "HalogenWidgetElement<",
            ),
            (
                "Banner",
                Kind::Hook,
                "impl HookComponent for Banner {",
                "HalogenHookElement<",
            ),
        ] {
            make(&project.0, &Module::Elements, name, kind, false).unwrap();
            let kebab = name.kebab();
            let source = project.read(&format!("src/admin/components/{}.rs", name.snake()));
            assert!(source.contains(rust), "{source}");
            let module = project.read(&format!("public/halogen/components/{kebab}.js"));
            assert!(module.contains(element), "{module}");
            assert!(
                module.contains(&format!("customElements.define('app-{kebab}', {name});")),
                "{module}"
            );
            assert!(!module.contains("{{"), "{module}");
            assert!(
                project
                    .read(ELEMENTS)
                    .contains(&format!("registerHalogenElement('{name}', 'app-{kebab}',"))
            );
        }
        // A widget's props are the widget itself.
        let widget = project.read("src/admin/components/sales_map.rs");
        assert!(widget.contains("use halogen::widgets::CustomWidget;"), "{widget}");
        assert!(widget.contains("pub struct SalesMap {}"), "{widget}");
        assert!(
            project
                .read("public/halogen/components/sales-map.js")
                .contains("halogen/sales-map.schema').SalesMap>")
        );
        assert!(
            project
                .read("src/admin/components/banner.rs")
                .contains("use halogen::HookComponent;")
        );
        assert_eq!(project.read(ELEMENTS).matches("import ").count(), 1);
    }
}
