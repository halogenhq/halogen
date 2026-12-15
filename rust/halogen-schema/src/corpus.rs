//! The rules of the schema corpus (D31), `conformance/corpus/v{n}/*.json` at the repository's root, which every
//! backend's builders reproduce (builder parity, `conformance/parity`) and every renderer runs through the `runCorpus`
//! of `@halogenhq/conformance`, and the `Expr` cases that proptest appends to `conformance/vectors/expr-cases.json`.
//!
//! A released schema version's corpus is frozen: `conformance/corpus/v{n}.sha256` holds the checksum of each of its
//! files, which never change, so that every later renderer is proved to render it. A feature added within the version
//! adds its cases in a new file, with its checksum. To freeze a version, in `conformance/corpus/v{n}`:
//!
//! ```text
//! shasum -a 256 *.json > ../v{n}.sha256
//! ```

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    BuiltinActionName, BuiltinColumn, BuiltinComponent, BuiltinFilter, Expr, Form, Infolist, Operand, Resource, VERSION,
};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

/// The newest frozen schema version: every version up to it is frozen. The renderer accepts schema N-1, so the
/// version before the current one is frozen by the time the current one ships.
const FROZEN: u32 = 1;

const _: () = assert!(
    FROZEN <= VERSION && FROZEN + 1 >= VERSION,
    "the frozen schema version is the current one or the one before it"
);

/// The conformance tree at the repository's root, the neutral data that every language's tests read.
fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance")
}

fn corpus_root() -> PathBuf {
    conformance().join("corpus")
}

fn corpus_dir(version: u32) -> PathBuf {
    corpus_root().join(format!("v{version}"))
}

/// The corpus of `version`: its files, by name, with their bytes.
fn corpus_files(version: u32) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = fs::read_dir(corpus_dir(version))
        .unwrap_or_else(|error| panic!("schema v{version} has no corpus: {error}"))
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

/// The versions that have a corpus, which the renderer renders: the current one and the one before it, at least.
fn versions() -> Vec<u32> {
    let mut versions: Vec<u32> = fs::read_dir(corpus_root())
        .unwrap()
        .filter_map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().ok()?;
            entry
                .file_type()
                .unwrap()
                .is_dir()
                .then(|| name.strip_prefix('v')?.parse().ok())?
        })
        .collect();
    versions.sort();
    versions
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn the_current_version_and_the_one_before_it_have_a_corpus() {
    for version in VERSION.saturating_sub(1).max(1)..=VERSION {
        assert!(versions().contains(&version), "schema v{version} has no corpus");
    }
}

#[test]
fn a_frozen_corpus_is_read_only() {
    for version in versions().into_iter().filter(|version| *version <= FROZEN) {
        let checksums = corpus_root().join(format!("v{version}.sha256"));
        let checksums = fs::read_to_string(&checksums)
            .unwrap_or_else(|error| panic!("frozen schema v{version} has no checksums: {error}"));
        let mut listed = BTreeSet::new();
        for line in checksums.lines() {
            let (sum, file) = line
                .split_once("  ")
                .unwrap_or_else(|| panic!("v{version}.sha256 has a malformed line: {line}"));
            listed.insert(file.to_owned());
            let bytes = fs::read(corpus_dir(version).join(file))
                .unwrap_or_else(|_| panic!("v{version}/{file} is frozen, so it can't be removed"));
            let digest = sha256(&bytes);
            assert_eq!(
                digest, sum,
                "v{version}/{file} is frozen, so it can't change: a renderer must render schema v{version} as it shipped"
            );
        }
        for (file, bytes) in corpus_files(version) {
            assert!(
                listed.contains(&file),
                "v{version}/{file} isn't in v{version}.sha256: a frozen corpus takes a new file with its checksum, {}",
                sha256(&bytes)
            );
        }
    }
}

