use serde_json::{Map, Value};

use super::ExposedField;
use crate::Resource;
use crate::resource::TableAnswer;

/// The title of `record` for a client that `withheld` keeps from some fields: the value of the
/// resource's `record_title_attribute`, unless it is one of them, or else the route key, since the
/// title that the resource's `record_title` computes may read them.
///
/// # Errors
///
/// When `record` isn't a record of the resource's model.
pub fn withheld_title<U>(
    resource: &dyn Resource<U>,
    record: &crate::ErasedRecord<'_>,
    withheld: &[&'static str],
) -> laravel::Result<String> {
    let declared = resource.schema().declared();
    let column = declared
        .record_title_attribute
        .as_deref()
        .filter(|attribute| !KeptOut::of(resource, withheld).holds(attribute))
        .unwrap_or(declared.record_route_key_name.as_str());
    let values = resource.reads().record_attributes(record, &[column])?;
    Ok(values.get(column).and_then(text).unwrap_or_default())
}

// What the resource declares leaves out the columns that its table shows to some users alone.
pub(super) fn with_every_column<U>(resource: &dyn Resource<U>) -> crate::schema::Resource {
    let mut declared = resource.schema().declared();
    let columns = &mut declared.table.columns;
    for column in resource.schema().table_schema_for(&TableAnswer::default()).columns {
        if !columns.iter().any(|declared| declared.name == column.name) {
            columns.push(column);
        }
    }
    declared
}

pub(super) fn column_labels(table: &crate::schema::Table) -> Map<String, Value> {
    table
        .columns
        .iter()
        .filter_map(|column| {
            let labels = column.props.get("labels")?.as_array()?;
            Some((column.name.clone(), Value::Object(value_labels(labels))))
        })
        .collect()
}

pub(super) fn entry_labels(infolist: &crate::schema::Infolist) -> laravel::Result<Map<String, Value>> {
    fn collect(value: &Value, labels: &mut Map<String, Value>) {
        match value {
            Value::Object(component) => match component.get("name").and_then(Value::as_str) {
                Some(name) => {
                    if let Some(entries) = component.get("labels").and_then(Value::as_array) {
                        labels.insert(name.to_owned(), Value::Object(value_labels(entries)));
                    }
                }
                None => component.values().for_each(|value| collect(value, labels)),
            },
            Value::Array(items) => items.iter().for_each(|item| collect(item, labels)),
            _ => {}
        }
    }
    let mut labels = Map::new();
    collect(&serde_json::to_value(infolist)?, &mut labels);
    Ok(labels)
}

pub(super) fn field_labels(fields: &[ExposedField]) -> Map<String, Value> {
    fields
        .iter()
        .filter_map(|field| {
            let choices = field.schema.get("oneOf")?.as_array()?;
            let labels: Map<String, Value> = choices
                .iter()
                .filter_map(|choice| Some((text(choice.get("const")?)?, choice.get("title")?.clone())))
                .collect();
            (!labels.is_empty()).then(|| (field.name.to_owned(), Value::Object(labels)))
        })
        .collect()
}

fn value_labels(entries: &[Value]) -> Map<String, Value> {
    entries
        .iter()
        .filter_map(|entry| Some((text(entry.get("value")?)?, entry.get("label")?.clone())))
        .collect()
}

pub(super) fn shaped(
    attributes: Map<String, Value>,
    kept_out: &KeptOut<'_>,
    labels: &Map<String, Value>,
) -> Map<String, Value> {
    attributes
        .into_iter()
        .filter(|(name, _)| !name.starts_with('$') && !kept_out.holds(name))
        .map(|(name, value)| {
            let label = labels
                .get(&name)
                .zip(text(&value))
                .and_then(|(labels, value)| labels.get(&value).cloned());
            let value = match label {
                Some(label) => serde_json::json!({ "value": value, "label": label }),
                None => value,
            };
            (name, value)
        })
        .collect()
}

// What an interface keeps from its clients: the fields that its resource names, and the relations whose foreign key is
// one of them, since the related record tells whom the key names.
pub(super) struct KeptOut<'a> {
    pub(super) fields: &'a [&'static str],
    relations: Vec<&'static str>,
}

