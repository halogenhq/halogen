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

#[cfg(test)]
mod typescript;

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

/// A component that Halogen ships, with typed props. It converts into the open [`Component`] that a
/// [`Form`] carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "component")]
pub enum BuiltinComponent {
    TextInput(TextInput),
    Textarea(Textarea),
    Select(Select),
    Toggle(Toggle),
    DateTimePicker(DateTimePicker),
}

impl From<BuiltinComponent> for Component {
    fn from(builtin: BuiltinComponent) -> Self {
        let Ok(Value::Object(mut props)) = serde_json::to_value(builtin) else {
            unreachable!("a built-in serializes to an object with string keys");
        };
        let Some(Value::String(component)) = props.remove("component") else {
            unreachable!("a built-in is tagged with its component");
        };
        Component { component, props }
    }
}

macro_rules! builtins {
    ($($ty:ident),+) => {
        $(
            impl From<$ty> for BuiltinComponent {
                fn from(component: $ty) -> Self {
                    Self::$ty(component)
                }
            }

            impl From<$ty> for Component {
                fn from(component: $ty) -> Self {
                    BuiltinComponent::$ty(component).into()
                }
            }
        )+
    };
}

builtins!(TextInput, Textarea, Select, Toggle, DateTimePicker);

/// The props every built-in field has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FieldBase {
    /// The column the field writes, which is also the input's key.
    pub name: String,
    pub label: String,
    /// Whether both the create and the edit page require a value.
    pub required: bool,
    /// The one page that requires a value, when only one does, such as a password required on create.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_on: Vec<Operation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_span: Option<ColumnSpan>,
    /// The value the create page starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    /// Shows the field only while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<Expr>,
    /// Hides the field while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_when: Option<Expr>,
    /// Requires a value while the condition holds, on top of `required` and `requiredOn`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_when: Option<Expr>,
    /// Disables the field while the condition holds. A disabled field submits nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_when: Option<Expr>,
}

/// How many grid columns a field spans: a number, or `"full"` for every column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(TS), ts(type = "number | \"full\""))]
pub enum ColumnSpan {
    Columns(u8),
    Full,
}

impl Serialize for ColumnSpan {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Columns(columns) => serializer.serialize_u8(*columns),
            Self::Full => serializer.serialize_str("full"),
        }
    }
}

impl<'de> Deserialize<'de> for ColumnSpan {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let span = Value::deserialize(deserializer)?;
        match &span {
            Value::String(full) if full == "full" => return Ok(Self::Full),
            Value::Number(columns) => {
                if let Some(columns) = columns.as_u64().and_then(|n| u8::try_from(n).ok()) {
                    return Ok(Self::Columns(columns));
                }
            }
            _ => {}
        }
        Err(de::Error::custom(format_args!(
            "invalid column span {span}, expected a number or \"full\""
        )))
    }
}

/// A single-line text input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextInput {
    #[serde(flatten)]
    pub field: FieldBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub input_type: Option<TextInputType>,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// The keyboard that the browser shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<InputMode>,
    /// Text shown before the input, such as a URL's start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Text shown after the input, such as a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum TextInputType {
    Email,
    Password,
}

/// A text input's `inputMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum InputMode {
    Decimal,
    Numeric,
    Tel,
    Url,
}

/// A multi-line text input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Textarea {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// How many lines of text the input shows. It defaults to the browser's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    /// Whether the input grows with its text.
    #[serde(default, skip_serializing_if = "is_false")]
    pub autosize: bool,
}

/// A choice among options, or among the records of a related model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Select {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when the choice is cleared.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// Whether the user can filter the options by typing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// Whether the user chooses several options, which the field writes as a list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiple: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
}

/// One option of a [`Select`]. The value is the text the browser sends for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

/// The related model that a [`Select`] chooses a record of.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    /// The related model's column that labels each option.
    pub title_attribute: String,
}

/// An on/off switch.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Toggle {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Text shown beside the switch while it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_label: Option<String>,
    /// Text shown beside the switch while it is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_label: Option<String>,
}

/// A date and time input. The wire carries an instant as an RFC 3339 string, or without a time, a
/// calendar date as `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DateTimePicker {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the input picks a date only. Its value is then the date itself, which no time zone
    /// shifts.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_time: bool,
}

