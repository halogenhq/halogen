use schemars::Schema;
use schemars::transform::{RecursiveTransform, Transform};
use serde_json::{Map, Value, json};

// Crockford's base 32, in either case, the first letter `0` to `7` so that it fits 128 bits, as laravel-rust's `ulid`
// rule checks it.
pub(crate) const ULID: &str = "[0-7][0-9A-HJKMNP-TV-Za-hjkmnp-tv-z]{25}";

#[track_caller]
pub(crate) fn schema(value: Value) -> Schema {
    Schema::try_from(value).expect("a JSON Schema is an object or a boolean")
}

pub(crate) fn any() -> Schema {
    Schema::from(true)
}

/// The schema of an input's member that no form field writes, from its `JsonSchema`: inline, with no
/// `$ref`, `$schema` or `title`, so that a store finds the `writeOnly` of a [`Secret`](super::Secret)
/// at any depth.
pub fn of<T: schemars::JsonSchema>() -> Schema {
    let mut schema = schemars::generate::SchemaSettings::draft2020_12()
        .with(|settings| {
            settings.inline_subschemas = true;
            settings.meta_schema = None;
        })
        .into_generator()
        .into_root_schema_for::<T>();
    schema.remove("title");
    schema
}

pub(crate) fn string_of(format: &str) -> Schema {
    schema(json!({ "type": "string", "format": format }))
}

pub(crate) fn string_matching(pattern: &str) -> Schema {
    schema(json!({ "type": "string", "pattern": anchored(pattern) }))
}

pub(crate) fn anchored(pattern: &str) -> String {
    format!("^(?:{pattern})$")
}

pub(crate) fn array_of(items: Schema) -> Schema {
    schema(json!({ "type": "array", "items": items }))
}

pub(crate) fn object(properties: Map<String, Value>, required: Vec<&str>, closed: bool) -> Schema {
    let mut object = Map::new();
    object.insert("type".into(), "object".into());
    object.insert("properties".into(), Value::Object(properties));
    if !required.is_empty() {
        object.insert("required".into(), json!(required));
    }
    if closed {
        object.insert("additionalProperties".into(), false.into());
    }
    Schema::from(object)
}

pub(crate) fn one_of(choices: impl IntoIterator<Item = (Value, String)>) -> Schema {
    let choices: Vec<Value> = choices
        .into_iter()
        .map(|(value, label)| {
            if label.is_empty() {
                json!({ "const": value })
            } else {
                json!({ "const": value, "title": label })
            }
        })
        .collect();
    schema(json!({ "oneOf": choices }))
}

pub(crate) fn nullable(schema: Schema) -> Schema {
    let Some(object) = schema.as_object() else {
        return schema;
    };
    let mut object = object.clone();
    let types = match object.remove("type") {
        Some(Value::String(name)) => Some(vec![Value::String(name)]),
        Some(Value::Array(names)) => Some(names),
        _ => None,
    };
    let Some(mut types) = types.filter(|_| !object.contains_key("const")) else {
        return self::schema(json!({ "anyOf": [object, { "type": "null" }] }));
    };
    if !types.contains(&"null".into()) {
        types.push("null".into());
    }
    object.insert("type".into(), Value::Array(types));
    if let Some(Value::Array(values)) = object.get_mut("enum")
        && !values.contains(&Value::Null)
    {
        values.push(Value::Null);
    }
    if let Some(Value::Array(choices)) = object.get_mut("oneOf") {
        choices.push(json!({ "type": "null" }));
    }
    Schema::from(object)
}

// `schema`, of what a field takes, as a client reads the value: an integer past what a JavaScript number holds exactly
// is its text.
pub(crate) fn as_read(mut schema: Schema) -> Schema {
    RecursiveTransform(|schema: &mut Schema| {
        if schema.get("minimum").is_some() && schema.get("maximum").is_some() {
            return;
        }
        let mut types = match schema.get("type") {
            Some(Value::String(name)) => vec![Value::String(name.clone())],
            Some(Value::Array(names)) => names.clone(),
            _ => return,
        };
        if types.contains(&"integer".into()) {
            types.push("string".into());
            schema.insert("type".into(), Value::Array(types));
        }
    })
    .transform(&mut schema);
    schema
}

