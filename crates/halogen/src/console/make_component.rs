use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::make_resource::{Note, Project, rustfmt};

/// The host's asset module, which registers its components and pages, and which the panel loads
/// through `Panel::asset_module` once it is built.
pub(super) const EXTENSIONS: &str = "resources/js/halogen-extensions.ts";

/// Create a field, column or entry whose component is the host's own React.
#[command("make:halogen-component")]
pub async fn make_component(
    /// The component, such as `MapPicker`.
    name: String,
    /// Make a table column rather than a form field.
    #[arg(long, conflicts_with = "entry")]
    column: bool,
    /// Make an entry rather than a form field.
    #[arg(long)]
    entry: bool,
    /// Overwrite the component if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let kind = match (column, entry) {
        (true, _) => Kind::Column,
        (_, true) => Kind::Entry,
        _ => Kind::Field,
    };
    match make(&base, &name, kind, force) {
        Ok(notes) => {
            for note in notes {
                match note {
                    Note::Done(message) => console.success(message),
                    Note::Warn(message) => console.warn(message),
                    Note::Snippet(title, code) => console.note(title, code),
                }
            }
            0
        }
        Err(error) => {
            console.error(error);
            1
        }
    }
}

/// What a custom component is in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Field,
    Column,
    Entry,
}

impl Kind {
    /// The trait the component implements, and the props type of its React component.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Kind::Field => ("CustomField", "CustomFieldProps"),
            Kind::Column => ("CustomColumn", "CustomColumnProps"),
            Kind::Entry => ("CustomEntry", "CustomEntryProps"),
        }
    }
}

/// Writes `src/admin/components/<name>.rs` and its React component under the project at `base`,
/// and registers the component in the asset module.
pub(crate) fn make(base: &Path, name: &str, kind: Kind, force: bool) -> Result<Vec<Note>, String> {
    let (studly, snake, kebab) = (name.studly(), name.snake(), name.kebab());
    let project = Project { base };
    let file = format!("src/admin/components/{snake}.rs");
    let component = format!("resources/js/halogen/components/{kebab}.tsx");
    for file in [&file, &component] {
        if project.path(file).exists() && !force {
            return Err(format!("{file} already exists. Pass --force to overwrite it."));
        }
    }

    let mut notes = Vec::new();
    project.write(&file, &rust(&studly, &kebab, kind))?;
    rustfmt(&project.path(&file));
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

    project.write(&component, &react(&studly, &kebab, kind))?;
    notes.push(Note::Done(format!("Created {component}.")));
    let registration =
        format!("registerHalogenComponent('{studly}', lazy(() => import('./halogen/components/{kebab}')));");
    register_in_extensions(&project, "registerHalogenComponent", true, &registration, &mut notes)?;
    let (trait_name, _) = kind.names();
    notes.push(Note::Warn(format!(
        "Run `cargo test` to export `{studly}Props` to resources/js/halogen/{kebab}.gen.ts, build {EXTENSIONS}, and use \
         the component as `{studly}::new(Model::column, {studly}Props {{}})`, with `{trait_name}` in scope."
    )));
    Ok(notes)
}

