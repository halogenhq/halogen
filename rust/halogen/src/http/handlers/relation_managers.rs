// Each request binds the manager as the page that offers what it runs does, so that every one checks the owner's scope,
// and its `update` or its `view`, again.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::http::HeaderMap;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest};
use serde::Serialize;
use serde_json::{Map, Value};

use super::action_runs::ModalQuery;
use super::bulk_action_runs::{BulkActionRun, bulk_response, queued_response, refuses_all, selected_up_to, with_file};
use super::field_options::options;
use super::resources::{respond, respond_with};
use crate::action::files::{RanAt, keep_files};
use crate::action::run::RunInput;
use crate::action::{MAX_QUEUED_RECORDS, QueuedRun, undo};
use crate::broadcast::gathered;
use crate::form::options::FieldOptions;
use crate::form::{download_urls, file_details, file_urls};
use crate::http::precognition::{self, Precognition};
use crate::icon_nodes;
use crate::navigation::shown_badge;
use crate::panel::AnyPanel;
use crate::relation_manager::{
    Managed, ManagerAction, RELATION, RelationManager, RelationManagerTab, bind, bind_for, bind_on, is_write,
    prop_name, scoped_query, without_writes,
};
use crate::resource::asked_text;
use crate::resource::decisions::ReadRecord;
use crate::resource::engine::managers::{BoundRelation, LINKED, ManagesRelation};
use crate::resource::pages::{list_query, offer_related, summarizes};
use crate::resource::{
    ErasedRecord, IndexRecords, Narrowing, PageHeader, PageReader, SavedRecord, Seen, TableQuery, Update, Write,
    WriteKind, default_labels, key_segment, option_labels, record_view,
};
use crate::schema::props::{RecordGroup, TableSummaries};
use crate::schema::{self, BuiltinActionName, Operation, RecordActionState, Status};
use crate::table::option_text;
use crate::tenancy::{FiveSegments, Segments};
use crate::version::{ExpectedVersion, VersionMissing, tags};
use crate::{ActionResult, Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

// The badges are one deferred prop, so that counting doesn't hold up the visit (D33).
pub(super) async fn manager_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &Seen<PageReader>,
    query_string: &str,
    page: Operation,
) -> laravel::Result<(Vec<RelationManagerTab>, Props)> {
    let owner = owner.read();
    let open = form_urlencoded::parse(query_string.as_bytes())
        .find(|(name, _)| name == RELATION)
        .map(|(_, value)| value.into_owned());
    let mut tabs: Vec<RelationManagerTab> = Vec::new();
    let mut props = Props::new();
    let mut badged = Vec::new();
    let mut combined = false;
    for registered in resource
        .schema()
        .relation_managers()
        .iter()
        .filter(|registered| !registered.is_page() && registered.is_shown_on(page))
    {
        let manager = registered.manager();
        let Some(related) = panel.managed_resource_of(manager.related_model()) else {
            continue;
        };
        if !related.resource.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        if manager.has_visibility() && !manager.bind(owner.record(), related)?.is_visible(user) {
            continue;
        }
        combined |= registered.is_combined_with_form_tabs();
        let name = manager.relationship();
        registered.add_tab(&mut tabs);
        let group = registered.group();
        if manager.has_badge() {
            badged.push(registered.clone());
        }
        let eager = registered.is_eager()
            || open.as_deref() == Some(name)
            || group.is_some_and(|group| open.as_deref() == Some(group.name.as_str()));
        let (panel, user, owner, registered) = (Arc::clone(panel), user.clone(), owner.clone(), registered.clone());
        let resource = Arc::clone(resource);
        let query_string = query_string.to_owned();
        let table = inertia::lazy(async move || {
            let manager = registered.manager();
            let related = crate::relation_manager::related_for(&panel, &user, manager.related_model()).await?;
            let bound = manager.bind(owner.record(), related)?;
            let read_only = registered.is_read_only_on(page);
            let owner = OwnerHeader {
                resource: &*resource,
                record: owner.record(),
                manager,
            };
            manager_page(
                &panel,
                &user,
                owner,
                &*bound,
                &scoped_query(&query_string, name),
                read_only,
            )
            .await
        });
        let table = if eager { table } else { table.optional() };
        props.insert(prop_name(name), table);
    }
    if !badged.is_empty() {
        let (panel, user, owner) = (Arc::clone(panel), user.clone(), owner.clone());
        props.insert(
            "relationManagerBadges",
            inertia::defer(async move || badges(&panel, &user, &owner, &badged).await),
        );
    }
    if combined {
        props.insert("relationManagersCombined", true);
    }
    Ok((tabs, props))
}

