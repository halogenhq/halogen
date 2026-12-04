use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::inertia::{self, Page, Prop, Props, props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::relation_managers::manager_props;
use crate::form::{FieldAccess, file_urls};
use crate::http::PanelUser;
use crate::http::middleware::note_denial;
use crate::http::precognition::{self, Precognition};
use crate::resource::key_segment;
use crate::schema::{self, Operation, Status};
use crate::table::{FilterValue, TAB};
use crate::widgets::{Location, resource_props};
use crate::{FormRecord, IndexRecords, Notification, Panel, RecordPage, Resource, SavedRecord, TableQuery, Update};

pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = Arc::clone(panel.find(&slug)?);
    let mut related = Vec::new();
    for (column, _) in resource.relationships() {
        if let Some(resource) = panel.related(&user, &*resource, column).await? {
            related.push((column, resource));
        }
    }
    // The list carries the form as the create page shows it, so that visiting that page doesn't
    // send the schema again, and no field that the user may not see.
    let schema = schema::Resource {
        form: resource.form_for(&user).await?.0,
        ..resource.index_schema(&user, &related).await?
    };
    let query_string = request.uri().query().unwrap_or_default();
    let query = TableQuery::parse(query_string).with_defaults(&schema.table, query_string);
    let counted: Vec<String> = schema
        .table
        .tabs
        .iter()
        .filter(|tab| tab.badge_count)
        .map(|tab| tab.name.clone())
        .collect();
    // The fewest records a page offers, as counting reads one page of each tab.
    let per_page = schema.table.pagination_page_options.iter().min().copied();
    let tab_counts = match counted.is_empty() {
        true => inertia::null(),
        false => {
            let (resource, user) = (Arc::clone(&resource), user.clone());
            inertia::defer(async move || tab_counts(&*resource, &user, counted, per_page).await)
        }
    };
    let IndexRecords {
        records,
        can,
        record_urls,
        record_actions,
        bulk_actions,
    } = resource.index(&user, query.clone()).await?;
    let widgets = resource_props(&panel, &user, &*resource, Location::Index(query.clone()), query_string).await?;
    let props = props! {
            resource => schema_prop(&schema)?,
            records => records,
            can => can,
            recordUrls => record_urls,
            recordActions => record_actions,
            bulkActions => bulk_actions,
            query => query,
            tabCounts => tab_counts,
            canCreate => inertia::lazy(async move || resource.can_create(&user).await),
    };
    let props = props.into_iter().chain(widgets).collect::<Props>();
    Ok(inertia::render("Halogen/Resources/Index", props).without_ssr())
}

/// How many records each of `tabs` keeps, by name, which their badges show. A table that doesn't
/// count its records, because it pages without a total, has none.
async fn tab_counts<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    tabs: Vec<String>,
    per_page: Option<u64>,
) -> laravel::Result<BTreeMap<String, u64>> {
    let mut counts = BTreeMap::new();
    for tab in tabs {
        let query = TableQuery {
            per_page,
            filters: BTreeMap::from([(TAB.to_owned(), FilterValue::One(tab.clone()))]),
            ..TableQuery::default()
        };
        let records = resource.index(user, query).await?.records;
        if let Some(total) = records.get("total").and_then(Value::as_u64) {
            counts.insert(tab, total);
        }
    }
    Ok(counts)
}

pub async fn create<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    if !resource.can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    let (schema, access) = form_schema(&**resource, &user).await?;
    let option_labels = default_labels(&panel, &user, &**resource, &schema, &access).await?;
    Ok(inertia::render(
        "Halogen/Resources/Create",
        props! { resource => schema_prop(&schema)?, optionLabels => option_labels },
    )
    .without_ssr())
}

/// The query string of a create: `_another=1` returns to a blank create form, as "Create & create
/// another" asks.
#[laravel::query]
pub struct StoreQuery {
    #[serde(rename = "_another")]
    #[default]
    another: bool,
}

/// Creates a record, or answers a Precognition request, which validates the create's input and
/// writes nothing (D29).
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Query(query): Query<StoreQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let related = panel.related_resources(&**resource);
    let stored = resource
        .store(&user, input, &related, panel.database_transactions)
        .await;
    if Precognition::current().is_some() {
        return precognition::respond(stored);
    }
    respond(&panel, stored, panel.trans("resources.created", &[]), |saved| {
        Redirect::to(match query.another {
            true => panel.url(&format!("/{slug}/create")),
            false => saved_url(&panel, &slug, &saved),
        })
    })
}

/// The View page: the record's infolist, or else its form read-only, under the policy's `view`, or
/// its `update` when the resource declares no `view`, with `EditAction` in its header, and its
/// relation managers, read-only. Each lazy section of the infolist loads its entries as the optional
/// prop `lazyEntries.<key>`.
pub async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let record = resource
        .view_record(&user, &key, &panel.entry_resources(&**resource))
        .await?;
    record_page(&panel, &user, resource, &key, &request, record, Operation::View).await
}

