//! Builder parity in Rust (D62). Each file of the schema corpus, `conformance/corpus/v<version>`, holds cases that the
//! builders must build, and `declarations.rs` builds them with the real builders under the file's name. A declaration
//! gives the parts that the builders make of each case, its form, infolist, table, resource, dashboard or widgets'
//! data, and the runner compares each with the case's part of the same name. The expected values are the file's, which
//! come from the contract and its rules, never from Rust's output, so the test writes no file. A difference that Rust
//! keeps on purpose is an entry of `conformance/parity/accepted.json`, which replaces the file's values at its JSON
//! pointers and says why in its `note`.
//!
//! Every corpus file is built here or listed for Rust in `conformance/parity/known-missing.json`, with the phase that
//! will build it.

#[path = "../ui/support/mod.rs"]
mod support;

pub mod declarations;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use halogen::schema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// The language whose accepted differences and known-missing entries this runner reads.
const LANGUAGE: &str = "rust";

/// What a declaration's builders make of one case of its corpus file, part by part.
#[derive(Default, Serialize)]
pub struct Built {
    #[serde(skip_serializing_if = "Option::is_none")]
    form: Option<schema::Form>,
    #[serde(skip_serializing_if = "Option::is_none")]
    infolist: Option<schema::Infolist>,
    #[serde(skip_serializing_if = "Option::is_none")]
    table: Option<schema::Table>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource: Option<schema::Resource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dashboard: Option<schema::Dashboard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Map<String, Value>>,
}

impl Built {
    pub fn form(form: schema::Form) -> Self {
        Self {
            form: Some(form),
            ..Self::default()
        }
    }

    pub fn infolist(infolist: schema::Infolist) -> Self {
        Self {
            infolist: Some(infolist),
            ..Self::default()
        }
    }

    /// A list's table, which the case holds in its resource.
    pub fn table(table: schema::Table) -> Self {
        Self {
            table: Some(table),
            ..Self::default()
        }
    }

    pub fn resource(resource: schema::Resource) -> Self {
        Self {
            resource: Some(resource),
            ..Self::default()
        }
    }

    /// The content of each widget of a page, by the name that it shows under.
    pub fn data<'a>(widgets: impl IntoIterator<Item = (&'a str, Value)>) -> Self {
        Self {
            data: Some(
                widgets
                    .into_iter()
                    .map(|(name, data)| (name.to_owned(), data))
                    .collect(),
            ),
            ..Self::default()
        }
    }

    /// A dashboard's schema and the content of its widgets, by name.
    pub fn dashboard<'a>(dashboard: schema::Dashboard, widgets: impl IntoIterator<Item = (&'a str, Value)>) -> Self {
        Self {
            dashboard: Some(dashboard),
            ..Self::data(widgets)
        }
    }
}

#[derive(serde::Deserialize)]
struct KnownMissing {
    missing: Vec<Missing>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Missing {
    language: String,
    file: String,
    phase: String,
}

#[derive(serde::Deserialize)]
struct AcceptedFile {
    accepted: Vec<Accepted>,
}

/// A language's accepted difference from a corpus file: the values it builds at JSON pointers into the file's cases.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Accepted {
    language: String,
    file: String,
    replace: Map<String, Value>,
    note: String,
}

fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

