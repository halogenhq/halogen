use std::collections::HashMap;
use std::sync::LazyLock;

use halogen_schema::contract::file;
use serde_json::Value;

static PAGES: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(file("pages.schema.json")).expect("the contract's pages are JSON"));

static SHARED: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(file("shared.schema.json")).expect("the contract's shared props are JSON"));

#[derive(Debug, Clone)]
pub(crate) enum Wire {
    PageProps(String),
    PartialPageProps(String),
    Flash,
    ValidationErrors,
    GlobalSearch,
    FormStatePatch,
    Options,
    OptionPage,
    OptionForm,
    SelectTable,
    ActionModal,
    UploadToken,
    ValidationErrorResponse,
    Problem,
    RecordPage,
    ActionRunResult,
    PanelActionResult,
    AcceptedRun,
    RunStatus,
    MessageChunk,
    #[cfg(feature = "dev-mcp")]
    Resource,
}

#[track_caller]
pub(crate) fn assert_contract(wire: Wire, what: &str, value: &Value) {
    if let Err((definition, problems)) = check(&wire, value) {
        let test = std::thread::current().name().unwrap_or("a test").to_owned();
        panic!(
            "{test}: {what} isn't what Halogen's contract describes as `{definition}`:\n{}",
            problems.join("\n")
        );
    }
}

fn check(wire: &Wire, value: &Value) -> Result<(), (String, Vec<String>)> {
    use std::sync::{Arc, Mutex};

    use halogen_schema::contract::{BASE, FILES};
    use jsonschema::{Draft, Registry, Validator};
    use serde_json::json;

    static REGISTRY: LazyLock<Registry<'static>> = LazyLock::new(|| {
        FILES
            .iter()
            .fold(Registry::new(), |registry, (name, json)| {
                let schema: Value = serde_json::from_str(json).expect("the contract's files are JSON");
                registry
                    .add(format!("{BASE}{name}"), schema)
                    .expect("the contract's files are schemas")
            })
            .prepare()
            .expect("the contract's references resolve")
    });
    static VALIDATORS: LazyLock<Mutex<HashMap<String, Arc<Validator>>>> = LazyLock::new(Mutex::default);

    let definition = match wire {
        Wire::PageProps(component) => page_definition(component),
        Wire::PartialPageProps(component) => format!("{}, each prop", page_definition(component)),
        Wire::Flash => "flash.schema.json#/$defs/Flash".to_owned(),
        Wire::ValidationErrors => "errors.schema.json#/$defs/ValidationErrors".to_owned(),
        Wire::GlobalSearch => "pages.schema.json#/$defs/GlobalSearchResultGroup".to_owned(),
        Wire::FormStatePatch => "schema.schema.json#/$defs/FormStatePatch".to_owned(),
        Wire::Options => "schema.schema.json#/$defs/SelectOption".to_owned(),
        Wire::OptionPage => "paginator.schema.json#/$defs/SelectOptionPaginator".to_owned(),
        Wire::OptionForm => "schema.schema.json#/$defs/OptionForm".to_owned(),
        Wire::SelectTable => "schema.schema.json#/$defs/SelectTable".to_owned(),
        Wire::ActionModal => "schema.schema.json#/$defs/ActionModal".to_owned(),
        Wire::UploadToken => "uploads.schema.json#/$defs/UploadToken".to_owned(),
        Wire::ValidationErrorResponse => "errors.schema.json#/$defs/ValidationErrorResponse".to_owned(),
        Wire::Problem => "errors.schema.json#/$defs/Problem".to_owned(),
        Wire::RecordPage => "api.schema.json#/$defs/RecordPage".to_owned(),
        Wire::ActionRunResult => "api.schema.json#/$defs/ActionRunResult".to_owned(),
        Wire::PanelActionResult => "api.schema.json#/$defs/PanelActionResult".to_owned(),
        Wire::AcceptedRun => "api.schema.json#/$defs/AcceptedRun".to_owned(),
        Wire::RunStatus => "api.schema.json#/$defs/RunStatus".to_owned(),
        Wire::MessageChunk => "assistant.schema.json#/$defs/MessageChunk".to_owned(),
        #[cfg(feature = "dev-mcp")]
        Wire::Resource => "schema.schema.json#/$defs/Resource".to_owned(),
    };
    let validator = Arc::clone(
        VALIDATORS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entry(definition.clone())
            .or_insert_with(|| {
                let reference = json!({ "$ref": format!("{BASE}{definition}") });
                let schema = match wire {
                    Wire::GlobalSearch | Wire::Options => json!({ "type": "array", "items": reference }),
                    Wire::PartialPageProps(component) => partial(&page_definition(component)),
                    _ => reference,
                };
                let validator = jsonschema::options()
                    .with_draft(Draft::Draft202012)
                    .with_registry(&REGISTRY)
                    .offline()
                    .build(&schema)
                    .unwrap_or_else(|error| panic!("the contract's `{definition}` doesn't compile: {error}"));
                Arc::new(validator)
            }),
    );
    let problems: Vec<String> = validator
        .iter_errors(value)
        .map(|error| {
            let pointer = error.instance_path().to_string();
            let pointer = if pointer.is_empty() { "/".to_owned() } else { pointer };
            format!("  at `{pointer}`: {error} (rule `{}`)", error.schema_path())
        })
        .collect();
    if problems.is_empty() {
        Ok(())
    } else {
        Err((definition, problems))
    }
}

