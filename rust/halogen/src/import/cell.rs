use laravel::time::Timestamp;
use laravel::time::civil::DateTime;
use laravel::time::tz::TimeZone;
use laravel::validation::InvalidInput;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::PanelUser;
use crate::codes;
use crate::i18n;
use crate::panel::AnyPanel;
use crate::schema::{Form, OptionGroup, SelectOption};

// The form's fields by name, whose options have their labels in the reader's language, and the reader's zone.
pub(crate) struct Cells {
    fields: Map<String, Value>,
    zone: TimeZone,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    NotAnAmount { text: String, currency: String },
    SeveralOptions { text: String },
}

impl Refusal {
    pub(super) fn invalid<U: PanelUser>(&self, panel: &AnyPanel<U>, name: &'static str, header: &str) -> InvalidInput {
        let message = match self {
            Self::NotAnAmount { text, currency } => panel.trans(
                "imports.row.not_an_amount",
                &[("column", &header), ("value", text), ("currency", currency)],
            ),
            Self::SeveralOptions { text } => {
                panel.trans("imports.row.several_options", &[("column", &header), ("value", text)])
            }
        };
        InvalidInput::new().with(name, message)
    }
}

impl Cells {
    pub(crate) fn of(form: Form) -> Self {
        let mut fields = Map::new();
        gather(serde_json::to_value(form.components).unwrap_or_default(), &mut fields);
        Self {
            fields,
            zone: i18n::timezone(),
        }
    }

    // What `text` stands for in the field `name`: an amount in the minor unit of its currency, a time in UTC, whose
    // text is in the reader's zone where neither it nor the field has one, and the value of an option by its label. Any
    // other text stays as it is, for the field's rules. `conformance/vectors/imports.json` has the cases.
    pub(super) fn read(&self, name: &str, text: &str) -> Result<String, Refusal> {
        let field = self.fields.get(name).unwrap_or(&Value::Null);
        match field["component"].as_str() {
            Some("TextInput") if field["minorUnits"] == true => {
                let currency = field["currency"].as_str().unwrap_or_default();
                codes::in_minor_units(text, currency).ok_or_else(|| Refusal::NotAnAmount {
                    text: text.to_owned(),
                    currency: currency.to_owned(),
                })
            }
            Some("DateTimePicker") if field["withoutTime"] != true => {
                Ok(self.time(field, text).unwrap_or_else(|| text.to_owned()))
            }
            _ => option(field, text),
        }
    }

    // Whether the field `name` edits pairs of text.
    pub(super) fn holds_pairs(&self, name: &str) -> bool {
        self.fields
            .get(name)
            .is_some_and(|field| field["component"] == "KeyValue")
    }

    // `text` as a message may quote it: as it is, as the field `name` reads it, and as the amount, the day or the number
    // that it is.
    pub(super) fn spellings(&self, name: &str, text: &str) -> Vec<String> {
        let read = self.read(name, text).unwrap_or_else(|_| text.to_owned());
        let field = self.fields.get(name).unwrap_or(&Value::Null);
        let amount = field["currency"]
            .as_str()
            .filter(|_| field["minorUnits"] == true)
            .and_then(|currency| codes::amount(&read, currency));
        let day = |text: &str| {
            text.get(..10)
                .filter(|day| has_shape(day, "0000-00-00"))
                .map(str::to_owned)
        };
        let number = text.parse::<f64>().ok().map(|number| number.to_string());
        let others = [amount, day(text), day(&read), number];
        [text.to_owned(), read]
            .into_iter()
            .chain(others.into_iter().flatten())
            .collect()
    }

