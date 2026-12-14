//! The endpoints of a record's relation managers, under `{panel}/{resource}/{key}/relations/{relation}`.
//!
//! Each request binds the manager to the record as the edit page does, so that every one checks
//! the owner again: it must be in the user's query scope, and its policy must let them `update` it.
//! The related resource's `view_any` must let them reach its records, whose scope and policy then
//! bound what the manager reads and writes. A write goes back to the page it came from, with a toast,
//! as the resources' own writes do.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia::{self, Prop, Props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest};
use serde::Serialize;
use serde_json::{Map, Value};

use super::action_runs::sent_version;
use super::bulk_action_runs::{
    BulkActionRun, bulk_response, bulk_undo, queued_response, refuses_all, selected_up_to, succeeded,
};
use super::resources::{default_labels, form_schema, hide_fields, option_labels, respond, respond_with};
use crate::PanelId;
use crate::action::{MAX_QUEUED_RECORDS, QueuedRun, undo};
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::panel::AnyPanel;
use crate::relation_manager::{
    BoundRelation, LINKED, ManagerAction, RELATION, RelationManager, RelationManagerTab, prop_name, scoped_query,
};
use crate::resource::{FormRecord, IndexRecords, Narrowing, SavedRecord, TableQuery, Update};
use crate::schema::props::{RecordGroup, TableSummaries};
use crate::schema::{self, BuiltinActionName, Operation, RecordActionState, Status};
use crate::table::option_text;
use crate::tenancy::{FiveSegments, Segments};
use crate::{ActionResult, Notification, Panel, Resource, ResourcePage};

/// The manager of `relation` on the record of `slug` whose route key is `key`, bound to it as its
/// edit page authorizes it. An unknown resource, record or relation is a `404`, and a user whom the
/// owner's or the related resource's policy denies gets a `403`. A queued run's job binds it so too.
pub(crate) async fn bind<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    key: &str,
    relation: &str,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    bind_on(panel, user, slug, key, relation, Operation::Edit).await
}

/// The manager of `relation`, bound to its owner as `page` authorizes it: the View page's managers
/// only read. A relation page is a page of the owner's that the user may view, so its manager needs
/// the owner's `view` alone, and the related policy authorizes each of its writes, as every
/// manager's does.
async fn bind_on<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    key: &str,
    relation: &str,
    page: Operation,
) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
    // A nested resource bound to its parent record finds the owner under that record, and shares
    // the managers of the resource as the panel registered it.
    let resource = panel.resource_at(user, slug).await?;
    let registered = panel
        .registered(slug)?
        .schema()
        .relation_managers()
        .iter()
        .find(|registered| registered.manager().relationship() == relation)
        .ok_or_else(|| laravel::abort(404))?;
    let manager = registered.manager();
    let page = match registered.is_page() {
        true => Operation::View,
        false => page,
    };
    let owner = resource
        .authorization()
        .owner(user, ResourcePage::of_record(page, key))
        .await?;
    let related = related_resource(panel, user, manager.related_model()).await?;
    let bound = manager.bind(owner, related)?;
    if !bound.is_visible() {
        return Err(laravel::abort(404));
    }
    Ok(bound)
}

/// The panel's resource of a manager's related model, which must let `user` list its records.
pub(super) async fn related_resource<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    model: std::any::TypeId,
) -> laravel::Result<&'a dyn Resource<U>> {
    let related = panel.resource_of(model).ok_or_else(|| laravel::abort(404))?;
    if !related.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    Ok(&**related)
}