async fn badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    owner: &ReadRecord,
    managers: &[RelationManager<U>],
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    for registered in managers {
        let manager = registered.manager();
        let related = crate::relation_manager::related_for(panel, user, manager.related_model()).await?;
        if let Some(badge) = shown_badge(manager.bind(owner.record(), related)?.badge()).await {
            badges.insert(manager.relationship().to_owned(), badge);
        }
    }
    Ok(badges)
}

pub(crate) async fn modal<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, record))): Params<Segments<(String, String, String, String)>>,
    Query(query): Query<ModalQuery>,
) -> laravel::Result<Response> {
    // The owner refuses the request before its query does.
    let manager = match &query.action {
        Some(action) => bind_for(&panel, &user, &slug, (&key, &relation), action).await?,
        None => bind(&panel, &user, &slug, &key, &relation).await?,
    };
    let (action, input) = query.into_parts()?;
    let modal = manager.actions().action_modal(&user, &record, &action, input).await?;
    Ok(super::uncached(modal))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ManagerPage {
    resource: schema::Resource,
    option_labels: Map<String, Value>,
    records: Value,
    can: BTreeMap<String, crate::resource::Abilities>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    header_action_states: BTreeMap<String, RecordActionState>,
    record_actions: BTreeMap<String, BTreeMap<String, RecordActionState>>,
    #[serde(skip_serializing_if = "schema::IconNodes::is_empty")]
    record_icon_nodes: schema::IconNodes,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    record_urls: BTreeMap<String, Option<String>>,
    bulk_actions: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    record_versions: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<RecordGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    summaries: Option<TableSummaries>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter_forms: Option<BTreeMap<String, schema::FilterForm>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    filter_indicators: BTreeMap<String, Vec<schema::FilterIndicator>>,
    query: TableQuery,
}

// What the header of a manager shows of its owner.
pub(super) struct OwnerHeader<'a, U> {
    pub resource: &'a dyn Resource<U>,
    pub record: &'a ErasedRecord<'a>,
    pub manager: &'a dyn ManagesRelation<U>,
}

pub(super) async fn manager_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    owner: OwnerHeader<'_, U>,
    manager: &dyn BoundRelation<U>,
    query_string: &str,
    read_only: bool,
) -> laravel::Result<ManagerPage> {
    let access = manager.schema().form_access(user).await?;
    let answer = manager.schema().schema_answer(Some(user)).await?;
    let mut schema = schema::Resource {
        form: manager.schema().form_schema_for(&access),
        ..manager.schema().schema_for(&answer)
    };
    offer_related(panel, user, manager, &mut schema.table).await?;
    let option_labels = if read_only {
        Map::new()
    } else {
        default_labels(panel, user, manager, &access).await?
    };
    schema.table.header_actions = manager.header_actions_for(user).await?;
    let query = list_query(manager, Some(user), &schema.table, query_string).await?;
    let IndexRecords {
        mut records,
        can,
        mut record_actions,
        record_icon_nodes,
        record_urls,
        mut bulk_actions,
        mut record_versions,
        groups,
        page_summaries,
        filter_forms,
        filter_indicators,
        ..
    } = manager
        .reads()
        .index(Some(user), query.clone(), Narrowing::default())
        .await?;
    manager.add_join_rows(user, &mut records).await?;
    let all_summaries = if summarizes(&schema.table) {
        manager.reads().summaries(Some(user), query.clone(), Vec::new()).await?
    } else {
        None
    };
    if read_only {
        let table = &mut schema.table;
        table.importer = None;
        for actions in [
            &mut table.header_actions,
            &mut table.record_actions,
            &mut table.toolbar_actions,
        ] {
            *actions = without_writes(std::mem::take(actions));
        }
        for states in record_actions.values_mut() {
            states.retain(|name, _| !is_write(name));
        }
        bulk_actions.retain(|_, names| {
            names.retain(|name| !is_write(name));
            !names.is_empty()
        });
        let versioned: Vec<&str> = table
            .toolbar_actions
            .iter()
            .flat_map(schema::ActionItem::actions)
            .filter(|action| action.requires_version)
            .map(|action| action.name.as_str())
            .collect();
        record_versions.retain(|key, _| {
            bulk_actions
                .get(key)
                .is_some_and(|names| names.iter().any(|name| versioned.contains(&name.as_str())))
        });
    }
    // The owner's policy decides on its actions, whatever the manager writes.
    let PageHeader { actions, states, .. } = match owner.manager.owner_actions() {
        Some(actions) => owner.resource.actions().header_on(user, actions, owner.record).await?,
        None => PageHeader::default(),
    };
    if !actions.is_empty() {
        let order = owner.manager.header_order();
        let place = |item: &schema::ActionItem| {
            let name = item.actions().into_iter().next().map(|action| action.name.as_str());
            order.iter().position(|other| Some(other.as_str()) == name)
        };
        schema.table.header_actions.extend(actions);
        schema.table.header_actions.sort_by_key(place);
    }
    schema.icon_nodes = icon_nodes::of(&(&schema, &states));
    Ok(ManagerPage {
        header_action_states: states,
        resource: schema,
        option_labels,
        records,
        can,
        record_actions,
        record_icon_nodes,
        record_urls,
        bulk_actions,
        record_versions: tags(&record_versions),
        groups,
        summaries: all_summaries.map(|all| TableSummaries {
            page: page_summaries,
            all: Some(all),
        }),
        filter_forms: (!manager.schema().filter_forms().is_empty()).then_some(filter_forms),
        filter_indicators,
        query,
    })
}