/// The edit page, under the policy's `update`, with `DeleteAction` in its header, and its relation
/// managers.
pub async fn edit<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let record = resource.edit_record(&user, &key).await?;
    record_page(&panel, &user, resource, &key, &request, record, Operation::Edit).await
}

/// The edit or View page of `record`: its form as the user may see it, the record without the
/// fields they may not see, the labels of its relationship selects' records, the URLs of its
/// entries, its header's actions with what each is on the record, and the tabs of its relation
/// managers with their tables (see `relation_managers::manager_props`). A View page that shows an
/// infolist receives the states of its lazy sections' entries as optional props instead of option
/// labels.
async fn record_page<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    request: &Request,
    record: FormRecord,
    operation: Operation,
) -> laravel::Result<Page> {
    let FormRecord {
        mut record,
        entry_urls,
        header_actions,
        action_states,
        can_view,
    } = record;
    let (schema, access) = form_schema(&**resource, user).await?;
    let mut props = Props::new();
    match schema.infolist.as_ref().filter(|_| operation == Operation::View) {
        Some(infolist) => {
            for section in infolist.lazy_sections() {
                let prop = format!("lazyEntries.{section}");
                let (panel, resource, user, key, section) = (
                    panel.clone(),
                    Arc::clone(resource),
                    user.clone(),
                    key.to_owned(),
                    section.to_owned(),
                );
                let entries = inertia::optional(async move || {
                    let related = panel.entry_resources(&*resource);
                    resource.lazy_entries(&user, &key, &section, &related).await
                });
                props = props.with(prop, entries);
            }
        }
        None => {
            hide_fields(&access, &mut record);
            let labels = option_labels(panel, user, &**resource, &schema, &record, operation).await?;
            let file_urls = file_urls(resource.form_fields(), &record, can_view).await?;
            props = props.with("optionLabels", labels).with("fileUrls", file_urls);
        }
    }
    let (component, page) = match operation {
        Operation::View => ("Halogen/Resources/View", RecordPage::View),
        _ => ("Halogen/Resources/Edit", RecordPage::Edit),
    };
    let query_string = request.uri().query().unwrap_or_default();
    let (tabs, managers) = manager_props(panel, user, resource, key, query_string, page).await?;
    let widgets = resource_props(panel, user, &**resource, Location::Record(key.to_owned()), query_string).await?;
    let props = props
        .with("resource", schema_prop(&schema)?)
        .with("record", record)
        .with("entryUrls", entry_urls)
        .with("headerActions", header_actions)
        .with("actionStates", action_states)
        .with("canView", can_view)
        .with("relationManagers", tabs);
    Ok(inertia::render(
        component,
        props.into_iter().chain(managers).chain(widgets).collect::<Props>(),
    )
    .without_ssr())
}

/// The resource's schema, with its form and its table's actions as `user` may see them, and what
/// they may do with its fields.
pub(super) async fn form_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    let (form, access) = resource.form_for(user).await?;
    let actions = resource.table_actions_for(user).await?;
    let mut schema = schema::Resource {
        form,
        ..resource.schema()
    };
    schema.table.record_actions = actions.record_actions;
    schema.table.toolbar_actions = actions.toolbar_actions;
    Ok((schema, access))
}

/// Leaves the values of the fields that the user may not see out of `record`.
pub(super) fn hide_fields(access: &FieldAccess, record: &mut Value) {
    if let Value::Object(record) = record {
        access.hide_in(record);
    }
}

/// The resource's schema as a prop that the browser keeps. Its key changes with its content, so a
/// visit from a page that shows the same schema, such as from the list to the create page, doesn't
/// send it again, and a changed schema, such as a filter's new options, is always sent.
fn schema_prop(schema: &schema::Resource) -> laravel::Result<Prop> {
    let json = serde_json::to_value(schema)?;
    let mut hasher = DefaultHasher::new();
    json.to_string().hash(&mut hasher);
    let key = format!("halogen.schema.{}.{:016x}", schema.slug, hasher.finish());
    Ok(inertia::lazy(async move || json).once_as(key))
}