/// The tabs of the managers that `resource`'s pages show `user`, those of the related resources that
/// let them list their records and whose `is_visible` shows them for the owner, with each manager's
/// table as a prop: sent with the page when the manager is eager or its tab is open
/// (`?relation=posts`), and otherwise when a partial reload asks for it, as the tab's
/// `<WhenVisible>` does (D33). The prop checks the owner, the related resource and its scope again
/// whenever it resolves. On the View page the managers are read-only: their rows offer only
/// `ViewAction`, and their tables no other action.
///
/// The tabs' badges are one deferred prop, `relationManagerBadges`, which the page loads after it
/// shows, so that counting doesn't hold up the visit; `relationManagersCombined` tells the page to
/// show the form as the first of the tabs.
pub(super) async fn manager_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    query_string: &str,
    page: Operation,
) -> laravel::Result<(Vec<RelationManagerTab>, Props)> {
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
        .filter(|registered| !registered.is_page())
    {
        let manager = registered.manager();
        let Some(related) = panel.resource_of(manager.related_model()) else {
            continue;
        };
        if !related.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        if manager.has_visibility() {
            let owner = resource
                .authorization()
                .owner(user, ResourcePage::of_record(page, key))
                .await?;
            if !manager.bind(owner, &**related)?.is_visible() {
                continue;
            }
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
        let (panel, user, resource, registered) =
            (panel.clone(), user.clone(), Arc::clone(resource), registered.clone());
        let (key, query_string) = (key.to_owned(), query_string.to_owned());
        let table = inertia::lazy(async move || {
            let manager = registered.manager();
            let owner = resource
                .authorization()
                .owner(&user, ResourcePage::of_record(page, &key))
                .await?;
            let related = related_resource(&panel, &user, manager.related_model()).await?;
            let bound = manager.bind(owner, related)?;
            manager_page(&panel, &user, &*bound, &scoped_query(&query_string, name), page).await
        });
        let table = match eager {
            true => table,
            false => table.optional(),
        };
        props.insert(prop_name(name), table);
    }
    if !badged.is_empty() {
        let (panel, user, resource, key) = (panel.clone(), user.clone(), Arc::clone(resource), key.to_owned());
        props.insert(
            "relationManagerBadges",
            inertia::defer(async move || badges(&panel, &user, &*resource, &key, page, &badged).await),
        );
    }
    if combined {
        props.insert("relationManagersCombined", true);
    }
    Ok((tabs, props))
}

/// The badges of the tabs of `managers`, by relation, as each manager's `badge` counts them for the
/// owner: none for a manager whose `badge` gives none.
async fn badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    key: &str,
    page: Operation,
    managers: &[RelationManager<U>],
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    for registered in managers {
        let manager = registered.manager();
        let owner = resource
            .authorization()
            .owner(user, ResourcePage::of_record(page, key))
            .await?;
        let related = related_resource(panel, user, manager.related_model()).await?;
        if let Some(badge) = manager.bind(owner, related)?.badge().await? {
            badges.insert(manager.relationship().to_owned(), badge.into_schema());
        }
    }
    Ok(badges)
}

/// The `actionModal` prop of the edit page when its query string's `relation` names one of its
/// managers: what the modal of the manager's row action that `action` names shows of the related
/// record whose route key is `record`, as [`action_runs::modal_prop`](super::action_runs::modal_prop)
/// gives it of a resource's own records. The manager is bound, and the record found and authorized,
/// as for a run of the action. None without `relation`.
pub(super) fn modal_prop<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    query: &str,
) -> Option<Prop> {
    let (mut relation, mut action, mut record, mut input) = (None, None, None, None);
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        let slot = match &*name {
            RELATION => &mut relation,
            "action" => &mut action,
            "record" => &mut record,
            "input" => &mut input,
            _ => continue,
        };
        *slot = Some(value.into_owned());
    }
    let relation = relation?;
    let (panel, user, slug, key) = (
        panel.clone(),
        user.clone(),
        resource.identity().slug().to_owned(),
        key.to_owned(),
    );
    Some(inertia::optional(async move || {
        let (Some(action), Some(record)) = (action, record) else {
            return Err(laravel::abort(404));
        };
        let input = input
            .map(|input| serde_json::from_str::<Map<String, Value>>(&input))
            .transpose()
            .map_err(|_| laravel::abort(400))?;
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let related = panel.related_resources(&*manager);
        manager
            .actions()
            .action_modal(&user, &record, &action, input, &related)
            .await
    }))
}