/// A case of the corpus: what it renders, with the page's props, and what the page must show.
fn cases(version: u32) -> Vec<(String, Map<String, Value>)> {
    let mut cases = Vec::new();
    for (file, bytes) in corpus_files(version) {
        assert!(file.ends_with(".json"), "v{version}/{file} isn't JSON");
        let corpus: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("v{version}/{file}: {error}"));
        assert!(
            corpus["description"].is_string(),
            "v{version}/{file} has no description"
        );
        let mut names = BTreeSet::new();
        for case in corpus["cases"]
            .as_array()
            .unwrap_or_else(|| panic!("v{version}/{file} has no cases"))
        {
            let case = case.as_object().unwrap().clone();
            let name = case["name"].as_str().unwrap().to_owned();
            assert!(
                names.insert(name.clone()),
                "v{version}/{file} has two cases named {name:?}"
            );
            cases.push((format!("v{version}/{file}: {name}"), case));
        }
    }
    cases
}

#[test]
fn every_corpus_renders_one_page_and_expects_what_it_shows() {
    for version in versions() {
        for (name, case) in cases(version) {
            let pages = ["form", "infolist", "resource", "widgets", "dashboard"]
                .iter()
                .filter(|key| case.contains_key(**key));
            assert_eq!(
                pages.count(),
                1,
                "{name} renders a form, an infolist, a list page, a dashboard's widgets or a dashboard"
            );
            if case.contains_key("form") {
                assert!(case["operation"].is_string(), "{name} has no operation");
            }
            let expect = case["expect"].as_array().unwrap();
            assert!(!expect.is_empty(), "{name} expects nothing");
            // A case clicks one element, or several in turn, such as a row's menu and then its item.
            let clicks = match case.get("click") {
                Some(Value::Array(clicks)) => clicks.iter().collect(),
                click => click.into_iter().collect::<Vec<_>>(),
            };
            for query in expect.iter().chain(clicks.iter().copied()) {
                assert!(
                    is_query(query),
                    "{name} queries {query}, which is no role, label, text or hook"
                );
            }
            for click in clicks {
                assert!(click.get("role").is_some(), "{name} clicks {click}, which is no role");
            }
        }
    }
}

/// Whether `query` finds what a page shows: an element of a `role`, named or not, a control by its `label`, a `text`,
/// or an element with its `text` that carries a `data-halogen-*` `hook` of the renderer contract. A name, and a text
/// that no hook carries, is what the page shows, or in the panel's own words the key of its `message`, which hosts
/// translate by that key.
fn is_query(query: &Value) -> bool {
    let Some(query) = query.as_object() else {
        return false;
    };
    let is_name = |name: &Value| match name {
        Value::String(_) => true,
        Value::Object(message) => {
            message.get("message").is_some_and(Value::is_string)
                && message.keys().all(|key| key == "message" || key == "replace")
        }
        _ => false,
    };
    let keys: Vec<_> = query.keys().map(String::as_str).collect();
    match keys.as_slice() {
        ["role"] => query["role"].is_string(),
        ["name", "role"] | ["role", "name"] => query["role"].is_string() && is_name(&query["name"]),
        ["label"] => query["label"].is_string(),
        ["text"] => is_name(&query["text"]),
        ["hook", "text"] | ["text", "hook"] => {
            query["hook"]
                .as_str()
                .is_some_and(|hook| hook.starts_with("data-halogen-"))
                && query["text"].is_string()
        }
        _ => false,
    }
}

/// The names that the contract's union `definition` of built-ins, tagged by `component`, takes.
fn tags(definition: &str) -> BTreeSet<String> {
    let contract: Value = serde_json::from_str(crate::contract::file("schema.schema.json")).unwrap();
    let mut found = Vec::new();
    objects(&contract["$defs"][definition], &mut found);
    found
        .iter()
        .filter_map(|object| object.get("component")?.get("const")?.as_str())
        .map(str::to_owned)
        .collect()
}

