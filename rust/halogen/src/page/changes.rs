use serde_json::{Map, Value};

use crate::events::{FieldChange, MASKED};
use crate::form::{Field, FormSpec};

// What a save of a page's form changed, `before` being what its `mount` gave. A password is masked, as is a list whose
// items hold one, and the user's current password, which no save keeps, is left out.
pub(crate) fn changes(
    form: &FormSpec,
    before: Option<&Map<String, Value>>,
    after: &Map<String, Value>,
) -> Vec<FieldChange> {
    form.fields()
        .filter(|field| !field.is_current_password())
        .filter_map(|field| {
            let name = field.name();
            let old = filled(field, before.and_then(|before| before.get(name)));
            let new = filled(field, after.get(name));
            (old != new).then(|| FieldChange {
                field: name.into(),
                label: None,
                old: shown(field, old),
                new: shown(field, new),
            })
        })
        .collect()
}

// A password left blank is none.
fn filled<'a>(field: &Field, value: Option<&'a Value>) -> &'a Value {
    value
        .filter(|value| !(field.is_password() && value.as_str() == Some("")))
        .unwrap_or(&Value::Null)
}

fn shown(field: &Field, value: &Value) -> Value {
    if value.is_null() || !holds_password(field) {
        return value.clone();
    }
    MASKED.into()
}

fn holds_password(field: &Field) -> bool {
    field.is_password()
        || field
            .items()
            .is_some_and(|items| items.kinds().iter().any(|kind| kind.form.fields().any(holds_password)))
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::{Input, InputField};
    use crate::form::{Form, FormValue, Repeater, TextInput};

    #[derive(Serialize, Deserialize)]
    struct Gateway {
        url: String,
        secret: String,
    }

    impl Input for Gateway {}

    impl FormValue for Gateway {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    impl Gateway {
        const URL: InputField<Self, String> = InputField::new("url");
        const SECRET: InputField<Self, String> = InputField::new("secret");
    }

    #[derive(Serialize, Deserialize)]
    struct Settings {
        name: String,
        key: Option<String>,
        password: Option<String>,
        gateways: laravel::db::Json<Vec<Gateway>>,
    }

    impl Input for Settings {}

    impl Settings {
        const NAME: InputField<Self, String> = InputField::new("name");
        const KEY: InputField<Self, Option<String>> = InputField::new("key");
        const PASSWORD: InputField<Self, Option<String>> = InputField::new("password");
        const GATEWAYS: InputField<Self, laravel::db::Json<Vec<Gateway>>> = InputField::new("gateways");
    }

    fn form() -> FormSpec {
        Form::<Settings>::new()
            .components((
                TextInput::new(Settings::NAME),
                TextInput::new(Settings::KEY).password(),
                TextInput::new(Settings::PASSWORD).password().current_password(),
                Repeater::new(Settings::GATEWAYS).schema(|gateway: Form<Gateway>| {
                    gateway.components((TextInput::new(Gateway::URL), TextInput::new(Gateway::SECRET).password()))
                }),
            ))
            .into()
    }

    fn object(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(object) => object,
            _ => panic!("{value} is an object"),
        }
    }

    fn change(field: &str, old: Value, new: Value) -> FieldChange {
        FieldChange {
            label: None,
            field: field.into(),
            old,
            new,
        }
    }

    #[test]
    fn a_save_tells_the_fields_that_it_changed_without_their_secrets() {
        let before = object(json!({
            "name": "The Forge", "key": null, "password": null, "gateways": [{ "url": "/a", "secret": "old" }], "id": 1,
        }));
        let after = object(json!({
            "name": "The Anvil", "key": "k-1", "password": "typed", "gateways": [{ "url": "/a", "secret": "new" }], "id": 2,
        }));
        assert_eq!(
            changes(&form(), Some(&before), &after),
            [
                change("name", json!("The Forge"), json!("The Anvil")),
                change("key", Value::Null, json!(MASKED)),
                change("gateways", json!(MASKED), json!(MASKED)),
            ]
        );
        assert_eq!(changes(&form(), Some(&after), &after), []);
    }

    #[test]
    fn a_form_that_starts_empty_changes_each_field_that_it_fills() {
        let after = object(json!({ "name": "The Forge", "key": "", "password": null, "gateways": null }));
        assert_eq!(
            changes(&form(), None, &after),
            [change("name", Value::Null, json!("The Forge"))]
        );
    }
}