/// A manager's table, as its tab receives it: the manager's schema, with the header actions that the
/// user may run, the labels of the records that its create modal's relationship selects start with,
/// and a page of its records, with their join rows' columns that the table shows and what the user
/// may do to each.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ManagerPage {
    resource: schema::Resource,
    option_labels: Map<String, Value>,
    records: Value,
    can: BTreeMap<String, crate::resource::Abilities>,
    record_actions: BTreeMap<String, BTreeMap<String, RecordActionState>>,
    /// The toolbar actions that each record allows, by route key, which make it selectable.
    bulk_actions: BTreeMap<String, Vec<String>>,
    /// The version of each record that a toolbar action requiring versions may select.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    record_versions: BTreeMap<String, Value>,
    /// The groups of the page's records, in order, when the query groups them.
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<RecordGroup>>,
    /// The summaries of the table's columns, when they have any.
    #[serde(skip_serializing_if = "Option::is_none")]
    summaries: Option<TableSummaries>,
    query: TableQuery,
}

/// `manager`'s table for `query_string`, its own query string.
pub(super) async fn manager_page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    manager: &dyn BoundRelation<U>,
    query_string: &str,
    page: Operation,
) -> laravel::Result<ManagerPage> {
    let mut related = Vec::new();
    for (column, _) in manager.identity().relationships() {
        if let Some(resource) = panel.related(user, manager, column).await? {
            related.push((column, resource));
        }
    }
    let (form, access) = manager.schema().form_for(user).await?;
    let mut schema = schema::Resource {
        form,
        ..manager.schema().index_schema(Some(user), &related).await?
    };
    let read_only = page == Operation::View;
    let option_labels = match read_only {
        true => Map::new(),
        false => default_labels(panel, user, manager, &schema, &access).await?,
    };
    schema.table.header_actions = match read_only {
        true => Vec::new(),
        false => manager.header_actions_for(user).await?,
    };
    let query = TableQuery::parse(query_string).apply_defaults(&schema.table, query_string);
    let IndexRecords {
        mut records,
        can,
        record_actions,
        bulk_actions,
        record_versions,
        groups,
        summaries,
        ..
    } = manager
        .reads()
        .index(Some(user), query.clone(), Narrowing::default())
        .await?;
    manager.add_join_rows(user, &mut records).await?;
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
    Ok(ManagerPage {
        resource: schema,
        option_labels,
        records,
        can,
        record_actions: match read_only {
            true => record_actions
                .into_iter()
                .map(|(key, mut states)| {
                    states.retain(|name, _| name == BuiltinActionName::View.as_str());
                    (key, states)
                })
                .filter(|(_, states)| !states.is_empty())
                .collect(),
            false => record_actions,
        },
        bulk_actions: match read_only {
            true => BTreeMap::new(),
            false => bulk_actions,
        },
        record_versions: match read_only {
            true => BTreeMap::new(),
            false => record_versions,
        },
        groups,
        summaries,
        query,
    })
}

/// Creates a related record from the manager's create modal, `POST .../relations/{relation}`, with the
/// owner's key filled in, then goes back to the page. A Precognition request, such as a wizard step's,
/// validates the input and writes nothing (D29).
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
    let stored = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .store(&user, input, &related, panel.writes.database_transactions)
        .await;
    if Precognition::current().is_some() {
        return precognition::respond(stored);
    }
    let toast = |saved: &SavedRecord| modal_toast(&panel, saved, "resources.created");
    respond_with(&panel, stored, toast, |_| Redirect::back())
}

/// The toast of a record that a manager's modal saved: the one that the manager's hook gives, or
/// else `message`.
fn modal_toast<U: PanelUser>(panel: &AnyPanel<U>, saved: &SavedRecord, message: &str) -> Option<Notification> {
    saved
        .notification
        .clone()
        .unwrap_or_else(|| Some(Notification::new(panel.trans(message, &[])).status(Status::Success)))
}

/// Whether `actions` offer the action named `name`, alone or in a group: a manager's endpoints only
/// run the actions it lists.
fn offers(actions: &[schema::ActionItem], name: &str) -> bool {
    actions
        .iter()
        .flat_map(schema::ActionItem::actions)
        .any(|offered| offered.name == name)
}