pub(crate) fn type_of(schema: &Schema) -> Option<&str> {
    match schema.get("type")? {
        Value::String(name) => Some(name),
        Value::Array(names) => names.iter().filter_map(Value::as_str).find(|name| *name != "null"),
        _ => None,
    }
}

pub(crate) fn typed(text: &str, kind: Option<&str>) -> Value {
    let parsed = match kind {
        Some("integer") => text.parse::<i64>().map(Value::from).ok(),
        Some("number") => text
            .parse::<f64>()
            .ok()
            .and_then(|number| serde_json::Number::from_f64(number).map(Value::Number)),
        Some("boolean") => text.parse::<bool>().map(Value::Bool).ok(),
        _ => None,
    };
    parsed.unwrap_or_else(|| Value::String(text.to_owned()))
}

#[cfg(test)]
pub(crate) mod testing {
    use jsonschema::{Draft, Validator};
    use schemars::Schema;
    use serde_json::Value;

    #[track_caller]
    pub(crate) fn validator(schema: &Schema) -> Validator {
        if let Err(error) = jsonschema::meta::validate(schema.as_value()) {
            panic!("{} isn't a JSON Schema: {error}", schema.as_value());
        }
        jsonschema::options()
            .with_draft(Draft::Draft202012)
            .should_validate_formats(true)
            .build(schema.as_value())
            .expect("the schema compiles")
    }

