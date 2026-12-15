//! The options of a form's selects, which a schema page, a record page and a dashboard's filters
//! serve under their own paths, and the labels of the records that its relationship selects chose.

use std::any::TypeId;
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::Resource;
use crate::form::{
    FieldAccess, Form, item_fields, item_form_fields, item_search_result_labels, located, search_result_labels,
    search_results,
};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::RecordOptions;
use crate::schema::SelectOption;
use crate::schema::props::{OptionLabel, OptionLabels};

/// The options that `field` of `form`, a select of a page's own form or of its lists' items, offers
/// `user`, whose `access` to the form decides what they may change, as a dashboard's filters, a
/// schema page and a record page serve them under their own paths:
///
/// - a relationship select's are the records of its related model's resource that `search` finds,
///   within that resource's query scope, for a user whom it allows to `view_any`;
/// - a select whose options follow other fields gets them for `parent`, their values.
///
/// A field hidden from the user, or one they may not change, is a `403`, and any other field a `404`.
pub(crate) async fn form_options<M: 'static, U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    form: &Form<M>,
    access: &FieldAccess,
    field: &str,
    search: Option<&str>,
    parent: Value,
) -> laravel::Result<Vec<SelectOption>> {
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let (found, locked) = located(form.fields(), access, field).ok_or_else(|| laravel::abort(404))?;
    if found.relationship().is_none() && found.options_from().is_none() && found.search_options().is_none() {
        return Err(laravel::abort(404));
    }
    // A read-only select shows its choice from the page's option labels and never searches.
    if locked {
        return Err(laravel::abort(403));
    }
    if let Some(options) = found.relationship() {
        let related = options
            .model()
            .and_then(|model| panel.resource_of(model))
            .ok_or_else(|| laravel::abort(404))?;
        if !related.authorization().can_view_any(Some(user)).await? {
            return Err(laravel::abort(403));
        }
        let mut options = options.clone();
        options.set_search(search);
        return Ok(related.reads().record_options(user, &options).await?.into_items());
    }
    if let Some(found) = search_results(found, search.unwrap_or_default()).await? {
        return Ok(found);
    }
    form.dependent_options(field, parent)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// The labels of the records that the relationship selects of `form` hold in `values`, by field,
/// and those that a select in its lists' items chose across the items, by its path, among the
/// records that each offers `user`: a page's form shows its choices with them.
pub(crate) async fn form_option_labels<M: 'static, U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    form: &Form<M>,
    values: &Map<String, Value>,
) -> laravel::Result<OptionLabels> {
    let mut labels = OptionLabels::default();
    for field in form.fields() {
        let (Some(options), Some(value)) = (
            field.relationship(),
            values.get(field.name()).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let Some(related) = viewable(panel, user, options).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        let keys = match value {
            Value::Array(keys) => keys.as_slice(),
            key => std::slice::from_ref(key),
        };
        let mut chosen = related
            .reads()
            .record_options_for(user, options, keys)
            .await?
            .into_iter()
            .flatten();
        let label = match value {
            Value::Array(_) => OptionLabel::Options(chosen.collect()),
            _ => match chosen.next() {
                Some(option) => OptionLabel::Label(option.label),
                None => continue,
            },
        };
        labels.0.insert(field.name().to_owned(), label);
    }
    for field in form.fields() {
        if let Some(value) = values.get(field.name())
            && let Some(label) = search_result_labels(field, value).await?
        {
            labels.0.insert(field.name().to_owned(), serde_json::from_value(label)?);
        }
    }
    for (path, label) in item_search_result_labels(form.fields(), values).await? {
        labels.0.insert(path, serde_json::from_value(label)?);
    }
    let mut chosen: BTreeMap<String, (&RecordOptions, Vec<Value>)> = BTreeMap::new();
    for item in item_fields(form.fields(), values) {
        let (Some(options), Some(value)) = (item.field.relationship(), item.values.get(item.field.name())) else {
            continue;
        };
        let (_, values) = chosen.entry(item.path).or_insert_with(|| (options, Vec::new()));
        if !value.is_null() && !values.contains(value) {
            values.push(value.clone());
        }
    }
    for (path, (options, values)) in chosen {
        if values.is_empty() {
            continue;
        }
        let Some(related) = viewable(panel, user, options).await? else {
            continue;
        };
        let options = related
            .reads()
            .record_options_for(user, options, &values)
            .await?
            .into_iter()
            .flatten()
            .collect();
        labels.0.insert(path, OptionLabel::Options(options));
    }
    Ok(labels)
}

/// The panel's resource of the related model of `options`, when it lets `user` list its records.
async fn viewable<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
) -> laravel::Result<Option<&'p dyn Resource<U>>> {
    let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
        return Ok(None);
    };
    Ok(related
        .authorization()
        .can_view_any(Some(user))
        .await?
        .then_some(&**related))
}

/// The related models of the relationship selects of `form`, by field, and of those in its lists'
/// items, by their names in their items, whose resources serve their options.
pub(crate) fn related_models<M: 'static>(form: &Form<M>) -> Vec<(&'static str, TypeId)> {
    let items = item_form_fields(form.fields());
    form.fields()
        .chain(items.into_iter().map(|(_, field)| field))
        .filter_map(|field| Some((field.name(), field.relationship()?.model()?)))
        .collect()
}

/// The panel's resources of the related models of `form`'s relationship selects, as
/// [`related_models`] lists them, whose query scopes bound the records that a save may choose.
pub(crate) fn related_resources<'p, M: 'static, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    form: &Form<M>,
) -> Vec<(&'static str, &'p dyn Resource<U>)> {
    related_models(form)
        .into_iter()
        .filter_map(|(field, model)| Some((field, &**panel.resource_of(model)?)))
        .collect()
}