// The definition of a page component's props, from the branches of `InertiaPage`.
fn page_definition(component: &str) -> String {
    static DEFINITIONS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
        PAGES["$defs"]["InertiaPage"]["oneOf"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|branch| {
                let component = branch["properties"]["component"]["const"].as_str()?;
                let props = branch["properties"]["props"]["$ref"].as_str()?.trim_start_matches('#');
                Some((component.to_owned(), format!("pages.schema.json#{props}")))
            })
            .collect()
    });

    DEFINITIONS
        .get(component)
        .cloned()
        .unwrap_or_else(|| "pages.schema.json#/$defs/HostPageProps".to_owned())
}

// The shared props and the page's own, each with the file that it's in.
fn page_parts(definition: &str) -> [(&'static Value, &'static str); 2] {
    let name = definition.rsplit('/').next().unwrap_or_default();
    let own = &PAGES["$defs"][name]["allOf"][1];
    let own = match own["$ref"].as_str() {
        Some(reference) => PAGES
            .pointer(reference.trim_start_matches('#'))
            .expect("the contract has the props"),
        None => own,
    };

    [
        (&SHARED["$defs"]["SharedProps"], "shared.schema.json"),
        (own, "pages.schema.json"),
    ]
}

pub(crate) fn names_prop(component: &str, prop: &str) -> bool {
    page_parts(&page_definition(component))
        .iter()
        .any(|(props, _)| props["properties"].get(prop).is_some())
}

