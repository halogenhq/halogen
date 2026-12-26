use serde_json::{Map, Value};

use super::RecordOptions;
use crate::form::options::{icon_labels, item_option_labels};
use crate::form::{Field, FieldAccess, field_of_page, item_search_result_labels, search_result_labels};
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
    let mut labels = Map::new();
    let fields = resource.schema().form_fields();
    for (name, _) in resource.schema().relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(name) else {
            continue;
        };
        // A form may declare the column twice, such as a hidden field that fills it on create beside the select that
        // shows it on edit.
        let field =
            field_of_page(fields.iter().copied(), name, operation).filter(|field| !field.is_hidden_on(operation));
        let Some(offered) = field.and_then(Field::relationship) else {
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
    for field in fields.iter().filter(|field| !field.is_hidden_on(operation)) {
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
        labels.extend(item_search_result_labels(resource.schema().form_fields(), record).await?);
        for (path, options) in item_option_labels(Some(panel), user, resource.schema().form_fields(), record).await? {
            labels.insert(path, serde_json::to_value(options)?);
        }
        for (path, nodes) in icon_labels(fields, record) {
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
    let defaults = Value::Object(access.defaults());
    option_labels(panel, Some(user), resource, &defaults, Operation::Create).await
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