fn is_false(value: &bool) -> bool {
    !value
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

    fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: T) -> Value {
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

    fn field(name: &str) -> FieldBase {
        FieldBase {
            name: name.into(),
            label: "Label".into(),
            ..FieldBase::default()
        }
    }

    #[test]
    fn builtins_round_trip_and_convert_into_open_components() {
        let password = BuiltinComponent::TextInput(TextInput {
            field: FieldBase {
                required: true,
                hidden_on: vec![Operation::Edit],
                column_span: Some(ColumnSpan::Full),
                ..field("password")
            },
            input_type: Some(TextInputType::Password),
            max_length: Some(72),
            ..TextInput::default()
        });
        let expected = json!({
            "component": "TextInput",
            "name": "password",
            "label": "Label",
            "required": true,
            "hiddenOn": ["edit"],
            "columnSpan": "full",
            "type": "password",
            "maxLength": 72,
        });
        assert_eq!(round_trip(password.clone()), expected);
        assert_eq!(serde_json::to_value(Component::from(password)).unwrap(), expected);
        let price = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("price"),
            prefix: Some("$".into()),
            suffix: Some("USD".into()),
            ..TextInput::default()
        }));
        assert_eq!((&price["prefix"], &price["suffix"]), (&json!("$"), &json!("USD")));

        let author = Component::from(Select {
            field: FieldBase {
                column_span: Some(ColumnSpan::Columns(1)),
                ..field("author_id")
            },
            relationship: Some(Relationship {
                title_attribute: "name".into(),
            }),
            ..Select::default()
        });
        assert_eq!(author.component, "Select");
        assert_eq!(author.props["columnSpan"], json!(1));
        assert_eq!(author.props["relationship"], json!({ "titleAttribute": "name" }));
        for absent in ["nullable", "options", "searchable", "multiple"] {
            assert!(!author.props.contains_key(absent), "{absent}");
        }
        let priority = round_trip(BuiltinComponent::Select(Select {
            field: field("priority"),
            options: [("2", "High"), ("1", "Low")]
                .map(|(value, label)| SelectOption {
                    value: value.into(),
                    label: label.into(),
                })
                .into(),
            searchable: true,
            multiple: true,
            ..Select::default()
        }));
        assert_eq!(
            priority["options"],
            json!([{ "value": "2", "label": "High" }, { "value": "1", "label": "Low" }]),
            "options keep their order, whatever their values"
        );
        assert_eq!(
            (&priority["searchable"], &priority["multiple"]),
            (&json!(true), &json!(true))
        );

        let body = round_trip(BuiltinComponent::Textarea(Textarea {
            field: FieldBase {
                required_on: vec![Operation::Create],
                ..field("body")
            },
            nullable: true,
            min_length: Some(3),
            rows: Some(6),
            autosize: true,
            ..Textarea::default()
        }));
        assert_eq!(body["nullable"], json!(true));
        assert_eq!(body["requiredOn"], json!(["create"]));
        assert_eq!(body["minLength"], json!(3));
        assert_eq!((&body["rows"], &body["autosize"]), (&json!(6), &json!(true)));
        let active = round_trip(BuiltinComponent::Toggle(Toggle {
            field: FieldBase {
                default: Some(json!(true)),
                ..field("active")
            },
            on_label: Some("Live".into()),
            off_label: None,
        }));
        assert_eq!(active["default"], json!(true));
        assert_eq!(active["onLabel"], json!("Live"));
        assert!(active.get("offLabel").is_none());
        let at = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("at"),
            without_time: false,
        }));
        assert!(at.get("withoutTime").is_none());
        let on = round_trip(BuiltinComponent::DateTimePicker(DateTimePicker {
            field: field("on"),
            without_time: true,
        }));
        assert_eq!(on["withoutTime"], json!(true));
    }

    #[test]
    fn rejects_invalid_column_spans() {
        assert!(serde_json::from_value::<ColumnSpan>(json!("half")).is_err());
        assert!(serde_json::from_value::<ColumnSpan>(json!(300)).is_err());
    }
}
