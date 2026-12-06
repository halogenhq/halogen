use std::path::Path;

use laravel::console::{Console, command};
use laravel::prelude::Inject;
use laravel::str::Str;

use super::edit;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;
use crate::renderer::PanelRenderer;

/// The host's asset module, which registers its components and pages, and which the panel loads
/// through `Panel::asset_module` once it is built.
pub(super) const EXTENSIONS: &str = "resources/js/halogen-extensions.ts";

/// Create a field, column or entry whose component is the host's own, written for the panel's renderer.
#[command("make:halogen-component")]
pub async fn make_component(
    renderer: Inject<PanelRenderer>,
    /// The component, such as `MapPicker`.
    name: String,
    /// Make a table column rather than a form field.
    #[arg(long, conflicts_with = "entry")]
    column: bool,
    /// Make an entry rather than a form field.
    #[arg(long)]
    entry: bool,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (column, entry) {
        (true, _) => Kind::Column,
        (_, true) => Kind::Entry,
        _ => Kind::Field,
    };
    report(
        console,
        flags
            .without_model("make:halogen-component")
            .and_then(|()| make(&base, &renderer, &name, kind, flags.force)),
    )
}

/// What a custom component is in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Field,
    Column,
    Entry,
}

/// Writes `src/admin/components/<name>.rs` and its component, from the `renderer`'s template, under
/// the project at `base`, and registers the component in the asset module.
pub(crate) fn make(
    base: &Path,
    renderer: &PanelRenderer,
    name: &str,
    kind: Kind,
    force: bool,
) -> Result<Vec<Note>, String> {
    let (studly, snake, kebab) = (name.studly(), name.snake(), name.kebab());
    let project = Project { base };
    let file = format!("src/admin/components/{snake}.rs");
    let component = format!("resources/js/halogen/components/{kebab}.{}", renderer.extension);
    for file in [&file, &component] {
        if project.path(file).exists() && !force {
            return Err(format!("{file} already exists. Pass --force to overwrite it."));
        }
    }

    let (trait_name, what, stub) = match kind {
        Kind::Field => ("CustomField", "A form field whose control", "component.field"),
        Kind::Column => ("CustomColumn", "A table column whose cells", "component.column"),
        Kind::Entry => ("CustomEntry", "An entry whose value", "component.entry"),
    };
    let values = [
        ("name", studly.as_str()),
        ("kebab", &kebab),
        ("trait", trait_name),
        ("what", what),
    ];
    let mut notes = Vec::new();
    project.write(&file, &render(&project.stub("component.rs.stub"), &values))?;
    notes.push(Note::Done(format!("Created {file}.")));
    let components = "src/admin/components/mod.rs";
    let source = project.read(components).unwrap_or_default();
    let exported = edit::add_module(&source, &snake, &format!("{{{studly}, {studly}Props}}"));
    project.write(components, &exported)?;
    if let Ok(source) = project.read("src/admin/mod.rs") {
        let declared = edit::add_public_module(&source, "components");
        if declared != source {
            project.write("src/admin/mod.rs", &declared)?;
        }
    }

    project.write(&component, &render(&project.renderer_stub(renderer, stub), &values))?;
    notes.push(Note::Done(format!("Created {component}.")));
    let registration = format!("registerHalogenComponent('{studly}', () => import('./halogen/components/{kebab}'));");
    register_in_extensions(
        &project,
        renderer,
        "registerHalogenComponent",
        &registration,
        &mut notes,
    )?;
    notes.push(Note::Warn(format!(
        "Run `cargo test` to export `{studly}Props` to resources/js/halogen/{kebab}.gen.ts, build {EXTENSIONS}, and use \
         the component as `{studly}::new(Model::column, {studly}Props {{}})`, with `{trait_name}` in scope."
    )));
    Ok(notes)
}

/// Adds `registration`, a call of the registry's `function` with a loader, to the asset module with
/// the import it needs. A missing module is created, and the notes then say how to build it, from
/// the `renderer`'s template, and how to load it.
pub(super) fn register_in_extensions(
    project: &Project,
    renderer: &PanelRenderer,
    function: &str,
    registration: &str,
    notes: &mut Vec<Note>,
) -> Result<(), String> {
    let source = project.read(EXTENSIONS).unwrap_or_else(|_| {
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
        HEADER.to_owned()
    });
    if source.contains(registration) {
        return Ok(());
    }
    let mut lines: Vec<String> = source.trim_end().lines().map(str::to_owned).collect();
    let imports_end = |lines: &[String]| {
        lines
            .iter()
            .rposition(|line| line.starts_with("import "))
            .map_or(1, |i| i + 1)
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
    project.write(EXTENSIONS, &(lines.join("\n") + "\n"))?;
    notes.push(Note::Done(format!("Registered it in {EXTENSIONS}.")));
    Ok(())
}

/// The module of the register functions, which the panel's import map resolves to its own.
const REGISTRY: &str = "@halogenhq/core/registry";

const HEADER: &str =
    "// Registers the host's components and pages with the panel, which loads it through `Panel::asset_module`.\n";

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
        let notes = make(&project.0, &renderer, "MapPicker", Kind::Field, false).unwrap();

        let rust = project.read("src/admin/components/map_picker.rs");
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
            format!(
                "{HEADER}import {{ registerHalogenComponent }} from '@halogenhq/core/registry';\n\n\
                 registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));\n"
            )
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains("asset_module")))
        );
        // The build leaves external every specifier of the import map, Halogen's and the renderer's.
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains(
                    "external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@halogenhq/fixture']"
                ))),
            "{notes:?}"
        );

        let notes = make(&project.0, &renderer, "MapPicker", Kind::Field, true).unwrap();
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

        make(&project.0, &renderer, "Sparkline", Kind::Column, false).unwrap();
        make(&project.0, &renderer, "Rating", Kind::Entry, false).unwrap();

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
            make(&project.0, &renderer, "Rating", Kind::Entry, false).unwrap_err(),
            "src/admin/components/rating.rs already exists. Pass --force to overwrite it."
        );
    }
}
