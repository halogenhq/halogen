use std::any::Any;
use std::sync::Arc;

use laravel::inertia;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value};

use super::resources::{hide_fields, option_labels, respond_with};
use crate::form::{Field, FieldAccess, OptionFormGrant, download_urls, file_urls, located, search_results};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{FormRecord, RecordOptions, SavedRecord, Update};
use crate::schema::{Operation, OptionForm, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, Resource};
use crate::{PanelId, PanelUser};

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum FieldOptions {
    List(Vec<SelectOption>),
    Page(Paginator<SelectOption>),
}

// Only for a user who may `view_any` the related model's records, whose query scope the options keep to.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    options(&panel, &user, &resource, &field, &request).await
}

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
    let access = resource.schema().form_access(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let item = if field.contains('.') {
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
    } else {
        None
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

// The user must see the select, be allowed to change it, and `view_any` and `create` the related records, or it is a
// `403`.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
) -> laravel::Result<Json<OptionForm>> {
    let related = option_form(&panel, &user, &slug, &field, |grant| grant.create).await?;
    let form = match create_form(&panel, &user, &slug, &field).await? {
        Some(form) => related.schema().create_option_form_for(&user, &*form).await?.0,
        None => {
            let access = related.schema().create_form_access(&user, Map::new()).await?;
            related.schema().form_schema_for(&access)
        }
    };
    let schema = related.schema().declared();
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.create.title", &[("label", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        icon_nodes: icon_nodes::of(&form),
        form,
        ..OptionForm::default()
    }))
}

// Through the related model's resource, under its policy, with its validation, hooks and events.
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
        Some(form) => writes.store_with_form(&user, &*form, input, &resources).await,
        None => writes.store(&user, input, &resources).await,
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

// The user must see the select, be allowed to change it, and `view_any` and `update` the related record.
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
        None => {
            let access = related.schema().form_access(&user).await?;
            (related.schema().form_schema_for(&access), FieldAccess::clone(&access))
        }
    };
    hide_fields(&access, &mut record);
    let schema = related.schema().declared();
    let labels = option_labels(&panel, &user, related, &record, Operation::Edit).await?;
    let fields = related.schema().form_fields();
    let file_urls = file_urls(fields.iter().copied(), &record, can_view).await?;
    let download_urls = download_urls(fields, &record, can_view).await?;
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.edit.title", &[("title", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        icon_nodes: icon_nodes::of(&form),
        form,
        record: Some(Some(record)),
        record_key: Some(key),
        option_labels: serde_json::from_value(Value::Object(labels))?,
        file_urls,
        download_urls,
    }))
}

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
        .update(&user, &key, input, &panel.related_resources(related))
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

async fn option_form<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    granted: impl Fn(OptionFormGrant) -> bool,
) -> laravel::Result<&'p dyn Resource<U>> {
    let resource = panel.resource_at(user, slug).await?;
    let access = resource.schema().form_access(user).await?;
    if !granted(access.option_form(field)) {
        return Err(laravel::abort(403));
    }
    panel
        .related(user, &*resource, field)
        .await?
        .ok_or_else(|| laravel::abort(403))
}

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

async fn route_key<U: PanelUser>(related: &dyn Resource<U>, user: &U, key: &str) -> laravel::Result<String> {
    related
        .identity()
        .route_key_of(user, key)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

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

fn flash_option(option: SelectOption) {
    // Flashing fails only without Inertia's middleware, which every panel route has.
    let _ = inertia::flash("option", option);
}

pub(crate) fn search(request: &Request) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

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
