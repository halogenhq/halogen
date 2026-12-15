//! The contract's checks of what a feature test receives, with the `contract-checks` feature: every
//! page's props, its flash and its errors, and the JSON that the test kit reads (the global search,
//! a form's state, a select's options and option form, an action's modal, an upload's token, a JSON
//! request's validation errors and the HTTP API's problems), each validated against Halogen's contract
//! (`halogen_schema::contract`), so that a backend that drifts from the wire fails its host's tests.
//! Without the feature, nothing is checked.

use serde_json::Value;

/// A part of the wire, by its definition in the contract.
#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "contract-checks"), allow(dead_code))]
pub(crate) enum Wire {
    /// The props of the Inertia page whose component this is: a page of Halogen's has the props that
    /// the contract's `InertiaPage` gives its component, and a host's page `HostPageProps`.
    PageProps(String),
    /// The props that a partial reload of a page of Halogen's, whose component this is, carries: each
    /// one as the page's props describe it, with none that they don't.
    PartialPageProps(String),
    /// The flash data that a page receives.
    Flash,
    /// The validation errors of a page.
    ValidationErrors,
    /// The global search's groups of results.
    GlobalSearch,
    /// What a form's hook or action changed in the form.
    FormStatePatch,
    /// The options that a relationship select's option search answers.
    Options,
    /// A page of a relationship select's options, which its option search answers with `?page=`.
    OptionPage,
    /// The modal of a relationship select's option form.
    OptionForm,
    /// What an action's modal shows of one record.
    ActionModal,
    /// The token that an upload answers.
    UploadToken,
    /// The errors of a `422` to a JSON request.
    ValidationErrorResponse,
    /// An error of the panel's HTTP API.
    Problem,
}

/// Panics when `value` isn't what the contract describes as `wire`, naming the test, `what` the value
/// is (such as the props of the page `Halogen/Resources/Index`), and each error's JSON pointer and
/// rule.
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

#[cfg(feature = "contract-checks")]
fn check(wire: &Wire, value: &Value) -> Result<(), (String, Vec<String>)> {
    use std::collections::HashMap;
    use std::sync::{Arc, LazyLock, Mutex};

    use halogen_schema::contract::{BASE, FILES, file};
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
    // The definition of each page component's props, from the branches of `InertiaPage`.
    static PAGES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
        let pages: Value = serde_json::from_str(file("pages.schema.json")).expect("the contract's pages are JSON");
        pages["$defs"]["InertiaPage"]["oneOf"]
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
    static VALIDATORS: LazyLock<Mutex<HashMap<String, Arc<Validator>>>> = LazyLock::new(Mutex::default);

    let page = |component: &str| {
        PAGES
            .get(component)
            .cloned()
            .unwrap_or_else(|| "pages.schema.json#/$defs/HostPageProps".to_owned())
    };
    let definition = match wire {
        Wire::PageProps(component) => page(component),
        Wire::PartialPageProps(component) => format!("{}, each prop", page(component)),
        Wire::Flash => "flash.schema.json#/$defs/Flash".to_owned(),
        Wire::ValidationErrors => "errors.schema.json#/$defs/ValidationErrors".to_owned(),
        Wire::GlobalSearch => "pages.schema.json#/$defs/GlobalSearchResultGroup".to_owned(),
        Wire::FormStatePatch => "schema.schema.json#/$defs/FormStatePatch".to_owned(),
        Wire::Options => "schema.schema.json#/$defs/SelectOption".to_owned(),
        Wire::OptionPage => "paginator.schema.json#/$defs/SelectOptionPaginator".to_owned(),
        Wire::OptionForm => "schema.schema.json#/$defs/OptionForm".to_owned(),
        Wire::ActionModal => "schema.schema.json#/$defs/ActionModal".to_owned(),
        Wire::UploadToken => "uploads.schema.json#/$defs/UploadToken".to_owned(),
        Wire::ValidationErrorResponse => "errors.schema.json#/$defs/ValidationErrorResponse".to_owned(),
        Wire::Problem => "errors.schema.json#/$defs/Problem".to_owned(),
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
                    Wire::PartialPageProps(component) => partial(&page(component)),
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
    match problems.is_empty() {
        true => Ok(()),
        false => Err((definition, problems)),
    }
}

/// The schema of a partial reload of the page props at `definition`, such as
/// `pages.schema.json#/$defs/ResourcesIndexProps`: the props that every page shares and the page's
/// own, each optional, and no other.
#[cfg(feature = "contract-checks")]
fn partial(definition: &str) -> Value {
    use halogen_schema::contract::{BASE, file};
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

    let name = definition.rsplit('/').next().unwrap_or_default();
    let pages: Value = serde_json::from_str(file("pages.schema.json")).expect("the contract's pages are JSON");
    let shared: Value = serde_json::from_str(file("shared.schema.json")).expect("the contract's shared props are JSON");
    let own = &pages["$defs"][name]["allOf"][1];
    let mut properties = Map::new();
    for (props, file) in [
        (&shared["$defs"]["SharedProps"], "shared.schema.json"),
        (own, "pages.schema.json"),
    ] {
        for (key, schema) in props["properties"].as_object().into_iter().flatten() {
            properties.insert(key.clone(), absolute(schema, file));
        }
    }
    let patterns = absolute(own.get("patternProperties").unwrap_or(&json!({})), "pages.schema.json");
    json!({ "type": "object", "properties": properties, "patternProperties": patterns, "additionalProperties": false })
}

#[cfg(not(feature = "contract-checks"))]
fn check(_: &Wire, _: &Value) -> Result<(), (String, Vec<String>)> {
    Ok(())
}

#[cfg(all(test, feature = "contract-checks"))]
mod tests {
    use serde_json::json;

    use super::{Wire, assert_contract, check};

    #[test]
    fn what_the_contract_describes_passes() {
        assert_contract(Wire::Flash, "the flash", &json!({ "openUrl": "/admin/exports/1" }));
        let props = json!({ "auth": { "user": null }, "panel": { "path": "/admin", "brandName": "The Forge",
            "loginField": "email", "locale": "en", "timezone": "UTC", "formattingLocale": "en", "navigation": [],
            "sidebar": {}, "density": "comfortable" }, "title": "Reports", "props": {}, "headerActions": [] });
        assert_contract(Wire::PageProps("Reports/Show".to_owned()), "a host's page", &props);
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