fn partial(definition: &str) -> Value {
    use halogen_schema::contract::BASE;
    use serde_json::{Map, json};

    // A schema of one of the contract's files, with its references made absolute so that it
    // resolves from anywhere.
    fn absolute(schema: &Value, file: &str) -> Value {
        match schema {
            Value::Object(object) => Value::Object(
                object
                    .iter()
                    .map(|(key, value)| {
                        let value = match (key.as_str(), value.as_str()) {
                            ("$ref", Some(reference)) if reference.starts_with('#') => {
                                Value::String(format!("{BASE}{file}{reference}"))
                            }
                            ("$ref", Some(reference)) => {
                                Value::String(format!("{BASE}{}", reference.trim_start_matches("./")))
                            }
                            _ => absolute(value, file),
                        };
                        (key.clone(), value)
                    })
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.iter().map(|item| absolute(item, file)).collect()),
            other => other.clone(),
        }
    }

    let parts = page_parts(definition);
    let mut properties = Map::new();
    for (props, file) in parts {
        for (key, schema) in props["properties"].as_object().into_iter().flatten() {
            properties.insert(key.clone(), absolute(schema, file));
        }
    }
    let [_, (own, _)] = parts;
    let patterns = absolute(own.get("patternProperties").unwrap_or(&json!({})), "pages.schema.json");
    json!({ "type": "object", "properties": properties, "patternProperties": patterns, "additionalProperties": false })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Wire, assert_contract, check};

    #[test]
    fn what_the_contract_describes_passes() {
        assert_contract(Wire::Flash, "the flash", &json!({ "openUrl": "/admin/exports/1" }));
        let props = json!({ "auth": { "user": null }, "panel": { "path": "/admin", "brandName": "The Forge",
            "loginField": "email", "locale": "en", "catalogUrl": "/admin/lang/en.js", "timezone": "UTC",
            "formattingLocale": "en", "navigation": [], "sidebar": {}, "density": "comfortable" },
            "title": "Reports", "props": {}, "headerActions": [] });
        assert_contract(Wire::PageProps("Reports/Show".to_owned()), "a host's page", &props);
    }

    #[test]
    fn a_partial_reload_has_the_props_that_a_page_shares_with_another_answer() {
        let page = |props| {
            check(
                &Wire::PartialPageProps("Halogen/Auth/ConfirmPassword".to_owned()),
                &props,
            )
        };
        assert!(page(json!({ "provider": "app" })).is_ok());
        assert!(page(json!({ "provider": 3 })).is_err());
    }

    #[test]
    fn a_failure_names_the_definition_the_pointer_and_the_rule() {
        let (definition, problems) = check(&Wire::Flash, &json!({ "openUrl": 3 })).unwrap_err();
        assert_eq!(definition, "flash.schema.json#/$defs/Flash");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("at `/openUrl`"), "{}", problems[0]);
        assert!(problems[0].contains("rule `"), "{}", problems[0]);
    }

    #[test]
    fn a_partial_reload_carries_the_pages_props_and_no_other() {
        let wire = || Wire::PartialPageProps("Halogen/Resources/Index".to_owned());
        assert_contract(
            wire(),
            "a reload",
            &json!({ "tabCounts": { "all": 3 }, "auth": { "user": null } }),
        );
        let (_, problems) = check(&wire(), &json!({ "tabCounts": "3", "recordUri": {} })).unwrap_err();
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn the_endpoints_json_takes_its_definitions() {
        let options = json!([{ "value": "7", "label": "Eve Editor", "image": "/storage/avatars/eve.png" }]);
        assert_contract(Wire::Options, "the options", &options);
        assert!(check(&Wire::Options, &json!([{ "value": 7, "label": "Eve" }])).is_err());
        assert_contract(Wire::UploadToken, "the upload's token", &json!({ "token": "abc" }));
        let (definition, _) = check(&Wire::UploadToken, &json!({ "token": "abc", "path": "x" })).unwrap_err();
        assert_eq!(definition, "uploads.schema.json#/$defs/UploadToken");
        let errors = json!({ "message": "The status is invalid.", "errors": { "status": ["The status is invalid."] } });
        assert_contract(Wire::ValidationErrorResponse, "the errors", &errors);
        assert!(check(&Wire::ValidationErrorResponse, &json!({ "errors": { "status": [] } })).is_err());
        assert!(check(&Wire::OptionForm, &json!({ "heading": 3 })).is_err());
        assert_contract(Wire::PanelActionResult, "the action's answer", &json!({ "data": null }));
        assert!(check(&Wire::PanelActionResult, &json!({})).is_err());
        assert_contract(Wire::ActionModal, "the modal", &json!({ "heading": "Publish" }));
        assert!(check(&Wire::ActionModal, &json!({ "heading": 3 })).is_err());
    }

    #[test]
    fn a_page_of_halogen_takes_its_components_props() {
        let (definition, _) = check(&Wire::PageProps("Halogen/Auth/Login".to_owned()), &json!({})).unwrap_err();
        assert_eq!(definition, "pages.schema.json#/$defs/AuthLoginProps");
    }

    #[test]
    #[should_panic(
        expected = "the flash of `Halogen/Dashboard` isn't what Halogen's contract describes as \
                               `flash.schema.json#/$defs/Flash`"
    )]
    fn a_failure_names_the_test_and_what_failed() {
        assert_contract(
            Wire::Flash,
            "the flash of `Halogen/Dashboard`",
            &json!({ "unknown": true }),
        );
    }
}
