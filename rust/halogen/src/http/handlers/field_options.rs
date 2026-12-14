use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value};

use super::resources::{hide_fields, option_labels, respond_with};
use crate::PanelId;
use crate::form::{
    Field, FieldAccess, Form, OptionFormGrant, file_urls, item_fields, item_form_fields, item_search_result_labels,
    located, search_result_labels, search_results,
};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{FormRecord, RecordOptions, SavedRecord, Update};
use crate::schema::props::{OptionLabel, OptionLabels};
use crate::schema::{self, Operation, OptionForm, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, Resource};

/// What a select's options endpoint answers: its options, or with `?page=`, a relationship select's
/// page of them with their total, as laravel-rust's paginator serializes it.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum FieldOptions {
    /// The options, `[{ "value", "label" }]`.
    List(Vec<SelectOption>),
    /// A page of a relationship select's options.
    Page(Paginator<SelectOption>),
}

/// The options of a select that loads them: `GET {panel}/{resource}/fields/{field}/options` answers
/// `[{ "value", "label" }]`.
///
/// - A relationship select's are the records that its search finds, as the user types:
///   `?search=ann`, narrowed by its `modify_query`. The user must be allowed to `view_any` the related
///   model by its resource in the panel, whose query scope the options keep to. On an edit page,
///   `?record=37` names the record being edited, which a select that ignores it leaves out. With
///   `?page=2`, it answers that page of the records, at most the select's `options_limit` of them,
///   as laravel-rust's paginator, whose `total` counts every record that the search finds.
/// - A select whose options depend on other fields' (see
///   [`Select::options_with`](crate::form::Select::options_with)) gets them for those fields' values:
///   `?parent=3` for one, or `?parent[]=3&parent[]=en` for several, in order. The user must be allowed
///   to `view_any` or `create` the resource's records.
/// - A select whose options the server finds as the user types (see
///   [`Select::search_results_with`](crate::form::Select::search_results_with)) gets those of
///   `?search=`, under the same rule.
/// - A select in a list's items is at its path in the form, as `sections.story.post_id` for a
///   builder's story blocks or `speakers.track` for a repeater's items. A relationship select's
///   options come from the resource of its related model in the panel, which must allow the user to
///   `view_any`, and a dependent select's from its own item's values, which the page sends as
///   `parent`.
///
/// A field hidden from the user (`visible_for`), or a relationship or search-results select they may
/// not change (`editable_for`), is a `403`, as is any select of an item that the user may not change. Any other
/// field is a `404`.
///
/// A nested resource's selects answer under its parent record, as
/// `GET {panel}/{parent}/{parent_key}/{resource}/fields/{field}/options`, which
/// [`relation_pages::options`](super::relation_pages::options) hands to [`options`].
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    options(&panel, &user, &resource, &field, &request).await
}