#[laravel::query]
pub(crate) struct SaveQuery {
    #[serde(rename = "_button")]
    button: Option<String>,
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    Query(query): Query<SaveQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let manager = bind_for(&panel, &user, &slug, (&key, &relation), ManagerAction::Create.name()).await?;
    if !offers(&manager.header_actions_for(&user).await?, ManagerAction::Create.name()) {
        return Err(laravel::abort(403));
    }
    let related = panel.related_resources(&*manager);
    let check = Precognition::current();
    let stored = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(
            &user,
            Write::unversioned(WriteKind::Form, input)
                .asking(check.clone())
                .by(query.button),
            &related,
        )
        .await;
    if check.is_some() {
        return precognition::respond(stored);
    }
    let toast = |saved: &SavedRecord| modal_toast(&panel, saved, "resources.created");
    respond_with(&panel, stored, toast, |_| Redirect::back())
}

fn modal_toast<U: PanelUser>(panel: &AnyPanel<U>, saved: &SavedRecord, message: &str) -> Option<Notification> {
    saved
        .notification
        .clone()
        .unwrap_or_else(|| Some(Notification::new(panel.trans(message, &[])).status(Status::Success)))
}

// A manager's endpoints only run the actions it lists.
pub(super) fn offers(actions: &[schema::ActionItem], name: &str) -> bool {
    actions
        .iter()
        .flat_map(schema::ActionItem::actions)
        .any(|offered| offered.name == name)
}

// Edit and View run nothing of their own, so their modals' requests check here what the record's row offers.
pub(super) async fn check_row_action<U: PanelUser>(
    manager: &dyn Resource<U>,
    user: &U,
    key: &str,
    action: BuiltinActionName,
) -> laravel::Result<()> {
    let offered = manager.schema().table_actions_for(user).await?.record_actions;
    laravel::abort_unless(offers(&offered, action.as_str()), 403)?;
    manager.actions().check_row_action(user, key, action.as_str()).await
}

