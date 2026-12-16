//! The contract's suite in Rust: the `jsonschema` crate validates every case of the schema corpus
//! and every presence case against the contract (`contract/README.md`), offline, and each one reads
//! into its Rust type and writes back as the same JSON, so that the types and the contract describe
//! one wire.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use halogen_schema::contract::{BASE, FILES, file};
use halogen_schema::props::{
    AuthConfirmPasswordProps, AuthLoginProps, AuthMultiFactorChallengeProps,
    AuthSetUpRequiredMultiFactorAuthenticationProps, DashboardProps, PagesShowProps, ResourcesEditProps,
    ResourcesIndexProps, ResourcesViewProps, SavedViewWrite, SharedProps,
};
use halogen_schema::{
    BuiltinColumn, BuiltinComponent, BuiltinFilter, Dashboard, DiscussionMessageWrite, Form, Infolist, Operation,
    OptionForm, Panel, RecordPage, Resource, RunStatus, Widget,
};
use jsonschema::{Draft, Registry, Validator};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// The contract's files, each registered under its name.
fn registry() -> Registry<'static> {
    FILES
        .iter()
        .fold(Registry::new(), |registry, (name, json)| {
            registry
                .add(format!("{BASE}{name}"), serde_json::from_str::<Value>(json).unwrap())
                .unwrap()
        })
        .prepare()
        .unwrap()
}

/// The validator of the definition at `reference`, such as `schema.schema.json#/$defs/Form`.
fn validator(registry: &Registry<'static>, reference: &str) -> Validator {
    jsonschema::options()
        .with_draft(Draft::Draft202012)
        .with_registry(registry)
        .offline()
        .should_validate_formats(true)
        .build(&json!({ "$ref": format!("{BASE}{reference}") }))
        .unwrap_or_else(|error| panic!("the contract's {reference}: {error}"))
}

/// The errors of `value` against `reference`, each with the value's JSON pointer and the schema's rule.
fn problems(registry: &Registry<'static>, reference: &str, value: &Value) -> Vec<String> {
    validator(registry, reference)
        .iter_errors(value)
        .map(|error| format!("{} {error} ({})", error.instance_path(), error.schema_path()))
        .collect()
}

/// How a value reads into its Rust type and writes back, or why it doesn't.
type Read = fn(&Value) -> Result<(), String>;

/// How a page's prop reads into its page props type and writes back, or why it doesn't.
type ReadProp = fn(&str, &Value) -> Result<(), String>;

/// `value` read into `T` and written back, which must give `value` again.
fn round_trip<T: DeserializeOwned + Serialize>(value: &Value) -> Result<(), String> {
    let read: T = serde_json::from_value(value.clone()).map_err(|error| format!("doesn't read: {error}"))?;
    let written = serde_json::to_value(read).unwrap();
    let mut differences = Vec::new();
    differ("", value, &written, &mut differences);
    if differences.is_empty() {
        Ok(())
    } else {
        Err(format!("writes back otherwise: {}", differences.join(", ")))
    }
}

/// `value`, the prop `key` of the page props `T`, read into `T` alone and written back, which must
/// give `value` again as the prop.
fn prop_round_trip<T: DeserializeOwned + Serialize>(key: &str, value: &Value) -> Result<(), String> {
    let read: T = serde_json::from_value(json!({ key: value })).map_err(|error| format!("doesn't read: {error}"))?;
    let written = serde_json::to_value(read).unwrap();
    let mut differences = Vec::new();
    match written.get(key) {
        Some(written) => differ("", value, written, &mut differences),
        None => differences.push("is dropped".to_owned()),
    }
    if differences.is_empty() {
        Ok(())
    } else {
        Err(format!("writes back otherwise: {}", differences.join(", ")))
    }
}

