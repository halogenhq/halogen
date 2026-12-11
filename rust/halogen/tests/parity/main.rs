//! Builder parity in Rust (D62). Each case of `conformance/parity/cases.json` names a declaration, which
//! `declarations.rs` builds with the real builders, and a frozen file of the schema corpus, `conformance/corpus`, whose
//! cases the declaration must build exactly. The expected values are the file's, which come from the contract and its
//! rules, never from Rust's output, so the test writes no file: a builder that no longer builds its cases breaks the
//! frozen schema. An accepted difference is the case's `rust` field, which replaces the values at its JSON pointers and
//! says why in its `note`.
//!
//! Every case is built here or listed for Rust in `conformance/parity/known-missing.json`, with the phase that will
//! build it.

#[path = "../ui/support/mod.rs"]
mod support;

pub mod declarations;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// The language whose overrides and known-missing entries this runner reads.
const LANGUAGE: &str = "rust";

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

/// A case of builder parity, with each language's accepted difference under the language's name.
#[derive(Deserialize)]
struct Case {
    declaration: String,
    corpus: String,
    #[serde(flatten)]
    overrides: Map<String, Value>,
}

/// A language's accepted difference from a frozen file: the values it builds at JSON pointers into the file's cases.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Override {
    replace: Map<String, Value>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
struct KnownMissing {
    missing: Vec<Missing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Missing {
    language: String,
    declaration: String,
    phase: String,
}

fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

fn read<T: DeserializeOwned>(path: &Path) -> T {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn cases() -> Vec<Case> {
    read::<Cases>(&conformance().join("parity/cases.json")).cases
}

/// The declarations that Rust doesn't build yet.
fn known_missing() -> Vec<Missing> {
    read::<KnownMissing>(&conformance().join("parity/known-missing.json"))
        .missing
        .into_iter()
        .filter(|missing| missing.language == LANGUAGE)
        .collect()
}

/// Each language's override of `case`, which must say why it differs.
fn overrides(case: &Case) -> Vec<(&str, Override)> {
    case.overrides
        .iter()
        .map(|(language, value)| {
            let accepted: Override = serde_json::from_value(value.clone()).unwrap_or_else(|error| {
                panic!(
                    "{}'s `{language}` override isn't {{ replace, note }}: {error}",
                    case.declaration
                )
            });
            assert!(
                !accepted.note.trim().is_empty(),
                "{}'s `{language}` override has no note: an accepted difference says why",
                case.declaration
            );
            (language.as_str(), accepted)
        })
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

#[test]
fn every_case_is_built_or_known_missing() {
    let cases = cases();
    let built: BTreeSet<&str> = declarations::declarations().iter().map(|(id, _)| *id).collect();
    let missing = known_missing();
    let named: BTreeSet<&str> = cases.iter().map(|case| case.declaration.as_str()).collect();
    let mut problems = Vec::new();
    for case in &cases {
        let listed = missing.iter().any(|missing| missing.declaration == case.declaration);
        match (built.contains(case.declaration.as_str()), listed) {
            (false, false) => problems.push(format!(
                "{} has no implementation and no known-missing entry",
                case.declaration
            )),
            (true, true) => problems.push(format!(
                "{} is built, so it leaves known-missing.json",
                case.declaration
            )),
            _ => {}
        }
        overrides(case);
    }
    for id in built.difference(&named) {
        problems.push(format!("{id} is built but is no case of parity/cases.json"));
    }
    for entry in &missing {
        if !named.contains(entry.declaration.as_str()) {
            problems.push(format!(
                "known-missing.json lists {}, which is no case",
                entry.declaration
            ));
        }
        if entry.phase.trim().is_empty() {
            problems.push(format!("known-missing.json names no phase for {}", entry.declaration));
        }
    }
    let corpus = conformance().join("corpus");
    let mapped: BTreeSet<&str> = cases.iter().map(|case| case.corpus.as_str()).collect();
    for version in fs::read_dir(&corpus).unwrap().map(|entry| entry.unwrap().path()) {
        if !version.is_dir() {
            continue;
        }
        for file in fs::read_dir(&version).unwrap().map(|entry| entry.unwrap().path()) {
            let file = file.strip_prefix(&corpus).unwrap().to_string_lossy().into_owned();
            if !mapped.contains(file.as_str()) {
                problems.push(format!("the corpus file {file} is no case of parity/cases.json"));
            }
        }
    }
    assert!(problems.is_empty(), "builder parity's coverage: {problems:#?}");
}

#[test]
fn the_builders_build_every_case_of_the_corpus() {
    let declarations = declarations::declarations();
    let mut failures = Vec::new();
    for case in cases() {
        let Some((_, build)) = declarations.iter().find(|(id, _)| *id == case.declaration) else {
            continue;
        };
        let file: Value = read(&conformance().join("corpus").join(&case.corpus));
        let mut expected = file["cases"].clone();
        for (language, accepted) in overrides(&case) {
            if language != LANGUAGE {
                continue;
            }
            for (pointer, value) in accepted.replace {
                *expected.pointer_mut(&pointer).unwrap_or_else(|| {
                    panic!(
                        "{}'s `rust` override replaces {pointer}, which isn't there",
                        case.corpus
                    )
                }) = value;
            }
        }
        let built = Value::Array(build());
        if let Some(path) = difference(&expected, &built, "") {
            let name = expected.pointer(&format!("/{}/name", path.split('/').nth(1).unwrap_or_default()));
            failures.push(format!(
                "{} ({}): the builders differ at {path}{}: expected {}, built {}",
                case.corpus,
                case.declaration,
                name.map(|name| format!(", in the case {name}")).unwrap_or_default(),
                expected.pointer(&path).map_or("nothing".into(), Value::to_string),
                built.pointer(&path).map_or("nothing".into(), Value::to_string),
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the builders no longer build the frozen corpus, whose files never change (see docs/rust/getting-started/compatibility.md): \
         {failures:#?}"
    );
}