    fn time(&self, field: &Value, text: &str) -> Option<String> {
        let (date, clock) = match text.split_once(['T', ' ']) {
            Some((date, clock)) => (date, clock),
            None => (text, "00:00"),
        };
        let (clock, offset) = clock.split_at(clock.find(['Z', '+', '-']).unwrap_or(clock.len()));
        let is_offset = offset.is_empty() || offset == "Z" || has_shape(&offset[1..], "00:00");
        if !has_shape(date, "0000-00-00") || !is_offset {
            return None;
        }
        let seconds = match clock {
            clock if has_shape(clock, "00:00") => ":00",
            clock if has_shape(clock, "00:00:00") => "",
            _ => return None,
        };
        let wall = format!("{date}T{clock}{seconds}");
        let read: DateTime = wall.parse().ok()?;
        // A leap second reads as the second before it.
        if read.strftime("%Y-%m-%dT%H:%M:%S").to_string() != wall {
            return None;
        }
        if field["withoutTimezone"] == true {
            return offset.is_empty().then_some(wall);
        }
        let at = if offset.is_empty() {
            let own = field["timezone"].as_str().and_then(|zone| i18n::time_zone(zone).ok());
            own.as_ref().unwrap_or(&self.zone).to_timestamp(read).ok()?
        } else {
            format!("{wall}{offset}").parse::<Timestamp>().ok()?
        };
        Some(at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
    }
}

// A field's own children, such as a repeater's, are named within it.
fn gather(components: Value, fields: &mut Map<String, Value>) {
    let Value::Array(components) = components else {
        return;
    };
    for mut component in components {
        if let Some(name) = component["name"].as_str().map(str::to_owned) {
            fields.entry(name).or_insert(component);
        } else if component["relationship"].is_null() {
            gather(component["children"].take(), fields);
        }
    }
}

// Whether `text` has a digit for each `0` of `shape`, and its other characters.
fn has_shape(text: &str, shape: &str) -> bool {
    text.len() == shape.len()
        && text.bytes().zip(shape.bytes()).all(|(byte, shape)| match shape {
            b'0' => byte.is_ascii_digit(),
            shape => byte == shape,
        })
}

fn option(field: &Value, text: &str) -> Result<String, Refusal> {
    let mut options: Vec<SelectOption> = props(field, "options");
    options.extend(
        props::<OptionGroup>(field, "optionGroups")
            .into_iter()
            .flat_map(|group| group.options),
    );
    if options.iter().any(|option| option.value == text) {
        return Ok(text.to_owned());
    }
    let label = text.to_lowercase();
    options.retain(|option| option.label.trim().to_lowercase() == label);
    match options.split_first() {
        None => Ok(text.to_owned()),
        Some((first, others)) if others.iter().all(|other| other.value == first.value) => Ok(first.value.clone()),
        Some(_) => Err(Refusal::SeveralOptions { text: text.to_owned() }),
    }
}

// A host's component may name something else so.
fn props<T: for<'de> Deserialize<'de>>(field: &Value, name: &str) -> Vec<T> {
    Vec::deserialize(&field[name]).unwrap_or_default()
}

// The boolean that `text` says in any case, and `text` for one that says none.
pub(super) fn boolean(text: &str) -> Value {
    match text.to_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Value::Bool(true),
        "false" | "0" | "no" | "off" => Value::Bool(false),
        _ => Value::String(text.to_owned()),
    }
}

// The pairs that `text` holds as JSON, and `text` for one that holds none.
pub(super) fn pairs(text: &str) -> Value {
    serde_json::from_str(text)
        .ok()
        .filter(|pairs: &Value| pairs.is_object() || pairs.is_array())
        .unwrap_or_else(|| Value::String(text.to_owned()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn vectors() -> Value {
        serde_json::from_str(include_str!("../../../../conformance/vectors/imports.json")).unwrap()
    }

    #[test]
    fn a_cell_reads_as_every_language_reads_it() {
        let vectors = vectors();
        for case in vectors["cells"].as_array().unwrap() {
            let cells = Cells {
                fields: Map::from_iter([("value".to_owned(), case["field"].clone())]),
                zone: i18n::time_zone(vectors["timezone"].as_str().unwrap()).unwrap(),
            };
            let read = match cells.read("value", case["cell"].as_str().unwrap()) {
                Ok(text) => (json!(text), Value::Null),
                Err(Refusal::NotAnAmount { .. }) => (Value::Null, json!("amount")),
                Err(Refusal::SeveralOptions { .. }) => (Value::Null, json!("options")),
            };
            assert_eq!(
                read,
                (case["reads"].clone(), case["refused"].clone()),
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn a_boolean_is_one_of_the_shared_words() {
        for case in vectors()["booleans"].as_array().unwrap() {
            let expected = if case["reads"].is_null() {
                &case["cell"]
            } else {
                &case["reads"]
            };
            assert_eq!(&boolean(case["cell"].as_str().unwrap()), expected);
        }
    }
}