/// The page props whose own prop each of a scene's props is, with its type's round trip: the list's,
/// the edit page's, the View page's or a schema page's.
fn scene_prop(key: &str) -> Option<(&'static str, ReadProp)> {
    Some(match key {
        "aiAccess" => ("PagesShowProps", prop_round_trip::<PagesShowProps>),
        "entryUrls" => ("ResourcesViewProps", prop_round_trip::<ResourcesViewProps>),
        "optionLabels" | "formActions" => ("ResourcesEditProps", prop_round_trip::<ResourcesEditProps>),
        "query" | "groups" | "pageSummaries" | "allSummaries" | "lazyStates" | "tabCounts" | "searchCapped"
        | "savedViews" => ("ResourcesIndexProps", prop_round_trip::<ResourcesIndexProps>),
        _ => return None,
    })
}

/// The reference to the prop `key` among the own props of the page props `page`, the last part of
/// their `allOf`.
fn prop_reference(page: &str, key: &str) -> String {
    let pages: Value = serde_json::from_str(file("pages.schema.json")).unwrap();
    let index = pages["$defs"][page]["allOf"]
        .as_array()
        .unwrap()
        .iter()
        .position(|part| part["properties"].get(key).is_some())
        .unwrap_or_else(|| panic!("`{page}` has no prop `{key}`"));
    format!("pages.schema.json#/$defs/{page}/allOf/{index}/properties/{key}")
}

/// Where `written` differs from `read`, by JSON pointer.
fn differ(pointer: &str, read: &Value, written: &Value, differences: &mut Vec<String>) {
    match (read, written) {
        (Value::Object(read), Value::Object(written)) => {
            for key in read.keys().chain(written.keys().filter(|key| !read.contains_key(*key))) {
                let pointer = format!("{pointer}/{key}");
                match (read.get(key), written.get(key)) {
                    (Some(read), Some(written)) => differ(&pointer, read, written, differences),
                    (Some(_), None) => differences.push(format!("{pointer} is dropped")),
                    (None, Some(written)) => differences.push(format!("{pointer} is added as {written}")),
                    (None, None) => unreachable!(),
                }
            }
        }
        (Value::Array(read), Value::Array(written)) if read.len() == written.len() => {
            for (index, (read, written)) in read.iter().zip(written).enumerate() {
                differ(&format!("{pointer}/{index}"), read, written, differences);
            }
        }
        (read, written) if read != written => differences.push(format!("{pointer} {read} becomes {written}")),
        _ => {}
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json_files(directory: &Path) -> Vec<(String, Value)> {
    let mut files: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap())
        })
        .collect()
}