/// The options of `resource`'s select `field` for `user`, as [`index`] describes them.
pub(crate) async fn options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    field: &str,
    request: &Request,
) -> laravel::Result<Json<FieldOptions>> {
    let query = |name: &str| {
        form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    // A page that isn't a number is the first.
    let page = query("page").map(|page| page.parse().unwrap_or(1));
    let offered = async |related: &dyn Resource<U>, options: &RecordOptions| {
        let mut options = options.clone();
        options.set_search(query("search").as_deref());
        options.set_except(query("record").as_deref());
        if let Some(page) = page {
            options.set_page(page);
        }
        let found = related.reads().record_options(user, &options).await?;
        Ok::<_, laravel::Error>(Json(match page {
            Some(_) => FieldOptions::Page(found),
            None => FieldOptions::List(found.into_items()),
        }))
    };
    let (_, access) = resource.schema().form_for(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let item = match field.contains('.') {
        true => {
            let fields = resource.schema().form_fields();
            let (item, locked) = located(fields, &access, field).ok_or_else(|| laravel::abort(404))?;
            if item.relationship().is_none() && item.options_from().is_none() && item.search_options().is_none() {
                return Err(laravel::abort(404));
            }
            if locked {
                return Err(laravel::abort(403));
            }
            if let Some(options) = item.relationship() {
                let related = options.model().and_then(|model| panel.resource_of(model));
                let Some(related) = related else {
                    return Err(laravel::abort(403));
                };
                if !related.authorization().can_view_any(Some(user)).await? {
                    return Err(laravel::abort(403));
                }
                return offered(&**related, options).await;
            }
            Some(item)
        }
        false => None,
    };
    if resource
        .identity()
        .relationships()
        .iter()
        .any(|(name, _)| *name == field)
    {
        // A read-only select shows its choice from the page's option labels and never searches.
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(user, &**resource, field).await? else {
            return Err(laravel::abort(403));
        };
        let fields = resource.schema().form_fields();
        let Some(options) = fields
            .into_iter()
            .filter(|candidate| candidate.name() == field)
            .find_map(Field::relationship)
        else {
            return Ok(Json(FieldOptions::List(Vec::new())));
        };
        return offered(related, options).await;
    }
    if !resource.authorization().can_view_any(Some(user)).await? && !resource.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    let searched = item.or_else(|| {
        let fields = resource.schema().form_fields();
        fields.into_iter().find(|candidate| candidate.name() == field)
    });
    if let Some(searched) = searched
        && let Some(found) = search_results(searched, &query("search").unwrap_or_default()).await?
    {
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        return Ok(Json(FieldOptions::List(found)));
    }
    match resource.reads().dependent_options(field, parent(request)).await? {
        Some(options) => Ok(Json(FieldOptions::List(options))),
        None => Err(laravel::abort(404)),
    }
}

/// The modal of a relationship select's create option form: `GET {panel}/{resource}/fields/{field}/option-form`
/// answers the create form of the related model's resource as the user may see it (see
/// [`Select::create_option_form`](crate::form::Select::create_option_form)). The user must see the
/// select and be allowed to change it, and the related resource's policy must allow them to
/// `view_any` and `create`, or it is a `403`.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
) -> laravel::Result<Json<OptionForm>> {
    let related = option_form(&panel, &user, &slug, &field, |grant| grant.create).await?;
    let (form, _) = match create_form(&panel, &user, &slug, &field).await? {
        Some(form) => related.schema().create_option_form_for(&user, &*form).await?,
        None => related.schema().create_form_for(&user, Map::new()).await?,
    };
    let schema = related.schema().declared();
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.create.title", &[("label", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        form,
        ..OptionForm::default()
    }))
}

/// Saves the create option form: `POST {panel}/{resource}/fields/{field}/option-form` creates the
/// record through the related model's resource, under its policy, with its validation, hooks and
/// events, as its own create page would, and goes back with the record's option, labelled as the
/// select labels its options, flashed as `option` for the select to choose.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let related = option_form(&panel, &user, &slug, &field, |grant| grant.create).await?;
    let writes = related.writes().ok_or_else(|| laravel::abort(404))?;
    let resources = panel.related_resources(related);
    let saved = match create_form(&panel, &user, &slug, &field).await? {
        Some(form) => {
            writes
                .store_with_form(&user, &*form, input, &resources, panel.writes.database_transactions)
                .await
        }
        None => {
            writes
                .store(&user, input, &resources, panel.writes.database_transactions)
                .await
        }
    };
    let option = match saved {
        Ok(saved) => Ok(saved_option(&panel, &user, &slug, &field, related, saved).await?),
        Err(error) => Err(error),
    };
    respond_with(
        &panel,
        option,
        |_| None,
        |option| {
            flash_option(option);
            Redirect::back()
        },
    )
}

/// The modal of a relationship select's edit option form: `GET {panel}/{resource}/fields/{field}/option-form/{key}`
/// answers the edit form of the related model's resource for its record whose key is `key`, as the
/// select holds it, as the user may see it, with the record without the fields hidden from them, the
/// labels of its relationship fields' choices, its files' URLs and its route key, which its file
/// fields upload for (see [`Select::edit_option_form`](crate::form::Select::edit_option_form)). The
/// user must see the select and be allowed to change it, and the related resource's policy must
/// allow them to `view_any` and to `update` the record.
pub(crate) async fn edit<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, key))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Json<OptionForm>> {
    let related = option_form(&panel, &user, &slug, &field, |grant| grant.edit).await?;
    let key = route_key(related, &user, &key).await?;
    let FormRecord {
        mut record,
        can_view,
        locked_form,
        ..
    } = related.reads().edit_record(&user, &key).await?;
    let (form, access) = match locked_form {
        Some(locked) => locked,
        None => related.schema().form_for(&user).await?,
    };
    hide_fields(&access, &mut record);
    let schema = schema::Resource {
        form,
        ..related.schema().declared()
    };
    let labels = option_labels(&panel, &user, related, &schema, &record, Operation::Edit).await?;
    let urls = file_urls(related.schema().form_fields(), &record, can_view).await?;
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.edit.title", &[("title", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        form: schema.form,
        record: Some(Some(record)),
        record_key: Some(key),
        option_labels: serde_json::from_value(Value::Object(labels))?,
        file_urls: serde_json::from_value(Value::Object(urls))?,
    }))
}

