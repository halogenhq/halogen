//! What a generator adds to the application's `package.json`.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::project::{Note, Project};

const PACKAGE: &str = "package.json";

/// The commands after which `public/build` holds the application's own files.
const APPLICATION_BUILDS: [&str; 6] = [
    "vite build",
    "vite build --ssr",
    "vp build",
    "vp build --ssr",
    "npm run build:halogen",
    "npm run build:halogen-theme",
];

/// The scripts that a generator adds where the manifest lacks them, and the packages that they need. Vite empties
/// `public/build`, so each build of the application ends with the one that `build` names.
pub(super) struct PackageScripts<'a> {
    pub(super) scripts: &'a [(&'a str, String)],
    pub(super) build: Option<&'a str>,
    pub(super) packages: &'a [&'a str],
}

impl PackageScripts<'_> {
    pub(super) fn write(&self, project: &Project, notes: &mut Vec<Note>) -> Result<(), String> {
        let source = project.read(PACKAGE).ok();
        let mut manifest: Map<String, Value> = match &source {
            Some(source) => serde_json::from_str(source).map_err(|error| format!("{PACKAGE} isn't JSON: {error}."))?,
            None => Map::from_iter([
                ("private".to_owned(), Value::Bool(true)),
                ("type".to_owned(), Value::from("module")),
            ]),
        };
        let installed: BTreeSet<String> = ["dependencies", "devDependencies"]
            .into_iter()
            .filter_map(|list| manifest.get(list)?.as_object())
            .flat_map(|packages| packages.keys().cloned())
            .collect();
        let scripts = manifest
            .entry("scripts")
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or_else(|| format!("The scripts of {PACKAGE} aren't an object."))?;

        let (mut chained, mut unchained, mut added) = (Vec::new(), Vec::new(), Vec::new());
        if let Some(build) = self.build {
            for name in ["build", "build:ssr"] {
                match chain(name, build, scripts) {
                    Chain::Written(command) => {
                        scripts.insert(name.to_owned(), command.into());
                        chained.push(format!("`{name}`"));
                    }
                    Chain::Unknown => unchained.push(name),
                    Chain::Kept => {}
                }
            }
        }
        for (script, command) in self.scripts {
            if scripts.contains_key(*script) {
                continue;
            }
            let command = match command.strip_prefix("vite ") {
                // Vite+ takes the place of the `vite` package, and has its commands as `vp`.
                Some(rest) if installed.contains("vite-plus") => format!("vp {rest}"),
                _ => command.clone(),
            };
            scripts.insert((*script).to_owned(), command.into());
            added.push(format!("`{script}`"));
        }
        if !chained.is_empty() || !added.is_empty() {
            project.write(PACKAGE, &encode(&manifest, source.as_deref())?)?;
        }

        if !added.is_empty() {
            notes.push(Note::Done(format!(
                "Added {} to the scripts of {PACKAGE}.",
                added.join(", ")
            )));
        }
        let missing: Vec<&str> = self
            .packages
            .iter()
            .copied()
            .filter(|package| !installed.contains(*package))
            .collect();
        let install = format!("npm install --save-dev {}", missing.join(" "));
        match self.build {
            Some(build) => {
                if !chained.is_empty() {
                    notes.push(Note::Done(format!(
                        "Added `npm run {build}` to {} in {PACKAGE}.",
                        chained.join(" and ")
                    )));
                }
                let run = format!("npm run {build}");
                notes.push(if missing.is_empty() {
                    Note::Snippet("Build the panel's files".into(), run)
                } else {
                    Note::Snippet(
                        "Install what the scripts need, then build".into(),
                        format!("{install}\n{run}"),
                    )
                });
                notes.extend(unchained.into_iter().map(|name| {
                    Note::Warn(format!(
                        "Add `&& npm run {build}` to the end of the `{name}` script in {PACKAGE}, since a build of the \
                         application empties public/build."
                    ))
                }));
            }
            None if !missing.is_empty() => {
                notes.push(Note::Snippet("Install what the scripts need".into(), install));
            }
            None => {}
        }
        Ok(())
    }
}