// The View modal opens from the View page too, so it binds the manager as that page does.
pub(crate) async fn edit<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, related_key))): Params<Segments<(String, String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let viewing = query_value(&request, "operation").as_deref() == Some(Operation::View.as_str());
    let page = if viewing { Operation::View } else { Operation::Edit };
    let action = if viewing {
        BuiltinActionName::View
    } else {
        BuiltinActionName::Edit
    };
    let manager = if viewing {
        bind_on(&panel, &user, &slug, &key, &relation, page).await?
    } else {
        bind_for(&panel, &user, &slug, (&key, &relation), action.as_str()).await?
    };
    check_row_action(&*manager, &user, &related_key, action).await?;
    let mut seen = match page {
        Operation::View => manager.reads().view_record(Some(&user), &related_key, &[]).await?,
        _ => manager.reads().edit_record(&user, &related_key).await?,
    };
    if let Some(related) = viewing_resource(&panel, &*manager).filter(|_| viewing) {
        let view = record_view(&panel, Some(&user), related, &related_key).await?;
        return Ok(Json(serde_json::to_value(view)?));
    }
    let record = seen.take_values();
    let option_labels = option_labels(&panel, Some(&user), &*manager, &record, page).await?;
    let fields = manager.schema().form_fields();
    let file_urls = file_urls(fields.iter().copied(), &record, seen.files()).await?;
    let download_urls = download_urls(fields.iter().copied(), &record, seen.files()).await?;
    let file_details = file_details(fields, &record, seen.files()).await?;
    let mut modal = serde_json::json!({
        "record": record,
        "optionLabels": option_labels,
        "fileUrls": file_urls,
        "downloadUrls": download_urls,
    });
    if let Some(details) = file_details {
        modal["fileDetails"] = serde_json::to_value(details)?;
    }
    if let Some(form) = seen.own_form().filter(|_| !viewing) {
        modal["lockedForm"] = serde_json::to_value(form)?;
    }
    Ok(Json(modal))
}

// The resource whose View page the manager's View shows: one with an infolist, or any for a manager without a form. The
// fields of a join row are in the manager's form alone.
fn viewing_resource<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    manager: &'a dyn BoundRelation<U>,
) -> Option<&'a dyn Resource<U>> {
    let related = addressed(panel, manager)?;
    let fields = manager.schema().form_fields();
    let has_infolist = related.schema().infolist().is_some() && !fields.iter().any(|field| field.is_join_row());
    (has_infolist || fields.is_empty()).then_some(related)
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, related_key))): Params<Segments<(String, String, String, String)>>,
    Query(query): Query<SaveQuery>,
    headers: HeaderMap,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let version = ExpectedVersion::of_request(&headers, &related_key);
    let manager = bind_for(
        &panel,
        &user,
        &slug,
        (&key, &relation),
        BuiltinActionName::Edit.as_str(),
    )
    .await?;
    check_row_action(&*manager, &user, &related_key, BuiltinActionName::Edit).await?;
    let related = panel.related_resources(&*manager);
    let check = Precognition::current();
    let updated = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(
            &user,
            &related_key,
            Write::new(WriteKind::Form, input, version)
                .asking(check.clone())
                .by(query.button),
            &related,
        )
        .await;
    if check.is_some() {
        return precognition::respond(updated);
    }
    let saved = match updated {
        Ok(Update::Saved(saved)) => Ok(saved),
        Ok(Update::Conflict(mut conflict)) => {
            let access = manager.schema().field_access(&user).await?;
            access.unseen().leave_out_of(&mut conflict.theirs);
            inertia::flash("conflict", conflict.flashed(&related_key))?;
            return Ok(Redirect::back().into_response());
        }
        Err(error) => Err(error),
    };
    let toast = |saved: &SavedRecord| modal_toast(&panel, saved, "resources.saved");
    respond_with(&panel, saved, toast, |_| Redirect::back())
}