/// Every object in `value`, nested ones included.
fn objects<'a>(value: &'a Value, found: &mut Vec<&'a Map<String, Value>>) {
    match value {
        Value::Object(map) => {
            found.push(map);
            map.values().for_each(|value| objects(value, found));
        }
        Value::Array(items) => items.iter().for_each(|value| objects(value, found)),
        _ => {}
    }
}

#[test]
fn the_current_corpus_holds_the_schema_and_covers_every_built_in() {
    let components = tags("BuiltinComponent");
    let columns = tags("BuiltinColumn");
    let filters = tags("BuiltinFilter");
    let mut covered = BTreeSet::new();
    let mut actions = BTreeSet::new();
    for (name, case) in cases(VERSION) {
        if let Some(form) = case.get("form") {
            serde_json::from_value::<Form>(form.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
        }
        if let Some(infolist) = case.get("infolist") {
            serde_json::from_value::<Infolist>(infolist.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
        }
        if let Some(resource) = case.get("resource") {
            let resource =
                serde_json::from_value::<Resource>(resource.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
            let table = &resource.table;
            for item in table
                .record_actions
                .iter()
                .chain(&table.toolbar_actions)
                .chain(&table.header_actions)
            {
                actions.extend(item.actions().into_iter().map(|action| action.name.clone()));
            }
        }
        let mut found = Vec::new();
        let case = Value::Object(case);
        objects(&case, &mut found);
        for object in found {
            let Some(Value::String(component)) = object.get("component") else {
                continue;
            };
            let object = Value::Object(object.clone());
            if components.contains(component) {
                serde_json::from_value::<BuiltinComponent>(object).unwrap_or_else(|error| panic!("{name}: {error}"));
            } else if columns.contains(component) {
                serde_json::from_value::<BuiltinColumn>(object).unwrap_or_else(|error| panic!("{name}: {error}"));
            } else if filters.contains(component) && object.get("name").is_some() {
                serde_json::from_value::<BuiltinFilter>(object).unwrap_or_else(|error| panic!("{name}: {error}"));
            }
            covered.insert(component.clone());
        }
    }
    let missing: Vec<_> = components
        .iter()
        .chain(&columns)
        .chain(&filters)
        .filter(|name| !covered.contains(*name))
        .collect();
    assert!(
        missing.is_empty(),
        "the schema v{VERSION} corpus doesn't cover {missing:?}"
    );
    let missing: Vec<_> = BuiltinActionName::ALL
        .iter()
        .map(|action| action.as_str())
        .filter(|action| !actions.contains(*action))
        .collect();
    assert!(
        missing.is_empty(),
        "the schema v{VERSION} corpus doesn't cover the actions {missing:?}"
    );
}

/// How many `Expr` cases proptest appends to `conformance/vectors/expr-cases.json`.
const GENERATED_EXPR_CASES: usize = 64;

/// The name of a generated `Expr` case, which marks where the generated cases start.
const GENERATED: &str = "generated case ";

/// The fields that the generated cases read.
fn field_strategy() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["status", "published", "priority", "tags"])
}

fn expr_strategy() -> impl Strategy<Value = Expr> {
    let field = || field_strategy().prop_map(String::from);
    let than = || {
        prop_oneof![
            value_strategy().prop_map(Operand::Value),
            field().prop_map(Operand::Field),
        ]
    };
    let text = || prop::sample::select(vec!["", "dr", "draft", "2"]).prop_map(String::from);
    let leaf = prop_oneof![
        field().prop_map(|field| Expr::IsTrue { field }),
        (field(), value_strategy()).prop_map(|(field, value)| Expr::Eq { field, value }),
        (field(), vec(value_strategy(), 0..4)).prop_map(|(field, values)| Expr::IsIn { field, values }),
        field().prop_map(|field| Expr::Filled { field }),
        (field(), than()).prop_map(|(field, than)| Expr::Gt { field, than }),
        (field(), than()).prop_map(|(field, than)| Expr::Gte { field, than }),
        (field(), than()).prop_map(|(field, than)| Expr::Lt { field, than }),
        (field(), than()).prop_map(|(field, than)| Expr::Lte { field, than }),
        (field(), text()).prop_map(|(field, value)| Expr::Contains { field, value }),
        (field(), text()).prop_map(|(field, value)| Expr::StartsWith { field, value }),
        (field(), 0..3u32).prop_map(|(field, count)| Expr::CountGt { field, count }),
    ];
    leaf.prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            vec(inner.clone(), 0..3).prop_map(|exprs| Expr::And { exprs }),
            vec(inner.clone(), 0..3).prop_map(|exprs| Expr::Or { exprs }),
            inner.prop_map(|expr| Expr::Not { expr: Box::new(expr) }),
        ]
    })
}

