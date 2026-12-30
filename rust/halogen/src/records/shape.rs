use serde_json::{Map, Value};

use super::ExposedField;
use crate::Resource;
use crate::resource::TableAnswer;
use crate::resource::unseen::Unseen;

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
        .filter(|attribute| !Unseen::excluding(resource, withheld).holds(attribute))
        .unwrap_or(declared.record_route_key_name.as_str());
    if declared.record_title_attribute.as_deref() == Some(column)
        && let Some(title) = resource.identity().translated(record, column)?
    {
        return Ok(title);
    }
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
    mut attributes: Map<String, Value>,
    kept_out: &Unseen,
    labels: &Map<String, Value>,
) -> Map<String, Value> {
    kept_out.leave_out_of(&mut attributes);
    labelled(attributes, labels)
}

// Without the members that the pages keep for themselves, such as `$title`, and with a value's label where it has one.
pub(super) fn labelled(attributes: Map<String, Value>, labels: &Map<String, Value>) -> Map<String, Value> {
    attributes
        .into_iter()
        .filter(|(name, _)| !name.starts_with('$'))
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

    fn without_fee() -> Unseen {
        let mut hidden = Unseen::default();
        hidden.hide("fee");
        hidden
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
        let read = shaped(row, &Unseen::with_relation("user_id", "user"), &Map::new());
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