/// The record of the manager's edit modal, `GET .../relations/{relation}/{related}`, or of its View
/// modal with `?operation=view`: its fields' values, with its version, and the labels of its
/// relationship selects' records, as JSON. The rows must offer `EditAction` or `ViewAction`, whose
/// abilities, the related policy's `update` and `view`, the record must allow. The View modal opens
/// from the View page too, so it binds the manager as that page does. A record whose form the
/// manager's `form_locked` locks comes with its `lockedForm`: every field read-only, under the
/// reason, which the modal shows in place of the manager's form.
pub(crate) async fn edit<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, related_key))): Params<Segments<(String, String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let viewing = query_value(&request, "operation").as_deref() == Some(Operation::View.as_str());
    let page = match viewing {
        true => Operation::View,
        false => Operation::Edit,
    };
    let manager = bind_on(&panel, &user, &slug, &key, &relation, page).await?;
    let action = match viewing {
        true => BuiltinActionName::View,
        false => BuiltinActionName::Edit,
    };
    if !offers(
        &manager.schema().table_actions_for(&user).await?.record_actions,
        action.as_str(),
    ) {
        return Err(laravel::abort(403));
    }
    let (mut record, operation, locked) = match viewing {
        true => (
            manager
                .reads()
                .view_record(Some(&user), &related_key, &[])
                .await?
                .record,
            Operation::View,
            None,
        ),
        false => {
            let FormRecord {
                record, locked_form, ..
            } = manager.reads().edit_record(&user, &related_key).await?;
            (record, Operation::Edit, locked_form)
        }
    };
    let (schema, access) = form_schema(&*manager, &user).await?;
    hide_fields(&access, &mut record);
    let option_labels = option_labels(&panel, &user, &*manager, &schema, &record, operation).await?;
    let mut modal = serde_json::json!({ "record": record, "optionLabels": option_labels });
    if let Some((form, _)) = locked {
        modal["lockedForm"] = serde_json::to_value(form)?;
    }
    Ok(Json(modal))
}

/// Updates a related record from the manager's edit modal, `PATCH .../relations/{relation}/{related}`,
/// then goes back to the page. A save that another overtook goes back with the `conflict` to merge,
/// as the edit page's does (D24). A Precognition request validates the input and writes nothing.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, related_key))): Params<Segments<(String, String, String, String)>>,
    Json(mut input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
    if !offers(
        &manager.schema().table_actions_for(&user).await?.record_actions,
        BuiltinActionName::Edit.as_str(),
    ) {
        return Err(laravel::abort(403));
    }
    let related = panel.related_resources(&*manager);
    if Precognition::current().is_some() {
        // Validating isn't saving, so a save since the modal opened is no conflict yet.
        input.remove("version");
        let updated = manager
            .writes()
            .ok_or_else(|| laravel::abort(404))?
            .update(&user, &related_key, input, &related, panel.writes.database_transactions)
            .await;
        return precognition::respond(updated);
    }
    let updated = manager
        .writes()
        .ok_or_else(|| laravel::abort(404))?
        .update(&user, &related_key, input, &related, panel.writes.database_transactions)
        .await;
    let saved = match updated {
        Ok(Update::Saved(saved)) => Ok(saved),
        Ok(Update::Conflict(mut conflict)) => {
            manager.schema().form_for(&user).await?.1.hide_in(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
            return Ok(Redirect::back().into_response());
        }
        Err(error) => Err(error),
    };
    let toast = |saved: &SavedRecord| modal_toast(&panel, saved, "resources.saved");
    respond_with(&panel, saved, toast, |_| Redirect::back())
}

/// The actions of a manager's rows, which run on one related record.
pub(crate) mod actions {
    use super::*;

    /// Runs a row's action on a related record, `POST .../relations/{relation}/{related}/actions/{action}`,
    /// with the modal's input as the JSON body, then goes back to the page with the action's toast:
    /// `delete` under the related policy's `delete`, `detach` and `dissociate` under its `update`,
    /// and the host's actions under their own `authorize` and the related policy's `update`. An
    /// action that the manager's rows don't have is a `404`. A Precognition request, such as a
    /// wizard step's, validates the input and runs nothing (D29). An error of the action's own
    /// `handle` shows its message as a danger toast, as a resource's action's does. A
    /// [queued](crate::ActionDefinition::queued) action runs nothing here once the run is
    /// authorized and its input valid: the manager's job runs it, and the answer goes back at once.
    ///
    /// The toast offers what the related resource's own rows offer, under its whole slug: the
    /// Restore of a delete into its trash, and the Undo of an
    /// [undoable](crate::ActionDefinition::undoable) action. A related resource nested under
    /// another offers neither, since the undo's URL would name it without its parent record.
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
        let ran = manager
            .actions()
            .run_action(
                &user,
                &related_key,
                &action,
                input,
                version.as_deref(),
                &related,
                panel.writes.database_transactions,
            )
            .await;
        if Precognition::current().is_some() {
            return precognition::respond(ran);
        }
        let ran = match ran {
            Ok(mut result) if result.is_pending_queue() => {
                let (input, label) = result.take_pending_queue().unwrap_or_default();
                let queued = QueuedRun::record(&user, (&slug, &action, &label), related_key, version, input)
                    .managed(key, relation);
                manager.actions().queue_run(&user, queued).await?;
                return queued_response(&panel, &label, request.header("referer"));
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
                Notification::new(error.to_string()).status(Status::Danger).send()?;
                Ok(Redirect::back().into_response())
            }
            Err(error) => Err(error),
        }
    }
}