/// The labels of the related records that the record's relationship selects have chosen, keyed by
/// field, so that `operation`'s page shows them before any search: a `#[belongs_to_many]` field's
/// as a list of options. A field the page hides or leaves out, or whose related records the user may
/// not see, has none.
pub(super) async fn option_labels<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    for (field, _) in resource.relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(field) else {
            continue;
        };
        let hidden = schema.form.components.iter().any(|component| {
            component.props.get("name").and_then(Value::as_str) == Some(field)
                && component
                    .props
                    .get("hiddenOn")
                    .and_then(Value::as_array)
                    .is_some_and(|pages| pages.iter().any(|page| page == operation.as_str()))
        });
        if hidden {
            continue;
        }
        let Some(related) = panel.related(user, resource, field).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        if let Value::Array(keys) = value {
            let mut options = Vec::new();
            for key in keys {
                if let Some(option) = resource.relationship_option(user, field, related, key).await? {
                    options.push(serde_json::to_value(option)?);
                }
            }
            if !options.is_empty() {
                labels.insert(field.to_owned(), Value::Array(options));
            }
        } else if let Some(option) = resource.relationship_option(user, field, related, value).await? {
            labels.insert(field.to_owned(), Value::String(option.label));
        }
    }
    Ok(labels)
}

/// The labels of the related records that the user's create page starts its relationship selects
/// with, which their `default_for` chooses (see [`option_labels`]).
pub(super) async fn default_labels<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    access: &FieldAccess,
) -> laravel::Result<Map<String, Value>> {
    let defaults = Value::Object(access.defaults());
    option_labels(panel, user, resource, schema, &defaults, Operation::Create).await
}

/// Updates a record, or answers a Precognition request, which validates the update's input and
/// writes nothing (D29).
pub async fn update<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    Json(mut input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let related = panel.related_resources(&**resource);
    if Precognition::current().is_some() {
        // Validating isn't saving, so a save since the page opened is no conflict yet.
        input.remove("version");
        let updated = resource
            .update(&user, &key, input, &related, panel.database_transactions)
            .await;
        return precognition::respond(updated);
    }
    let updated = resource
        .update(&user, &key, input, &related, panel.database_transactions)
        .await;
    // A conflict goes back to the edit page, never as a 409 or a 423: Inertia reads a 409 as a
    // version or location change, and any other status that isn't a page opens its error modal.
    let saved = match updated {
        Ok(Update::Saved(saved)) => Ok(saved),
        Ok(Update::Conflict(mut conflict)) => {
            resource.form_for(&user).await?.1.hide_in(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
            return Ok(Redirect::back().into_response());
        }
        Err(error) => Err(error),
    };
    respond(&panel, saved, panel.trans("resources.saved", &[]), |saved| {
        Redirect::to(saved_url(&panel, &slug, &saved))
    })
}

/// Where a saved record's page goes, as Filament's create and edit pages do: to the record's edit
/// page, at its key as saved, or to its View page when the user may no longer edit it but may view
/// it, or else to the list.
fn saved_url<U: PanelUser>(panel: &Panel<U>, slug: &str, saved: &SavedRecord) -> String {
    let key = key_segment(&saved.key);
    if saved.can.contains(&"update") {
        panel.url(&format!("/{slug}/{key}/edit"))
    } else if saved.can.contains(&"view") {
        panel.url(&format!("/{slug}/{key}"))
    } else {
        panel.url(&format!("/{slug}"))
    }
}

/// A write redirects to the URL that `to` gives its result, with `message` as a toast. A write that
/// fails goes back to the previous page with an error toast rather than replacing it with an error
/// page, so that its form keeps what the user typed: a write that the policy denies, or that a
/// resource hook halts with a client error such as `laravel::abort_with(409, "..")`, with the error's
/// message; a missing record, or a server error, which is reported, with Halogen's message or the
/// panel's wording of the status from [`error_notification`](Panel::error_notification). A panel
/// [`without_error_notifications`](Panel::without_error_notifications) renders the error page
/// instead. Invalid input stays a `422` with the fields' errors.
pub(super) fn respond<U: PanelUser, T>(
    panel: &Panel<U>,
    result: laravel::Result<T>,
    message: String,
    to: impl FnOnce(T) -> Redirect,
) -> laravel::Result<Response> {
    let error = match result {
        Ok(value) => {
            Notification::new(message).status(Status::Success).send()?;
            return Ok(to(value).into_response());
        }
        Err(error) if error.status() == StatusCode::UNPROCESSABLE_ENTITY => return Err(error),
        Err(error) => error,
    };
    let status = error.status();
    let notifications = &panel.error_notifications;
    let toast = match status {
        StatusCode::NOT_FOUND => notifications.toast(status, || panel.trans("resources.missing", &[])),
        status if status.is_server_error() => notifications.toast(status, || panel.trans("resources.failed", &[])),
        _ => notifications.message(error.to_string()),
    };
    let Some(toast) = toast else {
        return Err(error);
    };
    if status.is_server_error() {
        laravel::report(error);
    }
    if status == StatusCode::FORBIDDEN {
        note_denial();
    }
    toast.send()?;
    Ok(Redirect::back().into_response())
}