/// Saves the edit option form: `PATCH {panel}/{resource}/fields/{field}/option-form/{key}` updates the
/// record whose key is `key`, as the select holds it, through the related model's resource, as its
/// own edit page would, and goes back with the record's option flashed as `option`, which the select
/// relabels.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, key))): Params<Segments<(String, String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let related = option_form(&panel, &user, &slug, &field, |grant| grant.edit).await?;
    let key = route_key(related, &user, &key).await?;
    let updated = related
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(
            &user,
            &key,
            input,
            &panel.related_resources(related),
            panel.writes.database_transactions,
        )
        .await;
    let option = match updated {
        Ok(Update::Saved(saved)) => Ok(saved_option(&panel, &user, &slug, &field, related, saved).await?),
        // The modal holds no version, so no save overtakes it.
        Ok(Update::Conflict(_)) => Err(laravel::abort(409)),
        Err(error) => Err(error),
    };
    respond_with(
        &panel,
        option,
        |_| None,
        |option| {
            flash_option(option);
            Redirect::back()
        },
    )
}

/// The related model's resource of the relationship select `field` of the resource `slug`, when the
/// user's [`OptionFormGrant`] for it holds `granted`, and otherwise a `403`.
async fn option_form<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    granted: impl Fn(OptionFormGrant) -> bool,
) -> laravel::Result<&'p dyn Resource<U>> {
    let resource = panel.resource_at(user, slug).await?;
    let (_, access) = resource.schema().form_for(user).await?;
    if !granted(access.option_form(field)) {
        return Err(laravel::abort(403));
    }
    panel
        .related(user, &*resource, field)
        .await?
        .ok_or_else(|| laravel::abort(403))
}

/// The form that the relationship select `field` of the resource `slug` creates its related record
/// through, in place of the related resource's own, when it sets one (see
/// [`Select::create_option_form_with`](crate::form::Select::create_option_form_with)).
async fn create_form<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
) -> laravel::Result<Option<Arc<dyn Any + Send + Sync>>> {
    let resource = panel.resource_at(user, slug).await?;
    Ok(resource
        .schema()
        .form_fields()
        .into_iter()
        .filter(|candidate| candidate.name() == field)
        .find_map(Field::relationship)
        .and_then(RecordOptions::create_form))
}

/// The route key of the related record whose key is `key`, as a select holds it, which the related
/// resource finds its records by. A key that no record of the user's scope has is a `404`.
async fn route_key<U: PanelUser>(related: &dyn Resource<U>, user: &U, key: &str) -> laravel::Result<String> {
    related
        .identity()
        .route_key_of(user, key)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// The option of the record that an option form saved, labelled as the select `field` labels its
/// options, or by the record's title when the select's `modify_query` leaves it out.
async fn saved_option<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    related: &dyn Resource<U>,
    saved: SavedRecord,
) -> laravel::Result<SelectOption> {
    let resource = panel.resource_at(user, slug).await?;
    let keys = [saved.model_key];
    let option = resource
        .reads()
        .relationship_options_for(user, field, related, &keys)
        .await?
        .pop()
        .flatten();
    let [key] = keys;
    Ok(option.unwrap_or_else(|| {
        let value = crate::table::option_text(&key).unwrap_or_default();
        let label = saved.title.unwrap_or_else(|| value.clone());
        SelectOption::new(value, label)
    }))
}

/// Flashes the option that an option form saved, which the select chooses or relabels.
fn flash_option(option: SelectOption) {
    // Flashing fails only without Inertia's middleware, which every panel route has.
    let _ = inertia::flash("option", option);
}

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

/// The search of a select's options in a request's query string, `?search=ann`, when it has one.
pub(crate) fn search(request: &Request) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// The value of a dependent select's parent in a request's query string, `?parent=3`, or the values
/// of its parents, in their order, `?parent[]=3&parent[]=en`, as the renderer sends them. A parent
/// without one is `null`.
pub(crate) fn parent(request: &Request) -> Value {
    let mut one = Value::Null;
    let mut several = Vec::new();
    for (key, value) in form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes()) {
        let value = value.trim();
        match &*key {
            "parent" if !value.is_empty() => one = Value::String(value.to_owned()),
            "parent[]" => several.push(Value::String(value.to_owned())),
            _ => {}
        }
    }
    if several.is_empty() { one } else { Value::Array(several) }
}
