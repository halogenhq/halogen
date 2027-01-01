use serde_json::{Map, Value};

use super::RecordOptions;
use crate::form::options::{icon_labels, item_option_labels};
use crate::form::{Field, FieldAccess, adds_choices, item_search_result_labels, search_result_labels, with_new_items};
use crate::panel::AnyPanel;
use crate::schema::{self, Operation};
use crate::{PanelUser, Resource};

pub(crate) async fn option_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &dyn Resource<U>,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let (Some(user), Some(values), Operation::Edit) = (user, record.as_object(), operation) else {
        return labels_of(panel, user, resource, record, operation).await;
    };
    // The record has no value of a list that the user may not see.
    let mut lists = resource.schema().form_fields();
    lists.retain(|field| values.contains_key(field.name()));
    if !adds_choices(lists.iter().copied()) {
        return labels_of(panel, Some(user), resource, record, operation).await;
    }
    let access = resource.schema().form_access(user).await?;
    let record = Value::Object(with_new_items(lists, operation, &access, values.clone()));
    labels_of(panel, Some(user), resource, &record, operation).await
}

async fn labels_of<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &dyn Resource<U>,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    // A form may declare a column twice, such as a hidden field that fills it on create beside the select that shows it
    // on edit.
    let mut fields = resource.schema().form_fields();
    fields.retain(|field| !field.is_hidden_on(operation));
    for (name, _) in resource.schema().relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(name) else {
            continue;
        };
        let field = fields.iter().find(|field| field.name() == name);
        let Some(offered) = field.and_then(|field| field.relationship()) else {
            continue;
        };
        let Some(related) = panel.related(user, resource, name).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        let keys = match value {
            Value::Array(keys) => keys.as_slice(),
            value => std::slice::from_ref(value),
        };
        let mut options = related
            .reads()
            .record_options_for(user, offered, keys)
            .await?
            .into_iter()
            .flatten();
        if value.is_array() {
            let options = options.map(serde_json::to_value).collect::<Result<Vec<_>, _>>()?;
            if !options.is_empty() {
                labels.insert(name.to_owned(), Value::Array(options));
            }
        } else if let Some(option) = options.next() {
            labels.insert(name.to_owned(), Value::String(option.label));
        }
    }
    let values = record.as_object();
    for field in &fields {
        let (Some(values), Some(_)) = (values, field.morph()) else {
            continue;
        };
        let (Some(options), Some(key)) = (
            field.record_options_in(values),
            values.get(field.name()).filter(|key| !key.is_null()),
        ) else {
            continue;
        };
        let chosen = chosen_options(panel, user, options, std::slice::from_ref(key)).await?;
        if let Some(option) = chosen.into_iter().flatten().next() {
            labels.insert(field.name().to_owned(), Value::String(option.label));
        }
    }
    for field in &fields {
        if let Some(value) = record.get(field.name())
            && let Some(label) = search_result_labels(field, value).await?
        {
            labels.insert(field.name().to_owned(), label);
        }
    }
    if let Some(record) = record.as_object() {
        labels.extend(item_search_result_labels(fields.iter().copied(), record, operation).await?);
        for (path, options) in item_option_labels(Some(panel), user, fields.iter().copied(), record, operation).await? {
            labels.insert(path, serde_json::to_value(options)?);
        }
        for (path, nodes) in icon_labels(fields, record, operation) {
            labels.insert(path, serde_json::to_value(nodes)?);
        }
    }
    Ok(labels)
}

pub(crate) async fn default_labels<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    access: &FieldAccess,
) -> laravel::Result<Map<String, Value>> {
    let fields = resource.schema().form_fields();
    let start = starting_values(fields.iter().copied(), Operation::Create, access);
    let start = Value::Object(with_new_items(fields, Operation::Create, access, start));
    labels_of(panel, Some(user), resource, &start, Operation::Create).await
}

/// What `fields` start with on the page of `operation` for the user of `access`.
pub(crate) fn starting_values<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    operation: Operation,
    access: &FieldAccess,
) -> Map<String, Value> {
    fields
        .into_iter()
        .filter(|field| !field.is_hidden_on(operation) && !access.is_hidden(field.name()))
        .filter_map(|field| {
            let start = access.default_of(field.name()).or(field.default_value())?;
            Some((field.name().to_owned(), start.clone()))
        })
        .collect()
}

// `None` when the panel lets the user see none of the records' resource.
async fn chosen_options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    options: &RecordOptions,
    keys: &[Value],
) -> laravel::Result<Option<Vec<schema::SelectOption>>> {
    let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
        return Ok(None);
    };
    if !related.authorization().can_view_any(user).await? {
        return Ok(None);
    }
    let found = related.reads().record_options_for(user, options, keys).await?;
    Ok(Some(found.into_iter().flatten().collect()))
}