#[test]
fn every_corpus_case_is_what_the_contract_describes_and_what_the_types_read_and_write() {
    let registry = registry();
    let mut failures = Vec::new();
    for (file, corpus) in json_files(&root().join("conformance/corpus/v1")) {
        for case in corpus["cases"].as_array().unwrap() {
            let name = format!("{file}: {}", case["name"].as_str().unwrap_or_default());
            let mut check =
                |part: &str, reference: &str, value: &Value, read: &dyn Fn(&Value) -> Result<(), String>| {
                    for problem in problems(&registry, reference, value) {
                        failures.push(format!("{name}: {part}{problem}"));
                    }
                    if let Err(error) = read(value) {
                        failures.push(format!("{name}: {part} {error}"));
                    }
                };
            let parts: [(&str, &str, Read); 6] = [
                ("form", "schema.schema.json#/$defs/Form", round_trip::<Form>),
                (
                    "dashboard",
                    "schema.schema.json#/$defs/Dashboard",
                    round_trip::<Dashboard>,
                ),
                ("infolist", "schema.schema.json#/$defs/Infolist", round_trip::<Infolist>),
                ("resource", "schema.schema.json#/$defs/Resource", round_trip::<Resource>),
                (
                    "operation",
                    "schema.schema.json#/$defs/Operation",
                    round_trip::<Operation>,
                ),
                (
                    "record",
                    "records.schema.json#/$defs/ResourceRecord",
                    round_trip::<Map<String, Value>>,
                ),
            ];
            for (part, reference, read) in parts {
                if let Some(value) = case.get(part) {
                    check(part, reference, value, &read);
                }
            }
            for (index, record) in case["records"].as_array().into_iter().flatten().enumerate() {
                let part = format!("records/{index}");
                check(
                    &part,
                    "records.schema.json#/$defs/ResourceRecord",
                    record,
                    &round_trip::<Map<String, Value>>,
                );
            }
            for (index, widget) in case["widgets"].as_array().into_iter().flatten().enumerate() {
                check(
                    &format!("widgets/{index}"),
                    "schema.schema.json#/$defs/Widget",
                    widget,
                    &round_trip::<Widget>,
                );
            }
            let mut unhandled = Vec::new();
            for (key, value) in case["props"].as_object().into_iter().flatten() {
                let part = format!("props/{key}");
                match (key.as_str(), scene_prop(key)) {
                    ("errors", _) => check(
                        &part,
                        "errors.schema.json#/$defs/ValidationErrors",
                        value,
                        &round_trip::<BTreeMap<String, String>>,
                    ),
                    // A scene's paginator is the page's records without them.
                    ("paginator", _) => {
                        let mut records = value.clone();
                        records["data"] = json!([]);
                        check(&part, "paginator.schema.json#/$defs/Records", &records, &|records| {
                            prop_round_trip::<ResourcesIndexProps>("records", records)
                        });
                    }
                    // A scene's query is what it shows over a list's first page with nothing searched,
                    // grouped or filtered.
                    ("query", Some((page, read))) => {
                        let mut query = json!({ "search": null, "searchColumns": {}, "sort": [], "group": null,
                            "page": 1, "cursor": null, "perPage": 10, "filters": {}, "tab": null });
                        query
                            .as_object_mut()
                            .unwrap()
                            .extend(value.as_object().unwrap().clone());
                        check(&part, &prop_reference(page, key), &query, &|query| read(key, query));
                    }
                    (_, Some((page, read))) => {
                        check(&part, &prop_reference(page, key), value, &|value| read(key, value));
                    }
                    (_, None) => unhandled.push(format!("{name}: {part} is no prop of a resource's pages")),
                }
            }
            failures.extend(unhandled);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// How the presence cases of the definition `name` read into its type and write back.
fn presence_round_trip(name: &str) -> Read {
    match name {
        "AuthConfirmPasswordProps" => round_trip::<AuthConfirmPasswordProps>,
        "AuthLoginProps" => round_trip::<AuthLoginProps>,
        "AuthMultiFactorChallengeProps" => round_trip::<AuthMultiFactorChallengeProps>,
        "AuthSetUpRequiredMultiFactorAuthenticationProps" => {
            round_trip::<AuthSetUpRequiredMultiFactorAuthenticationProps>
        }
        "DashboardProps" => round_trip::<DashboardProps>,
        "PagesShowProps" => round_trip::<PagesShowProps>,
        "ResourcesEditProps" => round_trip::<ResourcesEditProps>,
        "ResourcesIndexProps" => round_trip::<ResourcesIndexProps>,
        "ResourcesViewProps" => round_trip::<ResourcesViewProps>,
        "SharedProps" => round_trip::<SharedProps>,
        "Panel" => round_trip::<Panel>,
        "OptionForm" => round_trip::<OptionForm>,
        "BuiltinComponent" => round_trip::<BuiltinComponent>,
        "BuiltinColumn" => round_trip::<BuiltinColumn>,
        "BuiltinFilter" => round_trip::<BuiltinFilter>,
        "SavedViewWrite" => round_trip::<SavedViewWrite>,
        "DiscussionMessageWrite" => round_trip::<DiscussionMessageWrite>,
        "RecordPage" => round_trip::<RecordPage>,
        "RunStatus" => round_trip::<RunStatus>,
        // A host's custom page has no type of Halogen's: its props are the host's own.
        "HostPageProps" => |_| Ok(()),
        name => panic!("the presence cases of `{name}` have no Rust type"),
    }
}

#[test]
fn every_presence_case_keeps_absent_null_and_a_value_apart() {
    let registry = registry();
    let mut failures = Vec::new();
    for (file, presence) in json_files(&root().join("conformance/contract/v1")) {
        let reference = presence["ref"].as_str().unwrap();
        let read = presence_round_trip(reference.rsplit('/').next().unwrap());
        for case in presence["cases"].as_array().unwrap() {
            let field = case["field"].as_str().unwrap();
            let state = case["state"].as_str().unwrap();
            let mut document = presence["document"].as_object().unwrap().clone();
            match state {
                "absent" => drop(document.remove(field)),
                "null" => drop(document.insert(field.to_owned(), Value::Null)),
                _ => drop(document.insert(field.to_owned(), case["value"].clone())),
            }
            let document = Value::Object(document);
            let name = format!("{file}: {field} {state}");
            failures.extend(
                problems(&registry, reference, &document)
                    .into_iter()
                    .map(|p| format!("{name}: {p}")),
            );
            if let Err(error) = read(&document) {
                failures.push(format!("{name}: {error}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn schema_flags_use_setter_names() {
    fn check(schema: &Value) {
        match schema {
            Value::Object(object) => {
                if let Some(properties) = schema["properties"].as_object() {
                    for (name, property) in properties {
                        if property["type"] == "boolean" {
                            for prefix in ["is", "has", "should", "disable", "no", "not"] {
                                assert!(
                                    !name
                                        .strip_prefix(prefix)
                                        .is_some_and(|rest| rest.starts_with(char::is_uppercase)),
                                    "schema flag `{name}` starts with `{prefix}`"
                                );
                            }
                        }
                    }
                }
                object.values().for_each(check);
            }
            Value::Array(items) => items.iter().for_each(check),
            _ => {}
        }
    }

    check(&serde_json::from_str(file("schema.schema.json")).unwrap());
}

#[test]
fn schema_counts_and_picker_steps_include_both_ends_of_their_ranges() {
    let registry = registry();
    for (definition, property, min, max) in [
        ("DateTimePicker", "firstDayOfWeek", 0, 6),
        ("DateTimePicker", "hoursStep", 1, 23),
        ("DateTimePicker", "minutesStep", 1, 59),
        ("DateTimePicker", "secondsStep", 1, 59),
        ("TimePicker", "minutesStep", 1, 59),
        ("OneTimeCodeInput", "length", 1, 255),
    ] {
        let check = validator(&registry, &format!("schema.schema.json#/$defs/{definition}"));
        for n in [min - 1, min, max, max + 1] {
            let mut field = json!({"name":"value", "label":"Value", "required":false, (property):n});
            if definition == "DateTimePicker" {
                field["inputWidth"] = json!("10rem");
            }
            assert_eq!(
                check.is_valid(&field),
                (min..=max).contains(&n),
                "{definition}.{property} = {n}"
            );
        }
    }
    let span = validator(&registry, "schema.schema.json#/$defs/ColumnSpan");
    assert!(!span.is_valid(&json!(0)));
    assert!(span.is_valid(&json!(1)));
    assert!(span.is_valid(&json!("full")));
    for (definition, property) in [
        ("ResponsiveCount", "default"),
        ("ResponsiveCount", "md"),
        ("TextFormat", "lineClamp"),
    ] {
        let check = validator(&registry, &format!("schema.schema.json#/$defs/{definition}"));
        assert!(!check.is_valid(&json!({(property): 0})));
        assert!(check.is_valid(&json!({(property): 1})));
    }
}

#[test]
fn the_contract_refuses_what_it_does_not_describe() {
    let registry = registry();
    let text_input = json!({ "component": "TextInput", "name": "title", "label": "Title", "required": false });
    let form = |component: Value| json!({ "columns": { "default": 1 }, "components": [component] });
    assert_eq!(
        problems(&registry, "schema.schema.json#/$defs/Form", &form(text_input.clone())),
        Vec::<String>::new()
    );
    let mut unknown = text_input.clone();
    unknown["placeholderText"] = json!("A headline");
    assert!(!problems(&registry, "schema.schema.json#/$defs/Form", &form(unknown)).is_empty());
    let mut null = text_input;
    null["helperText"] = Value::Null;
    assert!(!problems(&registry, "schema.schema.json#/$defs/Form", &form(null)).is_empty());
    let plugin = json!({ "component": "MapPicker", "zoom": 13 });
    assert_eq!(
        problems(&registry, "schema.schema.json#/$defs/Form", &form(plugin)),
        Vec::<String>::new()
    );
}