pub(crate) mod actions {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, related_key, action))): Params<Segments<FiveSegments>>,
        request: Request,
    ) -> laravel::Result<Response> {
        let input: Map<String, Value> = request.json()?;
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let related = panel.related_resources(&*manager);
        let input = RunInput::sent(input, Precognition::current());
        let checks = input.is_check();
        // Validating isn't running, so a save since the page opened is no conflict yet.
        let version = if checks {
            ExpectedVersion::Any
        } else {
            ExpectedVersion::of_request(request.headers(), &related_key)
        };
        keep_files(true);
        let ran = manager
            .actions()
            .run_action(&user, &related_key, &action, input, &version, &related)
            .await;
        if checks {
            return precognition::respond(ran);
        }
        let ran = match ran {
            Ok(mut result) if result.is_pending_queue() => {
                let pending = result.take_pending_queue().unwrap_or_default();
                let label = pending.label;
                let queued = QueuedRun::record(&user, (&slug, &action, &label), related_key, version, pending.input)
                    .managed(key, relation)
                    .options(pending.options);
                let queued = manager.actions().queue_run(&user, queued).await;
                return queued_response(&panel, request.header("referer"), queued);
            }
            ran => ran,
        };
        let undoes = addressed(&panel, &*manager);
        if action == BuiltinActionName::Delete.as_str() {
            let restore = match (ran.is_ok(), undoes) {
                (true, Some(related)) => {
                    let slug = related.identity().slug();
                    undo::offer_restore(&panel, &user, related, slug, std::slice::from_ref(&related_key)).await?
                }
                _ => None,
            };
            let toast = |ran: &ActionResult| {
                let toast = ran.notification.clone()?;
                Some(match restore {
                    Some(restore) => toast.action(restore).persistent(),
                    None => toast,
                })
            };
            return respond_with(&panel, ran, toast, |_| Redirect::back());
        }
        let message = match action.as_str() {
            name if name == BuiltinActionName::Detach.as_str() => Some("relation_managers.detached"),
            name if name == BuiltinActionName::Dissociate.as_str() => Some("relation_managers.dissociated"),
            _ => None,
        };
        if let Some(message) = message {
            return respond(&panel, ran, panel.trans(message, &[]), |_| Redirect::back());
        }
        match ran {
            Ok(result) => {
                let ran_at = (RanAt::manager(&slug, Managed::new(&key, &relation)), &*action);
                let mut result = result.with_file(&panel, &user, ran_at).await?;
                if let Some(name) = result.take_undo() {
                    let page = format!("/{slug}/{}/relations/{relation}", key_segment(&key));
                    return match undo::offer_own(&panel, &user, &*manager, (&page, &related_key), name).await? {
                        Some(undo) => result.with_undo_action(undo, &*panel),
                        None => result,
                    }
                    .respond(&*panel, request.header("referer"));
                }
                let undo = match undoes {
                    Some(related) => {
                        let slug = related.identity().slug();
                        undo::offer(&panel, &user, related, slug, |ran| ran == related_key).await?
                    }
                    None => None,
                };
                match undo {
                    Some(undo) => result.with_toast_action(undo, &*panel),
                    None => result,
                }
                .respond(&*panel, request.header("referer"))
            }
            Err(error) if shows_as_toast(&error) => {
                Notification::new(laravel::errors::public_message(&error))
                    .status(Status::Danger)
                    .send()?;
                Ok(Redirect::back().into_response())
            }
            Err(error) => Err(error),
        }
    }
}

fn shows_as_toast(error: &laravel::Error) -> bool {
    error.status().is_client_error()
        && !error.is::<VersionMissing>()
        && ![
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
            StatusCode::UNPROCESSABLE_ENTITY,
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::LOCKED,
        ]
        .contains(&error.status())
}

pub(crate) mod bulk_actions {
    use super::*;

    // Each record is one of the owner's in the related resource's scope, and the others are rejected.
    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        input: ValidRequest<BulkActionRun>,
    ) -> laravel::Result<Response> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let (run, request) = input.into_parts();
        if let Some(check) = Precognition::current() {
            let validated = manager
                .actions()
                .run_bulk_action(
                    &user,
                    &action,
                    &[],
                    BTreeMap::new(),
                    RunInput::sent(run.input, Some(check)),
                )
                .await;
            return precognition::respond(validated);
        }
        let actions = manager.schema().table_actions_for(&user).await?.toolbar_actions;
        let Some(definition) = actions
            .iter()
            .flat_map(schema::ActionItem::actions)
            .find(|candidate| candidate.name == action)
            .cloned()
        else {
            return Err(laravel::abort(404));
        };
        let selection = run.selection()?;
        if refuses_all(&panel, &selection, &definition)? {
            return Ok(Redirect::back().into_response());
        }
        if run.misses_versions(&*manager, &definition) {
            manager.actions().check_bulk_action(&user, &action, &[]).await?;
            return Err(VersionMissing::error());
        }
        let query = request.uri().query().unwrap_or_default();
        let max = if definition.queued {
            MAX_QUEUED_RECORDS
        } else {
            manager.schema().declared().table.max_selectable_records
        };
        let Some(keys) = selected_up_to(&panel, &user, &*manager, (&selection, max), query).await? else {
            return Ok(Redirect::back().into_response());
        };
        let versions = run.versions();
        if definition.queued {
            // As a resource's: a run on no record validates the input and counts the run.
            manager
                .actions()
                .run_bulk_action(&user, &action, &[], BTreeMap::new(), RunInput::new(run.input.clone()))
                .await?;
            let queued = QueuedRun::bulk(&user, (&slug, &action, &definition.label), keys, versions, run.input)
                .managed(key, relation);
            let queued = manager.actions().queue_run(&user, queued).await;
            return queued_response(&panel, request.header("referer"), queued);
        }
        let actions = manager.actions();
        keep_files(true);
        let outcome =
            gathered(actions.run_bulk_action(&user, &action, &keys, versions, RunInput::new(run.input))).await?;
        let undo = match addressed(&panel, &*manager) {
            Some(related) => undo::offer_bulk(&panel, &user, related, &action, &outcome.succeeded_keys()).await?,
            None => None,
        };
        let ran_at = (RanAt::manager(&slug, Managed::new(&key, &relation)), &*action);
        let outcome = with_file(&panel, &user, ran_at, outcome).await?;
        bulk_response(
            &panel,
            &action,
            &definition.label,
            outcome,
            undo,
            request.header("referer"),
        )
    }
}

