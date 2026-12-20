use std::any::TypeId;
use std::collections::BTreeMap;

use laravel::http::Request;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::form::{
    FieldAccess, FormSpec, item_fields, item_form_fields, item_search_result_labels, located, search_result_labels,
    search_results,
};
use crate::panel::AnyPanel;
use crate::resource::RecordOptions;
use crate::schema::props::{OptionLabel, OptionLabels};
use crate::schema::{CheckboxListOptions, SelectOption};
use crate::{PanelUser, Resource};

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum FieldOptions {
    List(Vec<SelectOption>),
    Page(Paginator<SelectOption>),
    Record(CheckboxListOptions),
}

/// What the query string of a field's options asks for.
#[derive(Debug, Default)]
pub(crate) struct OptionsQuery {
    pub(crate) search: Option<String>,
    pub(crate) page: Option<u64>,
    // The route key of the record that a select with `ignore_record` leaves out, or whose related value's options a
    // checkbox list loads.
    pub(crate) record: Option<String>,
    // One parent's value, or a list of several parents', in order.
    pub(crate) parent: Value,
    // The values that a field holds outside the page that it searched, whose labels it asks for.
    pub(crate) values: Vec<String>,
}

// The most values whose labels one request asks for.
const VALUES_LIMIT: usize = 50;

impl OptionsQuery {
    pub(crate) fn of(request: &Request) -> Self {
        let (mut query, mut parents) = (Self::default(), Vec::new());
        for (key, value) in form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes()) {
            let value = value.trim();
            match &*key {
                "parent[]" => parents.push(Value::from(value)),
                "values[]" if !value.is_empty() && query.values.len() < VALUES_LIMIT => {
                    query.values.push(value.to_owned())
                }
                _ if value.is_empty() => {}
                "search" => query.search = Some(value.to_owned()),
                // A page that isn't a number is the first.
                "page" => query.page = Some(value.parse().unwrap_or(1)),
                "record" => query.record = Some(value.to_owned()),
                "parent" => query.parent = Value::from(value),
                _ => {}
            }
        }
        if !parents.is_empty() {
            query.parent = Value::Array(parents);
        }
        query
    }
}

pub(crate) async fn form_options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    form: &FormSpec,
    access: &FieldAccess,
    field: &str,
    query: OptionsQuery,
) -> laravel::Result<FieldOptions> {
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let (found, locked) = located(form.fields(), access, field).ok_or_else(|| laravel::abort(404))?;
    if !found.loads_options() {
        return Err(laravel::abort(404));
    }
    // A read-only select shows its choice from the page's option labels and never searches.
    if locked {
        return Err(laravel::abort(403));
    }
    if let Some(morph) = found.morph()
        && morph.of(Some(&query.parent)).is_none()
    {
        return Ok(FieldOptions::List(Vec::new()));
    }
    if let Some(options) = found.record_options_of(&query.parent) {
        let related = options
            .model()
            .and_then(|model| panel.resource_of(model))
            .ok_or_else(|| laravel::abort(404))?;
        if !related.authorization().can_view_any(Some(user)).await? {
            return Err(laravel::abort(403));
        }
        let mut options = options.clone();
        options.set_search(query.search.as_deref());
        if let Some(page) = query.page {
            options.set_page(page);
        }
        let found = related.reads().record_options(user, &options).await?;
        return Ok(match query.page {
            Some(_) => FieldOptions::Page(found),
            None => FieldOptions::List(found.into_items()),
        });
    }
    if let Some(found) = search_results(found, query.search.as_deref().unwrap_or_default()).await? {
        return Ok(FieldOptions::List(found));
    }
    form.dependent_options(field, query.parent)
        .await?
        .map(FieldOptions::List)
        .ok_or_else(|| laravel::abort(404))
}

// Without a panel, a relationship select's choices have no labels.
pub(crate) async fn form_option_labels<U: Send + Sync + 'static>(
    panel: Option<&AnyPanel<U>>,
    user: &U,
    form: &FormSpec,
    values: &Map<String, Value>,
) -> laravel::Result<OptionLabels> {
    let mut labels = OptionLabels::default();
    for field in form.fields() {
        let (Some(options), Some(value)) = (
            field.record_options_in(values),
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
            .record_options_for(Some(user), options, keys)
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
    for (path, options) in item_option_labels(panel, Some(user), form.fields(), values).await? {
        labels.0.insert(path, OptionLabel::Options(options));
    }
    Ok(labels)
}

// Two types of a polymorphic relation may share a key, so each of its records names its type as `parent`.
pub(crate) async fn item_option_labels<'a, U: Send + Sync + 'static>(
    panel: Option<&AnyPanel<U>>,
    user: Option<&U>,
    fields: impl IntoIterator<Item = &'a crate::form::Field>,
    values: &'a Map<String, Value>,
) -> laravel::Result<BTreeMap<String, Vec<SelectOption>>> {
    // The keys chosen at each path, and at a polymorphic relation's, of each type.
    type Chosen<'o> = BTreeMap<(String, Option<String>), (&'o RecordOptions, Vec<Value>)>;
    let mut chosen = Chosen::new();
    for item in item_fields(fields, values) {
        let name = item.field.name();
        let (Some(options), Some(value)) = (
            item.field.record_options_in(item.values),
            item.values.get(name).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let kind = item
            .field
            .morph()
            .and_then(|morph| item.values.get(morph.kind))
            .and_then(crate::table::option_text);
        let (_, keys) = chosen.entry((item.path, kind)).or_insert_with(|| (options, Vec::new()));
        if !keys.contains(value) {
            keys.push(value.clone());
        }
    }
    let mut labels: BTreeMap<String, Vec<SelectOption>> = BTreeMap::new();
    for ((path, kind), (options, keys)) in chosen {
        let Some(related) = panel
            .zip(options.model())
            .and_then(|(panel, model)| panel.resource_of(model))
        else {
            continue;
        };
        if !related.authorization().can_view_any(user).await? {
            continue;
        }
        let found = related.reads().record_options_for(user, options, &keys).await?;
        let found = found.into_iter().flatten().map(|mut option| {
            if kind.is_some() {
                option.parent.clone_from(&kind);
            }
            option
        });
        labels.entry(path).or_default().extend(found);
    }
    Ok(labels)
}

async fn viewable<'p, U: Send + Sync + 'static>(
    panel: Option<&'p AnyPanel<U>>,
    user: &U,
    options: &RecordOptions,
) -> laravel::Result<Option<&'p dyn Resource<U>>> {
    let Some(related) = panel
        .zip(options.model())
        .and_then(|(panel, model)| panel.resource_of(model))
    else {
        return Ok(None);
    };
    Ok(related
        .authorization()
        .can_view_any(Some(user))
        .await?
        .then_some(&**related))
}

pub(crate) fn related_models(form: &FormSpec) -> Vec<(&'static str, TypeId)> {
    let items = item_form_fields(form.fields());
    form.fields()
        .chain(items.into_iter().map(|(_, field)| field))
        .flat_map(|field| field.related_models())
        .collect()
}

pub(crate) fn related_resources<'p, U>(
    panel: &'p AnyPanel<U>,
    form: &FormSpec,
) -> Vec<(&'static str, &'p dyn Resource<U>)> {
    related_models(form)
        .into_iter()
        .filter_map(|(field, model)| Some((field, &**panel.resource_of(model)?)))
        .collect()
}