fn read<T: DeserializeOwned>(path: &Path) -> T {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The corpus files of the schema version that the builders emit, by name without `.json`.
fn corpus() -> BTreeMap<String, PathBuf> {
    let directory = conformance()
        .join("corpus")
        .join(format!("v{}", halogen::schema::VERSION));
    fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
        .map(|entry| entry.expect("a corpus file").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .map(|path| {
            let name = path
                .file_stem()
                .expect("a corpus file's name")
                .to_string_lossy()
                .into_owned();
            (name, path)
        })
        .collect()
}

/// The corpus files that Rust doesn't build yet.
fn known_missing() -> Vec<Missing> {
    read::<KnownMissing>(&conformance().join("parity/known-missing.json"))
        .missing
        .into_iter()
        .filter(|missing| missing.language == LANGUAGE)
        .collect()
}

/// Rust's accepted differences, each of which must say why it differs.
fn accepted() -> Vec<Accepted> {
    let accepted = read::<AcceptedFile>(&conformance().join("parity/accepted.json")).accepted;
    for entry in &accepted {
        assert!(
            !entry.note.trim().is_empty(),
            "accepted.json's `{}` entry for {} has no note: an accepted difference says why",
            entry.language,
            entry.file
        );
    }
    accepted
        .into_iter()
        .filter(|entry| entry.language == LANGUAGE)
        .collect()
}

/// The JSON pointer of the first place where `actual` differs from `expected`, under `path`.
fn difference(expected: &Value, actual: &Value, path: &str) -> Option<String> {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => expected
            .keys()
            .chain(actual.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .find_map(|key| {
                let path = format!("{path}/{key}");
                match (expected.get(key), actual.get(key)) {
                    (Some(expected), Some(actual)) => difference(expected, actual, &path),
                    _ => Some(path),
                }
            }),
        (Value::Array(expected), Value::Array(actual)) if expected.len() == actual.len() => expected
            .iter()
            .zip(actual)
            .enumerate()
            .find_map(|(index, (expected, actual))| difference(expected, actual, &format!("{path}/{index}"))),
        _ => (expected != actual).then(|| path.to_owned()),
    }
}

/// Where a built part sits in a corpus case: a list's table in its resource, every other part under its own name.
fn pointer(part: &str) -> String {
    match part {
        "table" => "/resource/table".to_owned(),
        part => format!("/{part}"),
    }
}

/// `part` without what the page that serves it fills in: a dashboard's URL and the widgets that it registers.
fn builders_part(part: &str, mut value: Value) -> Value {
    if part == "dashboard"
        && let Value::Object(dashboard) = &mut value
    {
        dashboard.remove("url");
        dashboard.remove("widgets");
    }
    value
}

/// The first difference between the parts that `built` holds and the cases of `file`, named by its JSON pointer and
/// the case's name.
fn compare(file: &str, cases: &Value, built: Vec<Built>) -> Option<String> {
    let cases = cases.as_array().expect("a corpus file's cases");
    if cases.len() != built.len() {
        return Some(format!(
            "{file}: the declaration builds {} cases, and the file holds {}",
            built.len(),
            cases.len()
        ));
    }
    for (index, built) in built.into_iter().enumerate() {
        let parts = match serde_json::to_value(built).expect("the built parts serialize") {
            Value::Object(parts) => parts,
            _ => unreachable!("the built parts serialize as an object"),
        };
        if parts.is_empty() {
            return Some(format!("{file}: the declaration builds no part of case {index}"));
        }
        let case = &cases[index];
        let name = case["name"].as_str().unwrap_or_default();
        for (part, actual) in parts {
            let within = pointer(&part);
            let at = format!("/{index}{within}");
            let Some(expected) = case.pointer(&within).cloned() else {
                return Some(format!("{file}: the case {name} has no {part} at {at}"));
            };
            let (expected, actual) = (builders_part(&part, expected), builders_part(&part, actual));
            if let Some(path) = difference(&expected, &actual, &at) {
                let relative = &path[at.len()..];
                return Some(format!(
                    "{file}: the builders differ at {path}, in the case {name}: expected {}, built {}",
                    expected.pointer(relative).map_or("nothing".into(), Value::to_string),
                    actual.pointer(relative).map_or("nothing".into(), Value::to_string),
                ));
            }
        }
    }
    None
}

#[test]
fn every_corpus_file_is_built_or_known_missing() {
    let corpus = corpus();
    let built: BTreeSet<&str> = declarations::declarations().iter().map(|(name, _)| *name).collect();
    let missing = known_missing();
    let mut problems = Vec::new();
    for file in corpus.keys() {
        let listed = missing.iter().any(|missing| &missing.file == file);
        match (built.contains(file.as_str()), listed) {
            (false, false) => problems.push(format!("{file} has no declaration and no known-missing entry")),
            (true, true) => problems.push(format!("{file} is built, so it leaves known-missing.json")),
            _ => {}
        }
    }
    for name in &built {
        if !corpus.contains_key(*name) {
            problems.push(format!("{name} is declared, but the corpus has no {name}.json"));
        }
    }
    for entry in &missing {
        if !corpus.contains_key(&entry.file) {
            problems.push(format!(
                "known-missing.json lists {}, which the corpus doesn't hold",
                entry.file
            ));
        }
        if entry.phase.trim().is_empty() {
            problems.push(format!("known-missing.json names no phase for {}", entry.file));
        }
    }
    for entry in accepted() {
        if !corpus.contains_key(&entry.file) {
            problems.push(format!(
                "accepted.json names {}, which the corpus doesn't hold",
                entry.file
            ));
        }
    }
    assert!(problems.is_empty(), "builder parity's coverage: {problems:#?}");
}

#[test]
fn the_builders_build_every_case_of_the_corpus() {
    let corpus = corpus();
    let accepted = accepted();
    let mut failures = Vec::new();
    for (name, build) in declarations::declarations() {
        let path = corpus
            .get(name)
            .unwrap_or_else(|| panic!("the corpus has no {name}.json"));
        let file: Value = read(path);
        let mut cases = file["cases"].clone();
        for entry in accepted.iter().filter(|entry| entry.file == name) {
            for (pointer, value) in &entry.replace {
                *cases.pointer_mut(pointer).unwrap_or_else(|| {
                    panic!("accepted.json's `rust` entry for {name} replaces {pointer}, which isn't there")
                }) = value.clone();
            }
        }
        if let Some(failure) = compare(name, &cases, build()) {
            failures.push(failure);
        }
    }
    assert!(
        failures.is_empty(),
        "the builders no longer build the frozen corpus, whose files never change (see docs/rust/getting-started/compatibility.md): \
         {failures:#?}"
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_table_is_compared_with_the_case_resources_table() {
        let table = serde_json::to_value(schema::Table::default()).unwrap();
        let cases = json!([{ "name": "a list", "resource": { "slug": "posts", "table": table } }]);
        assert_eq!(
            compare("tables", &cases, vec![Built::table(schema::Table::default())]),
            None
        );
    }

    #[test]
    fn a_difference_names_its_pointer_and_its_case() {
        let posts = serde_json::to_value(schema::Resource {
            slug: "posts".into(),
            ..schema::Resource::default()
        })
        .unwrap();
        let cases = json!([{ "name": "a resource", "resource": posts }]);
        let tags = schema::Resource {
            slug: "tags".into(),
            ..schema::Resource::default()
        };
        assert_eq!(
            compare("resource-names", &cases, vec![Built::resource(tags)]),
            Some(
                "resource-names: the builders differ at /0/resource/slug, in the case a resource: expected \"posts\", \
                 built \"tags\""
                    .into()
            )
        );
    }

    #[test]
    fn a_dashboard_leaves_its_url_and_widgets_to_its_page() {
        let dashboard = schema::Dashboard::default();
        let mut served = serde_json::to_value(&dashboard).unwrap();
        served["url"] = json!("/admin");
        served["widgets"] = json!([{ "name": "posts-overview", "component": "StatsOverviewWidget" }]);
        let cases = json!([{ "name": "a dashboard", "dashboard": served, "data": { "posts-overview": {} } }]);
        let built = Built::dashboard(dashboard, [("posts-overview", json!({}))]);
        assert_eq!(compare("dashboards", &cases, vec![built]), None);
    }

    #[test]
    fn a_declaration_builds_each_case_of_its_file() {
        let cases = json!([{ "name": "one" }, { "name": "two" }]);
        assert_eq!(
            compare("text-input", &cases, vec![Built::data([("posts", Value::Null)])]),
            Some("text-input: the declaration builds 1 cases, and the file holds 2".into())
        );
    }
}