/// The values the evaluators most often disagree on: numbers against their text, dates in each of their shapes, blank
/// text, and empty lists and objects.
fn value_strategy() -> impl Strategy<Value = Value> {
    prop::sample::select(vec![
        json!(null),
        json!(true),
        json!(false),
        json!(0),
        json!(2),
        json!(-0.5),
        json!("2"),
        json!("2.0"),
        json!("-0.5"),
        json!("2026-12-02"),
        json!("2026-12-02T09:30"),
        json!("2026-12-02T00:00:00.000Z"),
        json!("draft"),
        json!(""),
        json!("  "),
        json!([]),
        json!(["draft"]),
        json!([2, "x"]),
        json!({}),
        json!({ "a": 1 }),
    ])
}

/// `value` on one line, as the hand-written cases are: `{ "op": .., "field": .. }`, with an object's `op` first.
fn inline(value: &Value) -> String {
    match value {
        Value::Array(items) if items.is_empty() => "[]".into(),
        Value::Array(items) => format!("[{}]", items.iter().map(inline).collect::<Vec<_>>().join(", ")),
        Value::Object(map) if map.is_empty() => "{}".into(),
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort_by_key(|key| (key.as_str() != "op", key.as_str()));
            let entries: Vec<_> = keys
                .into_iter()
                .map(|key| format!("{}: {}", Value::from(key.as_str()), inline(&map[key])))
                .collect();
            format!("{{ {} }}", entries.join(", "))
        }
        scalar => scalar.to_string(),
    }
}

#[test]
fn expr_cases_end_with_the_generated_cases() {
    let path = conformance().join("vectors/expr-cases.json");
    let text = fs::read_to_string(&path).unwrap();
    let mut runner = TestRunner::new_with_rng(Config::default(), TestRng::deterministic_rng(RngAlgorithm::ChaCha));
    let strategy = (expr_strategy(), btree_map(field_strategy(), value_strategy(), 0..4));
    let generated: Vec<String> = (1..=GENERATED_EXPR_CASES)
        .map(|number| {
            let (expr, values) = strategy.new_tree(&mut runner).unwrap().current();
            let values: Map<String, Value> = values.into_iter().map(|(field, value)| (field.to_owned(), value)).collect();
            let expected = expr.evaluate(&values);
            format!(
                "        {{ \"name\": \"{GENERATED}{number}\", \"expr\": {}, \"values\": {}, \"expected\": {expected} }}",
                inline(&serde_json::to_value(expr).unwrap()),
                inline(&Value::Object(values))
            )
        })
        .collect();
    let written = text
        .find(&format!("\n        {{ \"name\": \"{GENERATED}"))
        .unwrap_or_else(|| text.rfind("\n    ]").unwrap());
    let current = format!(
        "{},\n\n{}\n    ]\n}}\n",
        text[..written].trim_end().trim_end_matches(','),
        generated.join(",\n")
    );
    if text != current {
        fs::write(&path, current).unwrap();
        panic!(
            "{} didn't end with the generated cases, and has been regenerated. Commit it",
            path.display()
        );
    }
}