    #[track_caller]
    pub(crate) fn assert_takes(schema: &Schema, valid: &[Value], invalid: &[Value]) {
        let validator = validator(schema);
        for value in valid {
            assert!(validator.is_valid(value), "{} refuses {value}", schema.as_value());
        }
        for value in invalid {
            assert!(!validator.is_valid(value), "{} takes {value}", schema.as_value());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::net::IpAddr;

    use laravel::db::Json;
    use laravel::hash::PasswordHash;
    use laravel::numeric::Decimal;
    use laravel::str::{Ulid, Uuid};
    use laravel::time::{Timestamp, civil};
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::testing::assert_takes;
    use super::*;
    use crate::action::{Input, InputField};
    use crate::custom::CustomField;
    use crate::form::{
        DateTimePicker, FieldAccess, FileRules, FileUpload, Form, FormComponent, FormValue, Hidden, Operation,
        Repeater, Select, Slider, TextInput,
    };
    use crate::model_column::ModelColumn;
    use crate::model_column::fixtures::{Post, User};
    use crate::options::fixtures::Status;

    #[test]
    fn a_nullable_schema_takes_null_beside_its_type_enum_and_choices() {
        assert_eq!(
            nullable(schema(json!({ "type": "string", "maxLength": 3 }))).as_value(),
            &json!({ "type": ["string", "null"], "maxLength": 3 })
        );
        assert_eq!(
            nullable(schema(json!({ "type": "string", "enum": ["a"] }))).as_value(),
            &json!({ "type": ["string", "null"], "enum": ["a", null] })
        );
        let choices = nullable(one_of([(json!("draft"), "Draft".to_owned())]));
        assert_takes(&choices, &[json!("draft"), Value::Null], &[json!("other")]);
        assert_eq!(nullable(any()), any());
        let twice = nullable(nullable(schema(json!({ "type": "integer" }))));
        assert_eq!(twice.as_value(), &json!({ "type": ["integer", "null"] }));
    }

    #[test]
    fn an_options_text_becomes_its_typed_value() {
        assert_eq!(typed("3", Some("integer")), json!(3));
        assert_eq!(typed("1.5", Some("number")), json!(1.5));
        assert_eq!(typed("true", Some("boolean")), json!(true));
        assert_eq!(typed("draft", Some("string")), json!("draft"));
        assert_eq!(typed("draft", Some("integer")), json!("draft"));
    }

    #[track_caller]
    fn assert_column<T: FormValue>(valid: &[Value], invalid: &[Value]) {
        assert_takes(&T::json_schema(), valid, invalid);
        for value in valid {
            assert!(
                T::decode(value.clone()).is_some(),
                "{} doesn't decode {value}",
                std::any::type_name::<T>()
            );
        }
    }

    #[test]
    fn each_column_type_describes_the_json_it_decodes() {
        assert_column::<String>(&[json!("Ada")], &[json!(1), Value::Null]);
        assert_column::<bool>(&[json!(true)], &[json!("true")]);
        assert_column::<i32>(
            &[json!(-5), json!(2_147_483_647)],
            &[json!(1.5), json!("1"), json!(2_147_483_648_i64)],
        );
        assert_column::<u8>(&[json!(255)], &[json!(256), json!(-1)]);
        assert_column::<u64>(&[json!(0), json!(9_007_199_254_740_991_u64)], &[json!(-1)]);
        assert_column::<i64>(&[json!(-9_007_199_254_740_991_i64)], &[json!("1")]);
        assert_column::<f64>(&[json!(1.5), json!(2)], &[json!("1.5")]);
        assert_column::<Decimal>(
            &[json!("12.50"), json!("-3")],
            &[json!("1e3"), json!(12.5), json!("1.")],
        );
        assert_column::<Timestamp>(
            &[json!("2026-10-05T19:30:00Z")],
            &[json!("2026-10-05"), json!("tomorrow")],
        );
        assert_column::<civil::Date>(&[json!("2026-10-05")], &[json!("2026-13-05"), json!("05/10/2026")]);
        assert_column::<civil::Time>(
            &[json!("09:30"), json!("09:30:15.5")],
            &[json!("9:30"), json!("09:30Z")],
        );
        assert_column::<civil::DateTime>(&[json!("2026-10-05T09:30")], &[json!("2026-10-05T09:30Z")]);
        assert_column::<Uuid>(&[json!("67e55044-10b1-426f-9247-bb680e5fe0c8")], &[json!("67e55044")]);
        assert_column::<Ulid>(
            &[json!("01ARZ3NDEKTSV4RRFFQ69G5FAV"), json!("01arz3ndektsv4rrffq69g5fav")],
            &[
                json!("81ARZ3NDEKTSV4RRFFQ69G5FAV"),
                json!("01ARZ3NDEKTSV4RRFFQ69G5FA"),
                json!("01ARZ3NDEKTSV4RRFFQ69G5FAU"),
            ],
        );
        assert_column::<IpAddr>(&[json!("127.0.0.1"), json!("::1")], &[json!("localhost")]);
        assert_column::<PasswordHash>(&[json!("correct horse")], &[json!(1)]);
        assert_column::<Option<i32>>(&[Value::Null, json!(1)], &[json!("1")]);
        assert_column::<Vec<String>>(&[json!(["a", "b"])], &[json!("a"), json!([1])]);
        assert_column::<Json<[f64; 2]>>(&[json!([1, 2.5])], &[json!([1]), json!([1, 2, 3])]);
        assert_column::<Json<BTreeMap<String, String>>>(&[json!({ "lang": "en" })], &[json!({ "lang": 1 })]);
        assert_column::<Status>(&[json!("in_review")], &[json!("In review"), json!("archived")]);
        assert_eq!(
            Status::json_schema().as_value()["oneOf"][1],
            json!({ "const": "in_review", "title": "In review" })
        );
        assert_column::<Value>(&[json!({ "any": ["thing"] })], &[]);
    }

    fn schema_of(component: impl FormComponent<Post>) -> Schema {
        Box::new(component).into_spec().fields()[0].json_schema()
    }

    #[test]
    fn a_fields_schema_carries_its_rules_label_helper_text_and_default() {
        let title = TextInput::new(Post::TITLE)
            .label("Headline")
            .helper_text("Shown in lists")
            .min_length(3)
            .max_length(80)
            .alpha_dash()
            .default("hello-world");
        let schema = schema_of(title);
        assert_eq!(
            schema.as_value(),
            &json!({
                "type": "string",
                "minLength": 3,
                "maxLength": 80,
                "pattern": "^(?:^[\\p{L}\\p{M}\\p{N}_\\-]+$)$",
                "title": "Headline",
                "description": "Shown in lists",
                "default": "hello-world",
            })
        );
        assert_takes(&schema, &[json!("hello-world")], &[json!("hi"), json!("hello world")]);

        let email = TextInput::new(Post::BODY).email();
        assert_takes(
            &schema_of(email),
            &[json!("ada@example.com"), Value::Null],
            &[json!("ada")],
        );
        let tel = TextInput::new(Post::TITLE).tel();
        assert_takes(&schema_of(tel), &[json!("+1 555-123-4567")], &[json!("call me")]);
        let views = TextInput::new(Post::VIEWS).min_value(0).max_value(10).multiple_of(2);
        assert_takes(
            &schema_of(views),
            &[json!(0), json!(10)],
            &[json!(-2), json!(12), json!(3)],
        );
        let discount = Slider::new(Post::VIEWS).max_value(50);
        assert_takes(&schema_of(discount), &[json!(0), json!(50)], &[json!(51), json!(-1)]);
        let prices = Slider::new(Post::PRICES).min_value(10.0).max_value(20.0);
        assert_takes(
            &schema_of(prices),
            &[json!([10, 20])],
            &[json!([5, 20]), json!([10, 25])],
        );
    }

    #[test]
    fn a_selects_options_are_its_typed_values_and_their_labels() {
        let views = Select::new(Post::VIEWS).options([(1, "Low"), (5, "High")]);
        let schema = schema_of(views);
        assert_eq!(
            schema.as_value()["oneOf"],
            json!([{ "const": 1, "title": "Low" }, { "const": 5, "title": "High" }])
        );
        assert_takes(&schema, &[json!(1), json!(5)], &[json!(2), json!("1")]);

        let tags = Select::new(Post::TAGS)
            .options([("rust", "Rust"), ("go", "Go")])
            .multiple();
        assert_takes(
            &schema_of(tags),
            &[json!([]), json!(["go", "rust"])],
            &[json!(["php"]), json!("rust")],
        );

        let nullable = Select::new(Post::BODY).options([("a", "A")]);
        assert_takes(&schema_of(nullable), &[json!("a"), Value::Null], &[json!("b")]);
    }

    #[test]
    fn a_select_of_codes_says_which_they_are_and_lists_those_that_the_host_names() {
        let every = schema_of(Select::country(Post::TITLE).helper_text("Where it prints."));
        assert_eq!(
            every.as_value()["description"],
            "Where it prints. An ISO 3166-1 country code, such as VN."
        );
        assert!(every.get("enum").is_none(), "{}", every.as_value());

        let named = Select::country(Post::BODY).only(["VN", "SG"]);
        assert_takes(
            &schema_of(named),
            &[json!("VN"), Value::Null],
            &[json!("DE"), json!("vn")],
        );
        let languages = Select::language(Post::TAGS).only(["vi", "en"]);
        assert_takes(&schema_of(languages), &[json!([]), json!(["vi"])], &[json!(["fr"])]);
    }

    #[test]
    fn a_relationship_select_takes_the_related_record_s_key_and_lists_no_options() {
        let author = Select::relationship(Post::ID, User::NAME);
        let schema = schema_of(author);
        assert_eq!(schema.as_value()["type"], "integer");
        assert!(
            schema.get("oneOf").is_none() && schema.get("enum").is_none(),
            "the related resource's scope chooses the options, for each user: {}",
            schema.as_value()
        );
        assert_takes(&schema, &[json!(12)], &[json!("Ada"), json!(1.5)]);
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Speaker {
        name: String,
        #[serde(default)]
        role: Option<String>,
    }

    impl Speaker {
        const NAME: InputField<Self, String> = InputField::new("name");
        const ROLE: InputField<Self, Option<String>> = InputField::new("role");
    }

    impl Input for Speaker {}

    impl FormValue for Speaker {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Speakers;

    impl ModelColumn<Post> for Speakers {
        type Value = Json<Vec<Speaker>>;

        fn name(&self) -> &'static str {
            "speakers"
        }
    }

    struct Editor;

    fn talk() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE).required().max_length(80),
            TextInput::new(Post::BODY).password().current_password(),
            TextInput::new(Post::PRICE).hidden_on(Operation::Create),
            DateTimePicker::new(Post::PUBLISHED_AT),
            Hidden::fill_on_create(Post::VIEWS, |_: &Editor| 0),
            FileUpload::new(Post::TAGS).required(),
            Repeater::new(Speakers).schema(|item| {
                item.components((TextInput::new(Speaker::NAME).required(), TextInput::new(Speaker::ROLE)))
            }),
        ))
    }

    #[test]
    fn a_forms_schema_holds_what_its_page_lets_a_client_send() {
        let form = talk();
        let schema = form.json_schema(Operation::Create, &FieldAccess::default());
        let properties = schema.get("properties").and_then(Value::as_object).unwrap();
        assert_eq!(
            properties.keys().collect::<Vec<_>>(),
            ["title", "published_at", "speakers"]
        );
        assert_eq!(schema.get("required"), Some(&json!(["title"])));
        assert_eq!(schema.get("additionalProperties"), Some(&json!(false)));
        assert_eq!(
            form.spec.required_uploads(Operation::Create, &FieldAccess::default()),
            ["tags"]
        );
        assert_takes(
            &schema,
            &[
                json!({ "title": "Rust meetup" }),
                json!({
                    "title": "Rust meetup",
                    "published_at": null,
                    "speakers": [{ "name": "Ada" }, { "name": "Grace", "role": "host", "id": 3 }],
                }),
            ],
            &[
                json!({}),
                json!({ "title": "Rust meetup", "body": "hunter2" }),
                json!({ "title": "Rust meetup", "speakers": [{ "role": "host" }] }),
                json!({ "title": "Rust meetup", "published_at": "tonight" }),
            ],
        );

        let edit = form.json_schema(Operation::Edit, &FieldAccess::default());
        assert!(
            edit.get("properties").unwrap().get("price").is_some(),
            "the edit page shows the price"
        );
    }

    struct ScanInput;

    impl CustomField for ScanInput {
        const COMPONENT: &'static str = "ScanInput";
        type Props = ();
        type Value = String;
    }

    #[test]
    fn a_custom_fields_upload_is_no_input_of_a_client() {
        let scan = || ScanInput::new(Post::TITLE, ()).uploads(FileRules::new());
        let access = FieldAccess::default();
        let form: Form<Post> = Form::new().components((scan().required(),));
        let schema = form.json_schema(Operation::Create, &access);
        assert_eq!(schema.get("properties"), Some(&json!({})));
        assert!(form.spec.requires_file(&access));
        assert!(!Form::<Post>::new().components((scan(),)).spec.requires_file(&access));
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Publish {
        note: String,
        #[serde(default)]
        notify: bool,
    }

    impl Input for Publish {}

    #[test]
    fn an_input_without_a_form_is_any_object_and_none_is_empty() {
        assert_takes(&Publish::json_schema(), &[json!({ "note": "x" })], &[json!("x")]);
        assert_takes(&<() as Input>::json_schema(), &[json!({})], &[json!({ "note": "x" })]);
        let derived = crate::action::input::input_json_schema(vec![
            ("note", String::json_schema(), true),
            ("notify", bool::json_schema(), false),
        ]);
        assert_takes(
            &derived,
            &[json!({ "note": "x" }), json!({ "note": "x", "notify": true })],
            &[json!({}), json!({ "note": "x", "other": 1 })],
        );
    }
}