fn chain(name: &str, build: &str, scripts: &Map<String, Value>) -> Chain {
    let run = format!("npm run {build}");
    let script = match scripts.get(name) {
        Some(Value::String(script)) => script,
        Some(_) => return Chain::Unknown,
        None if name == "build" => return Chain::Written(run),
        None => return Chain::Kept,
    };
    let commands: Vec<&str> = script.split("&&").map(str::trim).collect();
    if script.split_whitespace().any(|word| word == build) || (name != "build" && commands.contains(&"npm run build")) {
        return Chain::Kept;
    }
    match commands.last() {
        Some(last) if APPLICATION_BUILDS.contains(last) => Chain::Written(format!("{script} && {run}")),
        _ => Chain::Unknown,
    }
}

/// What becomes of a build of the application.
enum Chain {
    Written(String),
    /// It runs the panel's build already.
    Kept,
    /// Its last command isn't a build that the generator knows, so a person has to add the panel's.
    Unknown,
}

/// The manifest in the indentation of its `source`, or else in npm's own two spaces.
fn encode(manifest: &Map<String, Value>, source: Option<&str>) -> Result<String, String> {
    let indent = source
        .and_then(|source| source.lines().nth(1))
        .map(|line| &line[..line.len() - line.trim_start().len()])
        .filter(|indent| !indent.is_empty())
        .unwrap_or("  ");
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(indent.as_bytes());
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    serde::Serialize::serialize(manifest, &mut serializer).map_err(|error| error.to_string())?;
    Ok(String::from_utf8_lossy(&out).into_owned() + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::make_component::{EXTENSIONS, Kind, Module};
    use crate::console::project::PANEL;
    use crate::console::scratch::Scratch;
    use crate::console::{make_component, make_theme};
    use crate::renderer::PanelRenderer;
    use crate::renderer::fixture::Fixture;

    #[test]
    fn the_generators_write_the_scripts_that_every_implementation_writes() {
        let renderer = PanelRenderer::of::<Fixture>();
        let vectors = include_str!("../../../../conformance/vectors/package-scripts.json")
            .replace("@acme/renderer", renderer.package);
        let vectors: Value = serde_json::from_str(&vectors).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let name = &case["name"];
            let project = Scratch::new(&[
                (PANEL, "use halogen::Panel;\n"),
                (
                    "stubs/halogen/extensions.vite.config.stub",
                    "import plugin from '@acme/plugin';\nimport { defineConfig } from 'vite';\n",
                ),
            ]);
            if !case["manifest"].is_null() {
                project.write(PACKAGE, &case["manifest"].to_string());
            }
            if case["for"] == "next" {
                project.write(EXTENSIONS, "");
            }
            let notes = match case["for"].as_str().unwrap() {
                "theme" => make_theme::make(&project.0, &renderer, false),
                _ => make_component::make(&project.0, &Module::Extensions(&renderer), "Rates", Kind::Field, false),
            }
            .unwrap();

            let written: Value = serde_json::from_str(&project.read(PACKAGE)).unwrap();
            assert_eq!(written, case["written"], "{name}");
            let install: Vec<&str> = notes
                .iter()
                .find_map(|note| match note {
                    Note::Snippet(_, code) => code
                        .lines()
                        .find_map(|line| line.strip_prefix("npm install --save-dev ")),
                    _ => None,
                })
                .map(|packages| packages.split(' ').collect())
                .unwrap_or_default();
            assert_eq!(serde_json::json!(install), case["install"], "{name}");
            let unchained: Vec<&str> = notes
                .iter()
                .filter_map(|note| match note {
                    Note::Warn(text) => text.split_once("to the end of the `")?.1.split('`').next(),
                    _ => None,
                })
                .collect();
            assert_eq!(serde_json::json!(unchained), case["unchained"], "{name}");
        }
    }
}
