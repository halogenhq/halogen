use std::sync::Arc;

use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Str;
use serde_json::{Map, Value};

use super::resources::respond_with;
use crate::form::options::{FieldOptions, OptionsQuery, form_option_labels, icon_options, operation_of};
use crate::form::{
    Field, FormSpec, SelectModals, download_urls, field_of_page, file_details, file_urls, located, search_results,
    value_labels,
};
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{
    PageForm, RecordOptions, SavedRecord, Update, Write, WriteKind, default_labels, option_labels, starting_values,
};
use crate::schema::{Operation, OptionForm, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, Resource};
use crate::{PanelId, PanelUser};

// Only for a user who may `view_any` the related model's records, whose query scope the options keep to.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    options(&panel, &user, &*resource, &field, &request).await
}

pub(crate) async fn options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    field: &str,
    request: &Request,
) -> laravel::Result<Json<FieldOptions>> {
    let query = OptionsQuery::of(request);
    let offered = async |related: &dyn Resource<U>, options: &RecordOptions| {
        let mut options = options.clone();
        options.set_search(query.search.as_deref());
        options.set_except(query.record.as_deref());
        if let Some(page) = query.page {
            options.set_page(page);
        }
        let found = related.reads().record_options(user, &options).await?;
        Ok::<_, laravel::Error>(Json(match query.page {
            Some(_) => FieldOptions::Page(found),
            None => FieldOptions::List(found.into_items()),
        }))
    };
    let access = resource.schema().field_access(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let fields = resource.schema().form_fields();
    let operation = query.operation();
    let offers = |candidate: &&Field| candidate.loads_options() || candidate.related_value().is_some();
    let asked = field_of_page(fields.iter().copied().filter(offers), field, operation);
    if let Some(morph) = asked.and_then(Field::morph) {
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        let Some(options) = morph.of(Some(&query.parent)) else {
            return Ok(Json(FieldOptions::List(Vec::new())));
        };
        let related = options.model().and_then(|model| panel.resource_of(model));
        let Some(related) = related else {
            return Err(laravel::abort(403));
        };
        panel.authorize_offered(user, &**related).await?;
        return offered(&**related, options).await;
    }
    let item = if field.contains('.') {
        let (item, locked) = located(fields.iter().copied(), &access, field, operation, &Field::loads_options)
            .ok_or_else(|| laravel::abort(404))?;
        if locked {
            return Err(laravel::abort(403));
        }
        // A polymorphic relation offers the records of the type that the item holds, which the search sends as `parent`.
        let options = item.record_options_of(&query.parent);
        if item.morph().is_some() && options.is_none() {
            return Ok(Json(FieldOptions::List(Vec::new())));
        }
        if let Some(options) = options {
            let related = options.model().and_then(|model| panel.resource_of(model));
            let Some(related) = related else {
                return Err(laravel::abort(403));
            };
            panel.authorize_offered(user, &**related).await?;
            return offered(&**related, options).await;
        }
        Some(item)
    } else {
        None
    };
    if let Some(options) = asked.and_then(Field::relationship) {
        // A read-only select shows its choice from the page's option labels and never searches.
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(Some(user), resource, field).await? else {
            return Err(laravel::abort(403));
        };
        panel.authorize_offered(user, related).await?;
        return offered(related, options).await;
    }
    if !resource.authorization().can_view_any(Some(user)).await? && !resource.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    let searched = item.or(asked);
    let icons = searched.and_then(Field::icons);
    let found = match searched {
        Some(searched) if !query.values.is_empty() => value_labels(searched, query.values.clone()).await?,
        Some(searched) => search_results(searched, query.search.as_deref().unwrap_or_default()).await?,
        None => None,
    };
    if let Some(only) = icons {
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        return Ok(Json(FieldOptions::Icons(icon_options(panel, only, &query))));
    }
    if let Some(found) = found {
        if access.is_read_only(field) {
            return Err(laravel::abort(403));
        }
        return Ok(Json(FieldOptions::List(found)));
    }
    // A related value's options are the record's, so a read-only list shows them too.
    if let Some(options) = resource
        .reads()
        .related_options(user, field, query.record.as_deref())
        .await?
    {
        return Ok(Json(FieldOptions::Record(options)));
    }
    match searched.and_then(Field::options_from) {
        Some(options) => Ok(Json(FieldOptions::List(options.options(query.parent).await?))),
        None => Err(laravel::abort(404)),
    }
}

// The user must see the select, be allowed to change it, and `view_any` and `create` the related records, or it is a
// `403`.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    Query(of): Query<OfType>,
) -> laravel::Result<Json<OptionForm>> {
    let related = option_form(&panel, &user, &slug, &field, &of, |modals| modals.create_option_form).await?;
    let (form, option_labels) = match create_form(&panel, &user, &slug, &field, &of).await? {
        Some(form) => {
            let (shown, access) = related.schema().create_option_form_for(&user, &form).await?;
            let start = starting_values(form.fields(), Operation::Create, &access);
            let labels = form_option_labels(Some(&panel), &user, &form, &start, Operation::Create).await?;
            (shown, labels)
        }
        None => {
            let access = related.schema().create_form_access(&user, Map::new()).await?;
            let labels = default_labels(&panel, &user, related, &access).await?;
            let labels = serde_json::from_value(Value::Object(labels))?;
            (related.schema().form_schema_for(&access), labels)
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
        option_labels,
        ..OptionForm::default()
    }))
}