// The resource whose URLs reach the manager's records: itself for one over a nested resource, which its owner binds, and
// none for a related resource nested under another, whose URL would name no parent record.
fn addressed<'a, U: PanelUser>(panel: &'a AnyPanel<U>, manager: &'a dyn Resource<U>) -> Option<&'a dyn Resource<U>> {
    if manager.identity().parent_model().is_some() {
        return Some(manager);
    }
    let related = panel.resource_of(manager.identity().model())?;
    related.identity().parent_model().is_none().then_some(&**related)
}

pub(crate) mod links {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action, field))): Params<Segments<FiveSegments>>,
        request: Request,
    ) -> laravel::Result<Json<Vec<schema::SelectOption>>> {
        if field != LINKED {
            return Err(laravel::abort(404));
        }
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let search = query_value(&request, "search");
        Ok(Json(manager.linkable(&user, &action, search.as_deref()).await?))
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        Json(input): Json<Map<String, Value>>,
    ) -> laravel::Result<Response> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let message = match action.as_str() {
            name if name == ManagerAction::Attach.name() => "relation_managers.attached",
            name if name == ManagerAction::Associate.name() => "relation_managers.associated",
            _ => return Err(laravel::abort(404)),
        };
        Rules::new().field(LINKED, [Rule::required()]).validate(&input).await?;
        let keys: Vec<String> = match input.get(LINKED) {
            Some(Value::Array(keys)) => keys.iter().filter_map(option_text).collect(),
            _ => Vec::new(),
        };
        let input = RunInput::sent(input, Precognition::current());
        let linked = manager.link(&user, &action, &keys, &input).await;
        if input.is_check() {
            return precognition::respond(linked);
        }
        respond(&panel, linked, panel.trans(message, &[]), |_| Redirect::back())
    }
}

pub(crate) mod form_states {
    use super::*;
    use crate::form::update_state;
    use crate::http::handlers::form_states::{FormStateUpdate, Save};

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
        input: ValidRequest<FormStateUpdate>,
    ) -> laravel::Result<Json<schema::FormStatePatch>> {
        let manager = bind_for(
            &panel,
            &user,
            &slug,
            (&key, &relation),
            BuiltinActionName::Edit.as_str(),
        )
        .await?;
        let (update, _) = input.into_parts();
        let operation = match (update.action, update.key.as_deref()) {
            (Save::Create, _) => {
                if !offers(&manager.header_actions_for(&user).await?, ManagerAction::Create.name()) {
                    return Err(laravel::abort(403));
                }
                Operation::Create
            }
            (Save::Update, Some(related_key)) => {
                check_row_action(&*manager, &user, related_key, BuiltinActionName::Edit).await?;
                if manager
                    .reads()
                    .edit_record(&user, related_key)
                    .await?
                    .own_form()
                    .is_some()
                {
                    return Err(laravel::abort(403));
                }
                Operation::Edit
            }
            (Save::Update, None) => return Err(laravel::abort(404)),
        };
        let access = manager.schema().field_access(&user).await?;
        let patch = update_state(
            &manager.schema().form_fields(),
            &access,
            operation,
            &update.field,
            update.state,
            &user,
        )
        .await?;
        Ok(Json(patch))
    }
}

fn query_value(request: &Request, name: &str) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| asked_text(&value))
        .filter(|value| !value.is_empty())
}

pub(crate) async fn field_options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, field))): Params<Segments<(String, String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let manager = bind_for(
        &panel,
        &user,
        &slug,
        (&key, &relation),
        BuiltinActionName::Edit.as_str(),
    )
    .await?;
    options(&panel, &user, &*manager, &field, &request).await
}
