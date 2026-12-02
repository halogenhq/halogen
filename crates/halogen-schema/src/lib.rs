//! Versioned UI schema types shared by Halogen and its frontend renderers.
//!
//! The builders in `halogen` produce these types, they travel to the browser as Inertia props, and
//! `@halogenhq/react` renders them from the TypeScript generated into `packages/react/src/types/schema.gen.ts`.

use std::fmt;

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[cfg(test)]
use ts_rs::TS;

mod components;
#[cfg(test)]
mod typescript;

pub use components::*;

/// The schema version carried by every [`Resource`] as `v`.
pub const VERSION: u32 = 1;

/// The `v` marker of a payload. It always serializes as [`VERSION`] and rejects any other version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Version;

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(VERSION)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u32::deserialize(deserializer)? {
            VERSION => Ok(Version),
            v => Err(de::Error::custom(format_args!(
                "unsupported schema version {v}, expected {VERSION}"
            ))),
        }
    }
}

/// The panel shared with every page.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    pub path: String,
    pub brand: String,
    pub login_field: String,
    /// The resources the current user can view.
    pub navigation: Vec<Resource>,
}

/// A model managed by a panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    #[cfg_attr(test, ts(type = "1"))]
    pub v: Version,
    pub slug: String,
    pub model_label: String,
    pub plural_model_label: String,
    pub navigation_label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navigation_icon: Option<String>,
    pub record_route_key_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_title_attribute: Option<String>,
    pub form: Form,
    pub table: Table,
}

/// The create and edit form of a resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Form {
    pub components: Vec<Component>,
}

/// A form component, such as a field or a layout.
///
/// The model is open so that plugins can add components: `component` names the renderer, for
/// example `TextInput`, and every other key is a prop, for example `name`, `label` or `hiddenOn`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Component {
    pub component: String,
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// The page a form is shown on, for props such as `hiddenOn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    Create,
    Edit,
}

impl Operation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The list page of a resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Table {
    pub columns: Vec<Column>,
    pub filters: Vec<Filter>,
    /// Actions on a single row.
    pub actions: Vec<Action>,
    /// Actions on the selected rows.
    pub bulk_actions: Vec<Action>,
}

/// A table column. `component` names the renderer, for example `TextColumn`, and the remaining
/// keys are its props.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Column {
    pub component: String,
    pub name: String,
    pub label: String,
    pub sortable: bool,
    pub searchable: bool,
    pub toggleable: bool,
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// A table filter, read from `filter[name]=value`. `component` names the renderer, for example
/// `TernaryFilter`, and the remaining keys are its props.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub component: String,
    pub name: String,
    pub label: String,
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// An action a user can run on records.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub name: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub requires_confirmation: bool,
    /// Input collected in a modal before the action runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
}