// Through the related model's resource, under its policy, with its validation, hooks and events.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    Query(of): Query<OfType>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let related = option_form(&panel, &user, &slug, &field, &of, |modals| modals.create_option_form).await?;
    let writes = related.writes().ok_or_else(|| laravel::abort(404))?;
    let resources = panel.related_resources(related);
    let write = Write::sent(WriteKind::Form, input, Precognition::current());
    let saved = match create_form(&panel, &user, &slug, &field, &of).await? {
        Some(form) => writes.store_with_form(&user, &form, write, &resources).await,
        None => writes.store(&user, write, &resources).await,
    };
    let option = match saved {
        Ok(saved) => Ok(saved_option(&panel, &user, (&slug, &field, &of), related, saved).await?),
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
    Query(of): Query<OfType>,
) -> laravel::Result<Json<OptionForm>> {
    let related = option_form(&panel, &user, &slug, &field, &of, |modals| modals.edit_option_form).await?;
    let key = route_key(related, &user, &key).await?;
    let mut seen = related.reads().edit_record(&user, &key).await?;
    let record = seen.take_values();
    let can_view = seen.can_view();
    let form = match seen.form() {
        Some(PageForm::OfRecord(form)) => form.clone(),
        Some(PageForm::Seen(access)) => related.schema().form_schema_for(access),
        None => return Err(laravel::abort(404)),
    };
    let schema = related.schema().declared();
    let labels = option_labels(&panel, Some(&user), related, &record, Operation::Edit).await?;
    let fields = related.schema().form_fields();
    let file_urls = file_urls(fields.iter().copied(), &record, can_view).await?;
    let download_urls = download_urls(fields.iter().copied(), &record, can_view).await?;
    let file_details = file_details(fields, &record, can_view).await?;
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
        file_details,
    }))
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, key))): Params<Segments<(String, String, String)>>,
    Query(of): Query<OfType>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let related = option_form(&panel, &user, &slug, &field, &of, |modals| modals.edit_option_form).await?;
    let key = route_key(related, &user, &key).await?;
    let updated = related
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(
            &user,
            &key,
            Write::sent(WriteKind::Form, input, Precognition::current()),
            &panel.related_resources(related),
        )
        .await;
    let option = match updated {
        Ok(Update::Saved(saved)) => Ok(saved_option(&panel, &user, (&slug, &field, &of), related, saved).await?),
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

/// What the URLs of a select's modals send: the type of a polymorphic relation's record select, and the record that the
/// form edits.
#[laravel::query]
pub(crate) struct OfType {
    parent: Option<String>,
    record: Option<String>,
}

impl OfType {
    fn kind(&self) -> &str {
        self.parent.as_deref().unwrap_or_default()
    }

    fn operation(&self) -> Operation {
        operation_of(self.record.as_deref())
    }
}

async fn option_form<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    of: &OfType,
    granted: impl Fn(SelectModals) -> bool,
) -> laravel::Result<&'p dyn Resource<U>> {
    let resource = panel.resource_at(user, slug).await?;
    let access = resource.schema().field_access(user).await?;
    if let Some(options) = morph_type(&*resource, field, of.kind(), of.operation()) {
        if !granted(access.type_modals(field, of.kind()).declared_by(&options)) {
            return Err(laravel::abort(403));
        }
        return options
            .model()
            .and_then(|model| panel.resource_of(model))
            .map(|related| &**related)
            .ok_or_else(|| laravel::abort(403));
    }
    relationship(&*resource, field, of.operation())
        .filter(|options| granted(access.select_modals(field).declared_by(options)))
        .ok_or_else(|| laravel::abort(403))?;
    panel
        .related(Some(user), &*resource, field)
        .await?
        .ok_or_else(|| laravel::abort(403))
}

/// The options of the type `kind`, for the record select `field` of a polymorphic relation on `operation`'s page: `None`
/// for any other field and for a type that the relation doesn't offer, which no modal of the field's opens.
pub(crate) fn morph_type<U>(
    resource: &dyn Resource<U>,
    field: &str,
    kind: &str,
    operation: Operation,
) -> Option<RecordOptions> {
    let fields = resource.schema().form_fields().into_iter();
    field_of_page(fields.filter(|candidate| candidate.morph().is_some()), field, operation)?
        .morph()?
        .of(Some(&Value::String(kind.to_owned())))
        .cloned()
}

async fn create_form<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    of: &OfType,
) -> laravel::Result<Option<Arc<FormSpec>>> {
    let resource = panel.resource_at(user, slug).await?;
    Ok(relationship(&*resource, field, of.operation()).and_then(RecordOptions::create_form))
}

/// The records that the relationship field `field` on `operation`'s page offers.
pub(crate) fn relationship<'a, U>(
    resource: &'a dyn Resource<U>,
    field: &str,
    operation: Operation,
) -> Option<&'a RecordOptions> {
    let fields = resource.schema().form_fields().into_iter();
    field_of_page(
        fields.filter(|candidate| candidate.relationship().is_some()),
        field,
        operation,
    )?
    .relationship()
}

async fn route_key<U: PanelUser>(related: &dyn Resource<U>, user: &U, key: &str) -> laravel::Result<String> {
    related
        .reads()
        .route_key_of(user, key)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

// A type of a polymorphic relation labels its records as its own search does.
async fn saved_option<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    (slug, field, of): (&str, &str, &OfType),
    related: &dyn Resource<U>,
    saved: SavedRecord,
) -> laravel::Result<SelectOption> {
    let resource = panel.resource_at(user, slug).await?;
    let keys = [saved.model_key];
    let options = morph_type(&*resource, field, of.kind(), of.operation())
        .or_else(|| relationship(&*resource, field, of.operation()).cloned());
    let options = match options {
        Some(options) => related.reads().record_options_for(Some(user), &options, &keys).await?,
        None => Vec::new(),
    };
    let option = options.into_iter().next().flatten();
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
