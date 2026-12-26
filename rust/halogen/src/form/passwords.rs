use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::{Field, FormSpec};
use crate::events::{FieldChange, MASKED};

/// The fields of a form whose recorded changes hold a password.
#[derive(Debug, Clone, Default)]
pub struct Passwords(BTreeMap<&'static str, Held>);

#[derive(Debug, Clone)]
enum Held {
    // The value is a password, or a list whose items hold one.
    Whole,
    // The value is one record, whose changes show by field.
    InRecord(Passwords),
}

impl Passwords {
    /// Those of `form`.
    pub fn of_form(form: &FormSpec) -> Self {
        Self::of(form.fields())
    }

    pub(crate) fn of<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Self {
        let mut passwords = Self::default();
        for field in fields {
            if let Some(held) = Held::by(field) {
                passwords.insert(field.name(), held);
            }
        }
        passwords
    }

    pub(crate) fn are_recorded_in(field: &Field) -> bool {
        Held::by(field).is_some()
    }

    /// Whether the field `name` is a password, or a list whose items hold one.
    pub fn holds(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(Held::Whole))
    }

    pub(crate) fn add(&mut self, others: Self) {
        for (name, held) in others.0 {
            self.insert(name, held);
        }
    }

    // Of two fields under one name, such as a resource's and its page's, the one that masks more holds.
    fn insert(&mut self, name: &'static str, held: Held) {
        match (self.0.get_mut(name), held) {
            (Some(Held::Whole), _) => {}
            (Some(Held::InRecord(passwords)), Held::InRecord(others)) => passwords.add(others),
            (_, held) => {
                self.0.insert(name, held);
            }
        }
    }

    /// `changes`, those of the form's fields, without the passwords that they hold. A log may hold changes that a
    /// release before 0.6.1 stored with them.
    pub(crate) fn mask(&self, mut changes: Vec<FieldChange>) -> Vec<FieldChange> {
        for change in changes.iter_mut().filter(|change| change.label.is_none()) {
            if let Some(held) = self.0.get(change.field.as_str()) {
                held.mask(&mut change.old, &mut change.new);
            }
        }
        changes
    }
}

impl Held {
    fn by(field: &Field) -> Option<Self> {
        if field.is_password() || field.holds_secret() {
            return Some(Self::Whole);
        }
        let items = field.items()?;
        let kinds = items.kinds();
        let fields = kinds.iter().flat_map(|kind| kind.form.fields());
        if items.is_one() {
            let passwords = Passwords::of(fields);
            return (!passwords.0.is_empty()).then_some(Self::InRecord(passwords));
        }
        // A related record's item leaves its passwords out.
        let is_related = items.has_many().is_some();
        fields
            .filter(|field| !(is_related && field.is_password()))
            .any(|field| Self::by(field).is_some())
            .then_some(Self::Whole)
    }

    fn mask(&self, old: &mut Value, new: &mut Value) {
        match self {
            Self::Whole => {
                redact(old);
                redact(new);
            }
            Self::InRecord(passwords) => {
                let is_record = |value: &Value| value.is_null() || value.is_object();
                if !is_record(old) || !is_record(new) {
                    redact(old);
                    redact(new);
                    return;
                }
                for &name in passwords.0.keys() {
                    let (from, to) = (member(old, name), member(new, name));
                    if from == to && from != MASKED {
                        for record in [&mut *old, &mut *new].into_iter().filter_map(Value::as_object_mut) {
                            record.remove(name);
                        }
                    } else {
                        put_redacted(old, name, from);
                        put_redacted(new, name, to);
                    }
                }
            }
        }
    }
}

fn member(record: &Value, name: &str) -> Value {
    record.get(name).cloned().unwrap_or_default()
}

/// Sets `name` of `record`, unless it is `null`, to `value` masked.
pub(crate) fn put_redacted(record: &mut Value, name: &str, mut value: Value) {
    if let Value::Object(record) = record {
        redact(&mut value);
        record.insert(name.to_owned(), value);
    }
}

pub(crate) fn redact(value: &mut Value) {
    if !value.is_null() {
        *value = MASKED.into();
    }
}

/// Whether `value` is a mask or holds one, which no write may put into a record.
pub(crate) fn holds_mask(value: &Value) -> bool {
    match value {
        Value::String(text) => text == MASKED,
        Value::Array(items) => items.iter().any(holds_mask),
        Value::Object(members) => members.values().any(holds_mask),
        _ => false,
    }
}

