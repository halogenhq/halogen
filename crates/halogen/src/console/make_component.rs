use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// The host's asset module of the panel's renderer, which registers its components and pages, and
/// which the panel loads through `Panel::asset_module` once it is built.
pub(super) const EXTENSIONS: &str = "resources/js/halogen-extensions.ts";

/// The host's custom-element module, which registers its components and pages written as custom
/// elements, a plain ES module that needs no build, and which the panel loads on every renderer.
pub(super) const ELEMENTS: &str = "public/halogen/elements.js";

/// Create a field, column or entry whose component is the host's own, written for the panel's
/// renderer, or with `--element`, a field, column, entry, widget or render hook written as a custom
/// element, which every renderer hosts.
#[command("make:halogen-component")]
pub async fn make_component(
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
    /// a custom element `tag`, with the import the module needs. A missing module is created, and the
    /// notes then say how to build it, from the renderer's template, and how to load it.
    pub(super) fn register(
        &self,
        project: &Project,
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
        let source = project.read(entry).unwrap_or_else(|_| self.create(project, notes));
        register_in(project, entry, &source, function, &registration, notes)
    }

    /// The header of a new module, after the notes on building and loading it.
    fn create(&self, project: &Project, notes: &mut Vec<Note>) -> String {
        match self {
            Self::Extensions(renderer) => {
                // The specifiers that the panel's import map resolves, so the build can't drift from it.
                let external = renderer
                    .shared_modules()
                    .map(|(specifier, _)| format!("'{specifier}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                notes.push(Note::Snippet(
                    format!("Build {EXTENSIONS} into public/build with the panel's modules left external"),
                    render(
                        &project.renderer_stub(renderer, "extensions.vite.config"),
                        &[("external", &external)],
                    ),
                ));
                notes.push(Note::Snippet(
                    "Load it in the panel".into(),
                    format!(
                        r#".asset_module(halogen::AssetModule::new::<{}>("/build/halogen-extensions.js"))"#,
                        renderer.path
                    ),
                ));
                "// Registers the host's components and pages with the panel, which loads it through \
                 `Panel::asset_module`.\n"
                    .to_owned()
            }
            Self::Elements => {
                notes.push(Note::Snippet(
                    "Load it in the panel, on whatever renderer draws it".into(),
                    r#".asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))"#
                        .into(),
                ));
                "// Registers the host's components and pages written as custom elements, which every renderer \
                 hosts. A plain ES\n// module that imports no framework and needs no build, which the panel loads \
                 through `Panel::asset_module`.\n"
                    .to_owned()
            }
        }
    }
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
    for file in [&file, &component] {
        project.refuse_existing(file, force)?;
    }

    let (trait_path, what, contract) = kind.parts();
    let trait_name = trait_path.rsplit("::").next().unwrap_or(trait_path);
    let props = match kind {
        Kind::Widget => studly.clone(),
        _ => format!("{studly}Props"),
    };
    let tag = app_tag(&kebab);
    let types = format!("../../../resources/js/halogen/{kebab}.gen");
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
        "registerHalogenComponent",
        &studly,
        &tag,
        &component,
        &mut notes,
    )?;
    let (entry, built) = match module {
        Module::Extensions(_) => (EXTENSIONS, format!(", build {EXTENSIONS}")),
        Module::Elements => (ELEMENTS, String::new()),
    };
    let using = match kind {
        Kind::Widget => format!("as the `Content` of a `Widget`, with `{trait_name}` in scope"),
        Kind::Hook => format!("as `panel.render_hook::<{studly}>(RenderHook::BodyEnd, {props} {{}})`"),
        _ => format!("as `{studly}::new(Model::column, {props} {{}})`, with `{trait_name}` in scope"),
    };
    notes.push(Note::Warn(format!(
        "Run `cargo test` to export `{props}` to resources/js/halogen/{kebab}.gen.ts{built}, and use the component \
         {using}. {entry} registers it."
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
        assert!(rust.contains(r#"export_to = "../resources/js/halogen/map-picker.gen.ts""#));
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
        assert!(notes.iter().any(|note| matches!(note, Note::Snippet(_, code)
            if code.contains("AssetModule::new::<support::renderer::Fixture>(\"/build/halogen-extensions.js\")"))));
        // The build leaves external every specifier of the import map, Halogen's and the renderer's.
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(
                    "external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@halogenhq/fixture']"
                ))),
            "{notes:?}"
        );

        let notes = make(&project.0, &module, "MapPicker", Kind::Field, true).unwrap();
        assert_eq!(project.read(EXTENSIONS).matches("'MapPicker'").count(), 1);
        assert!(
            !notes.iter().any(|note| matches!(note, Note::Snippet(..))),
            "the module exists now"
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
            element.contains("import('@halogenhq/core').HalogenFieldElement<import('../../../resources/js/halogen/map-picker.gen').MapPickerProps>"),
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
            "Load it in the panel, on whatever renderer draws it".into(),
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
                .contains("halogen/sales-map.gen').SalesMap>")
        );
        assert!(
            project
                .read("src/admin/components/banner.rs")
                .contains("use halogen::HookComponent;")
        );
        assert_eq!(project.read(ELEMENTS).matches("import ").count(), 1);
    }
}
