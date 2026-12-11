use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Str;
use serde_json::{Map, Value};

use super::resources::{hide_fields, option_labels, respond_with};
use crate::PanelId;
use crate::form::{OptionFormGrant, file_urls, located};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{FormRecord, SavedRecord, Update};
use crate::schema::{self, Operation, OptionForm, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, Resource};

/// The options of a select that loads them: `GET {panel}/{resource}/fields/{field}/options` answers
/// `[{ "value", "label" }]`.
///
/// - A relationship select's are the records that its search finds, as the user types:
///   `?search=ann`, narrowed by its `modify_query`. The user must be allowed to `view_any` the related
///   model by its resource in the panel, whose query scope the options keep to. On an edit page,
///   `?record=37` names the record being edited, which a select that ignores it leaves out.
/// - A select whose options depend on other fields' (see
///   [`Select::options_using`](crate::form::Select::options_using)) gets them for those fields' values:
///   `?parent=3` for one, or `?parent[]=3&parent[]=en` for several, in order. The user must be allowed
///   to `view_any` or `create` the resource's records.
/// - A select in a list's items is at its path in the form, as `sections.story.post_id` for a
///   builder's story blocks or `speakers.track` for a repeater's items. A relationship select's
///   options come from the resource of its related model in the panel, which must allow the user to
///   `view_any`, and a dependent select's from its own item's values, which the page sends as
///   `parent`.
///
/// A field hidden from the user (`visible_to`), or a relationship select they may not change
/// (`editable_by`), is a `403`, as is any select of an item that the user may not change. Any other
/// field is a `404`.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = panel.find(&slug)?;
    let query = |name: &str| {
        form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let (_, access) = resource.schema().form_for(&user).await?;
    if access.is_hidden(&field) {
        return Err(laravel::abort(403));
    }
    if field.contains('.') {
        let fields = resource.schema().form_fields();
        let (item, locked) = located(fields, &access, &field).ok_or_else(|| laravel::abort(404))?;
        if item.relationship().is_none() && item.options_from().is_none() {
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
            if !related.authorization().can_view_any(Some(&user)).await? {
                return Err(laravel::abort(403));
            }
            let mut options = options.clone();
            options.set_search(query("search").as_deref());
            options.set_except(query("record").as_deref());
            return Ok(Json(related.reads().record_options(&user, &options).await?));
        }
    }
    if resource
        .identity()
        .relationships()
        .iter()
        .any(|(name, _)| *name == field)
    {
        // A read-only select shows its choice from the page's option labels and never searches.
        if access.is_read_only(&field) {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(&user, &**resource, &field).await? else {
            return Err(laravel::abort(403));
        };
        let options = resource
            .reads()
            .relationship_options(
                &user,
                &field,
                related,
                query("search").as_deref(),
                query("record").as_deref(),
            )
            .await?;
        return Ok(Json(options));
    }
    if !resource.authorization().can_view_any(Some(&user)).await? && !resource.authorization().can_create(&user).await?
    {
        return Err(laravel::abort(403));
    }
    match resource.reads().dependent_options(&field, parent(&request)).await? {
        Some(options) => Ok(Json(options)),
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
    let (form, _) = related.schema().create_form_for(&user, Map::new()).await?;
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
    let saved = related
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(
            &user,
            input,
            &panel.related_resources(related),
            panel.database_transactions,
        )
        .await;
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
            panel.database_transactions,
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
    let resource = panel.find(slug)?;
    let (_, access) = resource.schema().form_for(user).await?;
    if !granted(access.option_form(field)) {
        return Err(laravel::abort(403));
    }
    panel
        .related(user, &**resource, field)
        .await?
        .ok_or_else(|| laravel::abort(403))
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
    let resource = panel.find(slug)?;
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