/// Whether a run's `error` shows as a danger toast on the page: a client error of the action's own,
/// rather than a refusal, a missing record, invalid input or a rate limit, as a resource's action's.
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

/// The actions of a manager's toolbar, which run on its selected records.
pub(crate) mod bulk_actions {
    use super::*;

    /// Runs a toolbar action on the selected related records, `POST .../relations/{relation}/bulk-actions/{action}`,
    /// with `{ "keys": [..], "versions": {..}, "input": {..} }`, or `{ "all": true }` for every
    /// record that the manager's search and filters in the query string match, then goes back with
    /// the toast that sums the run up and its outcome in the flash, as a resource's bulk action does.
    /// Each record is one of the owner's related records in the related resource's scope, and the
    /// action's own `authorize` and, for one that changes it, the related policy's `update` must
    /// allow it; the others are rejected. A [queued](crate::ActionDefinition::queued) action
    /// validates the input and counts the run here, then queues its run on the selected keys, under
    /// [`MAX_QUEUED_RECORDS`], and goes back at once.
    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        input: ValidRequest<BulkActionRun>,
    ) -> laravel::Result<Response> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let related = panel.related_resources(&*manager);
        let (run, request) = input.into_parts();
        if Precognition::current().is_some() {
            let validated = manager
                .actions()
                .run_bulk_action(
                    &user,
                    &action,
                    &[],
                    BTreeMap::new(),
                    run.input,
                    &related,
                    panel.writes.database_transactions,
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
        if refuses_all(&panel, &run, &definition)? {
            return Ok(Redirect::back().into_response());
        }
        let query = request.uri().query().unwrap_or_default();
        let max = match definition.queued {
            true => MAX_QUEUED_RECORDS,
            false => manager.schema().declared().table.max_selectable_records,
        };
        let Some(keys) = selected_up_to(&panel, &user, &*manager, (&run, max), query).await? else {
            return Ok(Redirect::back().into_response());
        };
        let versions = run.versions();
        if definition.queued {
            // As a resource's: a run on no record validates the input and counts the run.
            manager
                .actions()
                .run_bulk_action(
                    &user,
                    &action,
                    &[],
                    BTreeMap::new(),
                    run.input.clone(),
                    &related,
                    panel.writes.database_transactions,
                )
                .await?;
            let queued = QueuedRun::bulk(&user, (&slug, &action, &definition.label), keys, versions, run.input)
                .managed(key, relation);
            manager.actions().queue_run(&user, queued).await?;
            return queued_response(&panel, &definition.label, request.header("referer"));
        }
        let outcome = manager
            .actions()
            .run_bulk_action(
                &user,
                &action,
                &keys,
                versions,
                run.input,
                &related,
                panel.writes.database_transactions,
            )
            .await?;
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

/// The panel's resource of `manager`'s related records, which offers the Undo and the Restore of
/// the manager's runs under its whole slug: none when it is nested under another resource, whose
/// undo's URL would name it without its parent record.
fn undoing<'a, U: PanelUser>(panel: &'a AnyPanel<U>, manager: &dyn Resource<U>) -> Option<&'a dyn Resource<U>> {
    let related = panel.resource_of(manager.identity().model())?;
    related.identity().parent_model().is_none().then_some(&**related)
}

