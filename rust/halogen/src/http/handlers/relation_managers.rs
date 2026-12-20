// Each request binds the manager as the edit page does, so that every one checks the owner's scope and `update` again.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest};
use serde::Serialize;
use serde_json::{Map, Value};

use super::action_runs::{ModalQuery, sent_version};
use super::bulk_action_runs::{
    BulkActionRun, bulk_response, bulk_undo, queued_response, refuses_all, selected_up_to, succeeded,
};
use super::resources::{default_labels, option_labels, respond, respond_with};
use crate::action::run::RunInput;
use crate::action::{MAX_QUEUED_RECORDS, QueuedRun, undo};
use crate::broadcast::gathered;
use crate::form::Field;
use crate::form::options::OptionsQuery;
use crate::http::precognition::{self, Precognition};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::relation_manager::{
    ManagerAction, RELATION, RelationManager, RelationManagerTab, bind, bind_on, prop_name, scoped_query,
};
use crate::resource::decisions::ReadRecord;
use crate::resource::engine::managers::{BoundRelation, LINKED};
use crate::resource::pages::{offer_related, summarizes};
use crate::resource::{IndexRecords, Narrowing, PageReader, SavedRecord, Seen, TableQuery, Update, Write, WriteKind};
use crate::schema::props::{RecordGroup, TableSummaries};
use crate::schema::{self, BuiltinActionName, Operation, RecordActionState, Status};
use crate::table::option_text;
use crate::tenancy::{FiveSegments, Segments};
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
        let Some(related) = panel.resource_of(manager.related_model()) else {
            continue;
        };
        if !related.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        if manager.has_visibility() && !manager.bind(owner.record(), &**related)?.is_visible() {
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
        let query_string = query_string.to_owned();
        let table = inertia::lazy(async move || {
            let manager = registered.manager();
            let related = crate::relation_manager::related_for(&panel, &user, manager.related_model()).await?;
            let bound = manager.bind(owner.record(), related)?;
            manager_page(&panel, &user, &*bound, &scoped_query(&query_string, name), page).await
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
        if let Some(badge) = manager.bind(owner.record(), related)?.badge().await? {
            badges.insert(manager.relationship().to_owned(), badge.into_schema());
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
    let (action, input) = query.into_parts()?;
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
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
    record_actions: BTreeMap<String, BTreeMap<String, RecordActionState>>,
    #[serde(skip_serializing_if = "schema::IconNodes::is_empty")]
    record_icon_nodes: schema::IconNodes,
    bulk_actions: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    record_versions: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<RecordGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    summaries: Option<TableSummaries>,
    query: TableQuery,
}

pub(super) async fn manager_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    manager: &dyn BoundRelation<U>,
    query_string: &str,
    page: Operation,
) -> laravel::Result<ManagerPage> {
    let access = manager.schema().form_access(user).await?;
    let answer = manager.schema().schema_answer(Some(user)).await?;
    let mut schema = schema::Resource {
        form: manager.schema().form_schema_for(&access),
        ..manager.schema().schema_for(&answer)
    };
    offer_related(panel, user, manager, &mut schema.table).await?;
    let read_only = page == Operation::View;
    let option_labels = if read_only {
        Map::new()
    } else {
        default_labels(panel, user, manager, &access).await?
    };
    schema.table.header_actions = if read_only {
        Vec::new()
    } else {
        manager.header_actions_for(user).await?
    };
    let query = TableQuery::parse(query_string).apply_defaults(&schema.table, query_string);
    let IndexRecords {
        mut records,
        can,
        record_actions,
        record_icon_nodes,
        bulk_actions,
        record_versions,
        groups,
        page_summaries,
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
        schema.table.record_actions = schema
            .table
            .record_actions
            .into_iter()
            .flat_map(|item| item.actions().into_iter().cloned().collect::<Vec<_>>())
            .filter(|action| action.name == BuiltinActionName::View.as_str())
            .map(schema::ActionItem::from)
            .collect();
        schema.table.toolbar_actions.clear();
    }
    schema.icon_nodes = icon_nodes::of(&schema);
    Ok(ManagerPage {
        resource: schema,
        option_labels,
        records,
        can,
        record_actions: if read_only {
            record_actions
                .into_iter()
                .map(|(key, mut states)| {
                    states.retain(|name, _| name == BuiltinActionName::View.as_str());
                    (key, states)
                })
                .filter(|(_, states)| !states.is_empty())
                .collect()
        } else {
            record_actions
        },
        record_icon_nodes,
        bulk_actions: if read_only { BTreeMap::new() } else { bulk_actions },
        record_versions: if read_only { BTreeMap::new() } else { record_versions },
        groups,
        summaries: all_summaries.map(|all| TableSummaries {
            page: page_summaries,
            all: Some(all),
        }),
        query,
    })
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
    if !offers(&manager.header_actions_for(&user).await?, ManagerAction::Create.name()) {
        return Err(laravel::abort(403));
    }
    let related = panel.related_resources(&*manager);
    let check = Precognition::current();
    let stored = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(&user, Write::sent(WriteKind::Form, input, check.clone()), &related)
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
fn offers(actions: &[schema::ActionItem], name: &str) -> bool {
    actions
        .iter()
        .flat_map(schema::ActionItem::actions)
        .any(|offered| offered.name == name)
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
    let manager = bind_on(&panel, &user, &slug, &key, &relation, page).await?;
    let action = if viewing {
        BuiltinActionName::View
    } else {
        BuiltinActionName::Edit
    };
    if !offers(
        &manager.schema().table_actions_for(&user).await?.record_actions,
        action.as_str(),
    ) {
        return Err(laravel::abort(403));
    }
    let mut seen = match page {
        Operation::View => manager.reads().view_record(Some(&user), &related_key, &[]).await?,
        _ => manager.reads().edit_record(&user, &related_key).await?,
    };
    let record = seen.take_values();
    let option_labels = option_labels(&panel, Some(&user), &*manager, &record, page).await?;
    let mut modal = serde_json::json!({ "record": record, "optionLabels": option_labels });
    if let Some(form) = seen.own_form().filter(|_| !viewing) {
        modal["lockedForm"] = serde_json::to_value(form)?;
    }
    Ok(Json(modal))
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, related_key))): Params<Segments<(String, String, String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
    if !offers(
        &manager.schema().table_actions_for(&user).await?.record_actions,
        BuiltinActionName::Edit.as_str(),
    ) {
        return Err(laravel::abort(403));
    }
    let related = panel.related_resources(&*manager);
    let check = Precognition::current();
    let updated = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(
            &user,
            &related_key,
            Write::sent(WriteKind::Form, input, check.clone()),
            &related,
        )
        .await;
    if check.is_some() {
        return precognition::respond(updated);
    }
    let saved = match updated {
        Ok(Update::Saved(saved)) => Ok(saved),
        Ok(Update::Conflict(mut conflict)) => {
            let access = manager.schema().form_access(&user).await?;
            access.unseen().leave_out_of(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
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
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let related = panel.related_resources(&*manager);
        let version = sent_version(&request);
        let input = RunInput::sent(input, Precognition::current());
        let checks = input.is_check();
        let ran = manager
            .actions()
            .run_action(&user, &related_key, &action, input, version.as_deref(), &related)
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
                return queued_response(&panel, &label, request.header("referer"), queued);
            }
            ran => ran,
        };
        let undoes = undoing(&panel, &*manager);
        if action == BuiltinActionName::Delete.as_str() {
            let restore = match (ran.is_ok(), undoes) {
                (true, Some(related)) => {
                    let slug = related.identity().slug();
                    undo::offer_restore(&panel, &user, related, slug, std::slice::from_ref(&related_key)).await?
                }
                _ => None,
            };
            let toast = |_: &ActionResult| {
                let toast = Notification::new(panel.trans("resources.deleted", &[])).status(Status::Success);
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
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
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
            return queued_response(&panel, &definition.label, request.header("referer"), queued);
        }
        let actions = manager.actions();
        let outcome =
            gathered(actions.run_bulk_action(&user, &action, &keys, versions, RunInput::new(run.input))).await?;
        let undo = match undoing(&panel, &*manager) {
            Some(related) => bulk_undo(&panel, &user, related, &action, &succeeded(&outcome)).await?,
            None => None,
        };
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

// None for a related resource nested under another, whose undo's URL would name it without its parent record.
fn undoing<'a, U: PanelUser>(panel: &'a AnyPanel<U>, manager: &dyn Resource<U>) -> Option<&'a dyn Resource<U>> {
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
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let search = query_value(&request, "search");
        Ok(Json(manager.linkable(&user, &action, search.as_deref()).await?))
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        Json(input): Json<Map<String, Value>>,
    ) -> laravel::Result<Response> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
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
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let (update, _) = input.into_parts();
        let operation = match (update.action, update.key.as_deref()) {
            (Save::Create, _) => {
                if !offers(&manager.header_actions_for(&user).await?, ManagerAction::Create.name()) {
                    return Err(laravel::abort(403));
                }
                Operation::Create
            }
            (Save::Update, Some(related_key)) => {
                if !offers(
                    &manager.schema().table_actions_for(&user).await?.record_actions,
                    BuiltinActionName::Edit.as_str(),
                ) {
                    return Err(laravel::abort(403));
                }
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
        let access = manager.schema().form_access(&user).await?;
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
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) mod field_options {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, field))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<Vec<schema::SelectOption>>> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let access = manager.schema().form_access(&user).await?;
        if access.is_hidden(&field) {
            return Err(laravel::abort(403));
        }
        let morph = manager
            .schema()
            .form_fields()
            .into_iter()
            .filter(|candidate| candidate.name() == field)
            .find_map(Field::morph);
        if let Some(morph) = morph {
            if access.is_read_only(&field) {
                return Err(laravel::abort(403));
            }
            let Some(options) = morph.of(Some(&OptionsQuery::of(&request).parent)) else {
                return Ok(Json(Vec::new()));
            };
            let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
                return Err(laravel::abort(403));
            };
            if !related.authorization().can_view_any(Some(&user)).await? {
                return Err(laravel::abort(403));
            }
            let mut options = options.clone();
            options.set_search(query_value(&request, "search").as_deref());
            let found = related.reads().record_options(&user, &options).await?;
            return Ok(Json(found.into_items()));
        }
        if !manager.schema().relationships().iter().any(|(name, _)| *name == field) {
            return match manager
                .reads()
                .dependent_options(&field, OptionsQuery::of(&request).parent)
                .await?
            {
                Some(options) => Ok(Json(options)),
                None => Err(laravel::abort(404)),
            };
        }
        // A read-only select shows its choice from the modal's option labels and never searches.
        if access.is_read_only(&field) {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(Some(&user), &*manager, &field).await? else {
            return Err(laravel::abort(403));
        };
        let (search, record) = (query_value(&request, "search"), query_value(&request, "record"));
        Ok(Json(
            manager
                .reads()
                .relationship_options(&user, &field, related, search.as_deref(), record.as_deref())
                .await?,
        ))
    }
}