/// Adds `registration`, a call of `function` that `uses_lazy` or not, to the asset module with the
/// imports it needs. A missing module is created, and the notes then say how to build and load it.
pub(super) fn register_in_extensions(
    project: &Project,
    function: &str,
    uses_lazy: bool,
    registration: &str,
    notes: &mut Vec<Note>,
) -> Result<(), String> {
    let source = project.read(EXTENSIONS).unwrap_or_else(|_| {
        notes.push(Note::Snippet(
            format!("Build {EXTENSIONS} into public/build with the panel's modules left external"),
            BUILD.into(),
        ));
        notes.push(Note::Snippet(
            "Load it in the panel".into(),
            r#".asset_module("/build/halogen-extensions.js")"#.into(),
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
    if uses_lazy && !lines.iter().any(|line| line.ends_with("from 'react';")) {
        let at = lines.iter().position(|line| line.starts_with("import ")).unwrap_or(1);
        lines.insert(at, "import { lazy } from 'react';".into());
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
const REGISTRY: &str = "@halogenhq/react/registry";

const HEADER: &str =
    "// Registers the host's components and pages with the panel, which loads it through `Panel::asset_module`.\n";

/// A Vite config that builds the asset module, whose shared imports the panel's import map resolves.
const BUILD: &str = "// vite.halogen.config.ts, built with `vite build --config vite.halogen.config.ts`
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [react()],
    build: {
        outDir: 'public/build',
        emptyOutDir: false,
        lib: { entry: 'resources/js/halogen-extensions.ts', formats: ['es'], fileName: 'halogen-extensions' },
        rolldownOptions: {
            external: ['react', 'react/jsx-runtime', 'react-dom', '@inertiajs/react', /^@halogenhq\\/react/],
        },
    },
});";

fn rust(name: &str, kebab: &str, kind: Kind) -> String {
    let (trait_name, _) = kind.names();
    let what = match kind {
        Kind::Field => "A form field whose control",
        Kind::Column => "A table column whose cells",
        Kind::Entry => "An entry whose value",
    };
    format!(
        r#"use halogen::custom::{trait_name};
use serde::Serialize;

/// What the `{name}` component receives besides its own schema's props, which `cargo test` exports
/// to `resources/js/halogen/{kebab}.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/{kebab}.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct {name}Props {{}}

/// {what} the `{name}` component of the asset module renders.
pub struct {name};

impl {trait_name} for {name} {{
    const COMPONENT: &'static str = "{name}";
    type Props = {name}Props;
}}
"#
    )
}

fn react(name: &str, kebab: &str, kind: Kind) -> String {
    let (_, props) = kind.names();
    let body = match kind {
        Kind::Field => format!(
            r#"/** The control of the `{name}` field, which the panel shows inside the field's label and error. */
export default function {name}({{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }}: {props}<{name}Props>) {{
    return (
        <input
            id={{id}}
            value={{typeof value === 'string' ? value : ''}}
            onChange={{(event) => onChange(event.target.value)}}
            onBlur={{onBlur}}
            aria-describedby={{ariaDescribedBy}}
            aria-invalid={{!!error}}
            disabled={{disabled}}
            className="h-9 w-full rounded-md border border-input bg-transparent px-3 text-sm"
        />
    );
}}"#
        ),
        Kind::Column => format!(
            r#"/** A cell of the `{name}` column. */
export default function {name}({{ value }}: {props}<{name}Props>) {{
    return <span>{{String(value ?? '')}}</span>;
}}"#
        ),
        Kind::Entry => format!(
            r#"/** The value of the `{name}` entry, which the panel shows under the entry's label. */
export default function {name}({{ value }}: {props}<{name}Props>) {{
    return <p className="text-sm">{{String(value ?? '')}}</p>;
}}"#
        ),
    };
    format!(
        "import type {{ {props} }} from '@halogenhq/react';\nimport type {{ {name}Props }} from '../{kebab}.gen';\n\n{body}\n"
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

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

        let notes = make(&project.0, "MapPicker", Kind::Field, false).unwrap();

        let rust = project.read("src/admin/components/map_picker.rs");
        assert!(rust.contains("impl CustomField for MapPicker {"), "{rust}");
        assert!(rust.contains(r#"const COMPONENT: &'static str = "MapPicker";"#));
        assert!(rust.contains(r#"export_to = "../resources/js/halogen/map-picker.gen.ts""#));
        assert_eq!(
            project.read("src/admin/components/mod.rs"),
            "mod map_picker;\n\npub use map_picker::{MapPicker, MapPickerProps};\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod components;"));
        let control = project.read("resources/js/halogen/components/map-picker.tsx");
        assert!(control.contains("CustomFieldProps<MapPickerProps>"), "{control}");
        assert!(control.contains("from '../map-picker.gen'"));
        assert_eq!(
            project.read(EXTENSIONS),
            format!(
                "{HEADER}import {{ lazy }} from 'react';\nimport {{ registerHalogenComponent }} from \
                 '@halogenhq/react/registry';\n\nregisterHalogenComponent('MapPicker', lazy(() => \
                 import('./halogen/components/map-picker')));\n"
            )
        );
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains("asset_module")))
        );

        let notes = make(&project.0, "MapPicker", Kind::Field, true).unwrap();
        assert_eq!(project.read(EXTENSIONS).matches("'MapPicker'").count(), 1);
        assert!(
            !notes.iter().any(|note| matches!(note, Note::Snippet(..))),
            "the module exists now"
        );
    }

    #[test]
    fn columns_and_entries_implement_their_traits() {
        let project = Scratch::new("kinds");

        make(&project.0, "Sparkline", Kind::Column, false).unwrap();
        make(&project.0, "Rating", Kind::Entry, false).unwrap();

        assert!(
            project
                .read("src/admin/components/sparkline.rs")
                .contains("impl CustomColumn for Sparkline {")
        );
        assert!(
            project
                .read("resources/js/halogen/components/sparkline.tsx")
                .contains("CustomColumnProps<SparklineProps>")
        );
        assert!(
            project
                .read("src/admin/components/rating.rs")
                .contains("impl CustomEntry for Rating {")
        );
        assert!(
            project
                .read("resources/js/halogen/components/rating.tsx")
                .contains("CustomEntryProps<RatingProps>")
        );
        assert_eq!(
            make(&project.0, "Rating", Kind::Entry, false).unwrap_err(),
            "src/admin/components/rating.rs already exists. Pass --force to overwrite it."
        );
    }
}