/// A condition on a form's live values, for the `visibleWhen`, `hiddenWhen`, `requiredWhen` and
/// `disabledWhen` props of a field. The browser evaluates it as the user edits the form, and the
/// server evaluates it again on the submitted values.
///
/// The values are the ones the form submits, so a field that submits nothing, because it is hidden
/// or disabled, reads as `null`, and so does a name that is not a field. Every evaluator must agree
/// with the cases in `fixtures/expr-cases.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Expr {
    /// The value is `true`.
    IsTrue { field: String },
    /// The value equals `value`. Numbers compare by value, and a number equals a string that writes
    /// it in plain decimal (`-?[0-9]+(\.[0-9]+)?`), such as `2` and `"2.0"`, since a select submits
    /// its options as strings. Lists compare item by item and objects key by key.
    Eq { field: String, value: Value },
    /// The value equals one of `values`, as [`Eq`](Self::Eq) compares them. A list value, such as a
    /// multiple select's, holds when one of its items does.
    IsIn { field: String, values: Vec<Value> },
    /// The value is not `null`, a string of only whitespace, an empty list or an empty object, as
    /// Laravel's `filled` sees it. `false` and `0` are filled.
    Filled { field: String },
    /// Every condition holds. With none, it holds.
    And { exprs: Vec<Expr> },
    /// At least one condition holds. With none, it doesn't.
    Or { exprs: Vec<Expr> },
    /// The condition doesn't hold.
    Not { expr: Box<Expr> },
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;
    use crate::components::field;

    pub(crate) fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: T) -> Value {
        let json = serde_json::to_value(&value).unwrap();
        assert_eq!(serde_json::from_value::<T>(json.clone()).unwrap(), value);
        json
    }

    fn props(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn resource() -> Resource {
        Resource {
            v: Version,
            slug: "users".into(),
            model_label: "user".into(),
            plural_model_label: "users".into(),
            navigation_label: "Users".into(),
            navigation_icon: Some("users".into()),
            record_route_key_name: "id".into(),
            record_title_attribute: Some("name".into()),
            form: Form {
                components: vec![Component {
                    component: "TextInput".into(),
                    props: props(json!({
                        "name": "password",
                        "label": "Password",
                        "required": true,
                        "hiddenOn": ["edit"],
                        "visibleWhen": { "op": "filled", "field": "email" },
                    })),
                }],
            },
            table: Table {
                columns: vec![Column {
                    component: "DateColumn".into(),
                    name: "created_at".into(),
                    label: "Created at".into(),
                    sortable: true,
                    searchable: false,
                    toggleable: true,
                    props: props(json!({ "since": true })),
                }],
                filters: vec![Filter {
                    component: "TernaryFilter".into(),
                    name: "verified".into(),
                    label: "Email verified".into(),
                    props: Map::new(),
                }],
                actions: vec![Action {
                    name: "publish".into(),
                    label: "Publish".into(),
                    icon: None,
                    color: Some("success".into()),
                    requires_confirmation: true,
                    form: Some(Form::default()),
                }],
                bulk_actions: vec![],
            },
        }
    }

    #[test]
    fn resource_round_trips_with_camel_case_keys() {
        let json = round_trip(resource());
        assert_eq!(json["v"], json!(1));
        assert_eq!(json["pluralModelLabel"], json!("users"));
        assert_eq!(json["recordTitleAttribute"], json!("name"));
        assert_eq!(json["form"]["components"][0]["component"], json!("TextInput"));
        assert_eq!(json["form"]["components"][0]["hiddenOn"], json!(["edit"]));
        assert_eq!(json["table"]["columns"][0]["since"], json!(true));
        assert_eq!(json["table"]["actions"][0]["requiresConfirmation"], json!(true));
        assert_eq!(json["table"]["bulkActions"], json!([]));
        assert!(json["table"]["actions"][0].get("icon").is_none());
    }

    #[test]
    fn every_resource_payload_carries_the_version() {
        assert_eq!(serde_json::to_value(Resource::default()).unwrap()["v"], json!(VERSION));
        let panel = round_trip(Panel {
            path: "/admin".into(),
            brand: "Halogen".into(),
            login_field: "email".into(),
            navigation: vec![resource(), Resource::default()],
        });
        assert_eq!(panel["loginField"], json!("email"));
        assert!(
            panel["navigation"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["v"] == json!(VERSION))
        );
    }

    #[test]
    fn rejects_other_versions_and_missing_versions() {
        let mut json = serde_json::to_value(resource()).unwrap();
        json["v"] = json!(2);
        let error = serde_json::from_value::<Resource>(json.clone()).unwrap_err();
        assert!(error.to_string().contains("unsupported schema version 2"));
        json.as_object_mut().unwrap().remove("v");
        assert!(serde_json::from_value::<Resource>(json).is_err());
    }

    #[test]
    fn components_and_expressions_round_trip() {
        let component = Component {
            component: "Plugin\\ColorPicker".into(),
            props: props(json!({ "swatches": 8 })),
        };
        assert_eq!(
            round_trip(component),
            json!({ "component": "Plugin\\ColorPicker", "swatches": 8 })
        );
        let expr = Expr::And {
            exprs: vec![
                Expr::IsTrue {
                    field: "published".into(),
                },
                Expr::Not {
                    expr: Box::new(Expr::IsIn {
                        field: "status".into(),
                        values: vec![json!("draft"), json!(2)],
                    }),
                },
            ],
        };
        assert_eq!(
            round_trip(expr),
            json!({ "op": "and", "exprs": [
                { "op": "isTrue", "field": "published" },
                { "op": "not", "expr": { "op": "isIn", "field": "status", "values": ["draft", 2] } },
            ] })
        );
        let featured = round_trip(BuiltinComponent::Toggle(Toggle {
            field: FieldBase {
                visible_when: Some(Expr::Filled { field: "title".into() }),
                disabled_when: Some(Expr::Eq {
                    field: "status".into(),
                    value: json!("archived"),
                }),
                ..field("featured")
            },
            ..Toggle::default()
        }));
        assert_eq!(featured["visibleWhen"], json!({ "op": "filled", "field": "title" }));
        assert_eq!(
            featured["disabledWhen"],
            json!({ "op": "eq", "field": "status", "value": "archived" })
        );
        assert!(featured.get("hiddenWhen").is_none() && featured.get("requiredWhen").is_none());
    }

    /// The fixture that the Rust and the TypeScript evaluators share holds valid expressions.
    #[test]
    fn expression_fixture_holds_valid_expressions() {
        #[derive(Deserialize)]
        struct Fixture {
            cases: Vec<Case>,
        }
        #[derive(Deserialize)]
        struct Case {
            name: String,
            expr: Expr,
        }
        let fixture: Fixture = serde_json::from_str(include_str!("../fixtures/expr-cases.json")).unwrap();
        assert!(!fixture.cases.is_empty());
        for case in fixture.cases {
            let json = serde_json::to_value(&case.expr).unwrap();
            assert_eq!(
                serde_json::from_value::<Expr>(json).unwrap(),
                case.expr,
                "{}",
                case.name
            );
        }
    }
}