impl<'a> KeptOut<'a> {
    pub(super) fn of<U>(resource: &dyn Resource<U>, fields: &'a [&'static str]) -> Self {
        let relations = if fields.is_empty() {
            Vec::new()
        } else {
            let keys = resource.schema().foreign_keys().into_iter();
            keys.filter(|(_, foreign_key)| fields.contains(foreign_key))
                .map(|(relation, _)| relation)
                .collect()
        };
        Self { fields, relations }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    pub(super) fn holds(&self, name: &str) -> bool {
        let column = name.split_once('.').map_or(name, |(column, _)| column);
        self.fields.contains(&name)
            || self.fields.contains(&column)
            || self.relations.iter().any(|relation| shows_relation(name, relation))
    }
}

// Whether `name` is `relation`'s, under which a model serializes its loaded records, or what a table, an infolist or
// the model names after it: `user__name`, `comments_count` or `comments_sum_votes`.
pub(super) fn shows_relation(name: &str, relation: &str) -> bool {
    let aggregates = ["_sum_", "_avg_", "_min_", "_max_"];
    name.strip_prefix(relation).is_some_and(|value| {
        matches!(value, "" | "_count" | "_exists")
            || value.starts_with('.')
            || value.starts_with("__")
            || aggregates.iter().any(|aggregate| value.starts_with(aggregate))
    })
}

pub(super) fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn without_fee() -> KeptOut<'static> {
        KeptOut {
            fields: &["fee"],
            relations: Vec::new(),
        }
    }

    #[test]
    fn an_attribute_kept_out_leaves_with_its_relation_s_columns_and_a_value_gains_its_label() {
        let labels = Map::from_iter([("stage".to_owned(), json!({ "in_review": "In review" }))]);
        let row = Map::from_iter([
            ("title".to_owned(), json!("Rust")),
            ("fee".to_owned(), json!(300)),
            ("fee.currency".to_owned(), json!("EUR")),
            ("stage".to_owned(), json!("in_review")),
            ("$title".to_owned(), json!("Rust")),
        ]);
        assert_eq!(
            Value::Object(shaped(row, &without_fee(), &labels)),
            json!({ "title": "Rust", "stage": { "value": "in_review", "label": "In review" } })
        );
    }

    #[test]
    fn what_shows_a_relation_leaves_with_its_foreign_key() {
        let names = [
            "title",
            "user_id",
            "user",
            "user__name",
            "user_exists",
            "user_agent",
            "comments_count",
        ];
        let row = Map::from_iter(names.map(|name| (name.to_owned(), json!(1))));
        let kept_out = KeptOut {
            fields: &["user_id"],
            relations: vec!["user"],
        };
        let read = shaped(row, &kept_out, &Map::new());
        assert_eq!(
            Value::Object(read),
            json!({ "title": 1, "user_agent": 1, "comments_count": 1 })
        );
    }

    #[test]
    fn a_view_page_s_entries_and_a_form_s_options_label_their_values() {
        let infolist: crate::schema::Infolist = serde_json::from_value(json!({
            "columns": { "default": 1 },
            "components": [{
                "component": "Section",
                "children": [
                    { "component": "TextEntry", "name": "stage", "labels": [{ "value": "in_review", "label": "In review" }] },
                    {
                        "component": "RepeatableEntry",
                        "name": "speakers",
                        "schema": [{ "component": "TextEntry", "name": "role", "labels": [{ "value": "host", "label": "Host" }] }],
                    },
                ],
            }],
        }))
        .unwrap();
        assert_eq!(
            Value::Object(entry_labels(&infolist).unwrap()),
            json!({ "stage": { "in_review": "In review" } })
        );
        let role = ExposedField {
            name: "role",
            label: "Role".into(),
            schema: json!({ "oneOf": [{ "const": "admin", "title": "Admin" }, { "const": "viewer", "title": "Viewer" }] }),
        };
        let bio = ExposedField {
            name: "bio",
            label: "Bio".into(),
            schema: json!({ "type": "string" }),
        };
        assert_eq!(
            Value::Object(field_labels(&[role, bio])),
            json!({ "role": { "admin": "Admin", "viewer": "Viewer" } })
        );
    }
}