/// Whether a JSON Schema says of a member at any depth that no read returns it.
pub(super) fn is_write_only_within(schema: &Map<String, Value>) -> bool {
    fn within(value: &Value) -> bool {
        match value {
            Value::Object(members) => is_write_only_within(members),
            Value::Array(items) => items.iter().any(within),
            _ => false,
        }
    }
    schema.get("writeOnly") == Some(&Value::Bool(true)) || schema.values().any(within)
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::{Input, InputField};
    use crate::form::{Form, FormValue, Group, Operation, Repeater, TextInput};

    #[derive(Serialize, Deserialize)]
    struct Gateway {
        url: String,
        token: String,
    }

    #[derive(Serialize, Deserialize)]
    struct Region {
        name: String,
        gateways: Json<Vec<Gateway>>,
    }

    #[derive(Serialize, Deserialize)]
    struct Settings {
        name: String,
        key: Option<String>,
        gateways: Json<Vec<Gateway>>,
        regions: Json<Vec<Region>>,
    }

    impl Input for Settings {}

    macro_rules! item {
        ($item:ty) => {
            impl Input for $item {}

            impl FormValue for $item {
                type Input = Self;

                fn decode(value: Value) -> Option<Self> {
                    serde_json::from_value(value).ok()
                }

                fn encode(input: Self) -> Value {
                    serde_json::to_value(input).unwrap()
                }
            }
        };
    }

    item!(Gateway);
    item!(Region);

    const NAME: InputField<Settings, String> = InputField::new("name");
    const KEY: InputField<Settings, Option<String>> = InputField::new("key");
    const GATEWAYS: InputField<Settings, Json<Vec<Gateway>>> = InputField::new("gateways");
    const REGIONS: InputField<Settings, Json<Vec<Region>>> = InputField::new("regions");
    const REGION: InputField<Region, String> = InputField::new("name");
    const REGIONAL: InputField<Region, Json<Vec<Gateway>>> = InputField::new("gateways");
    const URL: InputField<Gateway, String> = InputField::new("url");
    const TOKEN: InputField<Gateway, String> = InputField::new("token");

    fn gateway(form: Form<Gateway>) -> Form<Gateway> {
        form.components((TextInput::new(URL), TextInput::new(TOKEN).password()))
    }

    fn passwords() -> Passwords {
        let form: FormSpec = Form::<Settings>::new()
            .components((
                TextInput::new(NAME),
                TextInput::new(KEY).password(),
                Repeater::new(GATEWAYS).schema(gateway),
                Repeater::new(REGIONS).schema(|region: Form<Region>| {
                    region.components((TextInput::new(REGION), Repeater::new(REGIONAL).schema(gateway)))
                }),
            ))
            .into();
        Passwords::of(form.fields())
    }

    fn change(field: &str, old: Value, new: Value) -> FieldChange {
        FieldChange {
            label: None,
            field: field.into(),
            old,
            new,
            ..FieldChange::default()
        }
    }

    #[test]
    fn a_recorded_list_is_masked_wherever_it_holds_a_password() {
        let gateways = |token: &str| json!([{ "url": "/a", "token": token }]);
        let region = json!([{ "name": "eu", "gateways": gateways("new") }]);
        let once = passwords().mask(vec![
            change("name", json!("a"), json!("b")),
            change("key", Value::Null, json!("new")),
            change("gateways", gateways("old"), gateways("new")),
            change("regions", Value::Null, region),
        ]);
        assert_eq!(
            once,
            [
                change("name", json!("a"), json!("b")),
                change("key", Value::Null, json!(MASKED)),
                change("gateways", json!(MASKED), json!(MASKED)),
                change("regions", Value::Null, json!(MASKED)),
            ]
        );
        assert_eq!(passwords().mask(once.clone()), once);
    }

    // The panel reads a form's passwords once, at boot, before any page or user hides a field.
    #[test]
    fn a_password_counts_where_a_page_or_a_layout_hides_it() {
        let form = Form::<Settings>::new().components((
            TextInput::new(KEY).password().hidden_on(Operation::Edit),
            Group::new()
                .schema((Repeater::new(GATEWAYS).schema(gateway),))
                .hidden_on(Operation::Create),
        ));
        let passwords = Passwords::of_form(&form.into());
        assert_eq!(passwords.0.keys().copied().collect::<Vec<_>>(), ["gateways", "key"]);
        assert!(passwords.holds("key") && !passwords.holds("name"));
    }

    #[test]
    fn a_record_whose_changes_show_by_field_masks_the_passwords_that_changed() {
        let record = Held::InRecord(Passwords([("token", Held::Whole)].into()));
        let masked = |mut old: Value, mut new: Value| {
            record.mask(&mut old, &mut new);
            [old, new]
        };
        assert_eq!(
            masked(
                json!({ "name": "a", "token": "old" }),
                json!({ "name": "b", "token": "new" })
            ),
            [
                json!({ "name": "a", "token": MASKED }),
                json!({ "name": "b", "token": MASKED })
            ]
        );
        assert_eq!(
            masked(
                json!({ "name": "a", "token": "old" }),
                json!({ "name": "b", "token": "old" })
            ),
            [json!({ "name": "a" }), json!({ "name": "b" })]
        );
        assert_eq!(
            masked(Value::Null, json!({ "token": MASKED })),
            [Value::Null, json!({ "token": MASKED })]
        );
    }

    #[test]
    fn of_two_fields_under_one_name_the_one_that_masks_more_holds() {
        let record = |name| Passwords([("gateway", Held::InRecord(Passwords([(name, Held::Whole)].into())))].into());
        let mut both = record("token");
        both.add(record("key"));
        let sent = json!({ "url": "/a", "token": "new", "key": "new" });
        let masked = both.mask(vec![change("gateway", Value::Null, sent.clone())]);
        assert_eq!(masked[0].new, json!({ "url": "/a", "token": MASKED, "key": MASKED }));

        let whole = || Passwords([("gateway", Held::Whole)].into());
        for (mut first, second) in [(record("token"), whole()), (whole(), record("token"))] {
            first.add(second);
            let masked = first.mask(vec![change("gateway", Value::Null, sent.clone())]);
            assert_eq!(masked[0].new, json!(MASKED));
        }
    }

    #[test]
    fn a_mask_is_found_at_any_depth() {
        assert!(holds_mask(&json!({ "city": "Huế", "phone": MASKED })));
        assert!(!holds_mask(&json!([{ "city": "Huế" }, null, 1])));
    }
}