/// The header actions that link existing records to the owner: `attach` and `associate`.
pub(crate) mod links {
    use super::*;

    /// The options of a header action's modal's select of the records to link,
    /// `GET .../relations/{relation}/actions/{action}/fields/records/options?search=..`, as
    /// `[{ "value", "label" }]`: the records of the related resource's scope that the owner isn't
    /// related to yet, whose title contains the search. Any other field is a `404`.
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

    /// Runs a header action that links the records that its modal chose, `{ "records": [key, ..] }`,
    /// to the owner, `POST .../relations/{relation}/actions/{action}`, then goes back to the page. An
    /// attach takes the values of the manager's `join_row_form` beside the records. No record, or one
    /// that the action may not link, is a `422`. A Precognition request finds and authorizes each
    /// record as the run does, and links nothing (D29).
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
        let linked = manager
            .link(&user, &action, &keys, &input, panel.writes.database_transactions)
            .await;
        if Precognition::current().is_some() {
            return precognition::respond(linked);
        }
        respond(&panel, linked, panel.trans(message, &[]), |_| Redirect::back())
    }
}

/// The live fields of a manager's create and edit forms.
pub(crate) mod form_states {
    use super::*;
    use crate::form::update_state;
    use crate::http::handlers::form_states::{FormStateUpdate, Save};

    /// Runs the `after_state_updated` of a live field of a manager's create or edit modal,
    /// `POST .../relations/{relation}/form-state`, and answers as a resource's form does (see
    /// `form_states::store`). It is authorized as the modal's save is, and writes nothing: the
    /// manager is bound as for the save, and the create modal needs the header's `CreateAction`,
    /// which the related policy's `create` offers, and the edit modal the rows' `EditAction` and the
    /// related policy's `update` of the related record whose route key is `key`, within the related
    /// resource's scope, whose form no `form_locked` locks. The fields' `visible_for` and
    /// `editable_for` decide the rest.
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
                    .locked_form
                    .is_some()
                {
                    return Err(laravel::abort(403));
                }
                Operation::Edit
            }
            (Save::Update, None) => return Err(laravel::abort(404)),
        };
        let (_, access) = manager.schema().form_for(&user).await?;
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

/// The value of `name` in a request's query string, such as its `search`, when it has one.
fn query_value(request: &Request, name: &str) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// The options of a select of a manager's form that loads them,
/// `GET .../relations/{relation}/fields/{field}/options`, as a resource's form's are (see
/// `field_options::index`): a relationship select's for its `?search=..`, and those of a select whose
/// options depend on other fields' for their `?parent=..` or `?parent[]=..`.
pub(crate) mod field_options {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, field))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<Vec<schema::SelectOption>>> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let (_, access) = manager.schema().form_for(&user).await?;
        if access.is_hidden(&field) {
            return Err(laravel::abort(403));
        }
        if !manager
            .identity()
            .relationships()
            .iter()
            .any(|(name, _)| *name == field)
        {
            return match manager
                .reads()
                .dependent_options(&field, crate::http::handlers::field_options::parent(&request))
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
        let Some(related) = panel.related(&user, &*manager, &field).await? else {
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
