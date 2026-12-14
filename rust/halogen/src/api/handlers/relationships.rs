//! The records that a record's relation manager relates, `POST` and `DELETE
//! {api}/{resource}/{key}/relationships/{relation}`, which the resource's `ApiAccess` opens with
//! `relation_manager::<M>()`.

use std::collections::BTreeMap;

use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{Place, RouteParams, body};
use crate::action::{BulkOutcome, RecordOutcome};
use crate::ai::{Decision, Scope};
use crate::api::auth;
use crate::http::PanelUser;
use crate::http::handlers::relation_managers;
use crate::panel::AnyPanel;
use crate::relation_manager::{BoundRelation, LINKED, ManagerAction};
use crate::schema::{ActionItem, BuiltinActionName};
use crate::table::option_text;

/// Links the records whose keys the body's `keys` lists to the record that the path names, through
/// its relation manager's `AttachAction` or `AssociateAction`, whichever the manager offers the user,
/// with the values of its attach form's join row in `input`. Each record must be one that the
/// manager may link, and the manager is bound as the record's edit page binds it: the record's
/// `update` and the related resource's `view_any`, then the related policy on each record. It
/// answers `204`. A record that it can't link is a `422` at `/keys`, a join row's invalid value one
/// under `/input`, and a credential without `write` a `403`.
pub(crate) async fn store<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let (user, manager) = bound(panel, &request, place, &params).await?;
    let body = body(&mut request).await?;
    let keys = keys(&body)?;
    let input = match body.get("input") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(input)) => input.clone(),
        Some(_) => return Err(InvalidInput::new().with("input", "The input must be an object.").into()),
    };
    let link = linking(&*manager, &user).await?.ok_or_else(|| laravel::abort(403))?;
    manager
        .link(&user, link.name(), &keys, &input, panel.writes.database_transactions)
        .await
        .map_err(to_body)?;
    Ok(NoContent.into_response())
}

/// Unlinks the records whose keys the body's `keys` lists from the record that the path names,
/// through its relation manager's detach or dissociate, whichever the manager declares, whether or
/// not its header links records: its toolbar's on the selection or else its rows' on each record,
/// under the related policy, as the panel's tables run them. It answers what it did with each record,
/// as an action's run does: `{ "records": [..], "data": null }`. A manager that unlinks no record is
/// a `403`.
pub(crate) async fn destroy<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let (user, manager) = bound(panel, &request, place, &params).await?;
    let body = body(&mut request).await?;
    let keys = keys(&body)?;
    let table = manager.schema().declared().table;
    let declared = |items: &[ActionItem]| -> Vec<String> {
        items
            .iter()
            .flat_map(ActionItem::actions)
            .map(|action| action.name.clone())
            .collect()
    };
    let (toolbar, rows) = (declared(&table.toolbar_actions), declared(&table.record_actions));
    let unlink = [BuiltinActionName::Detach, BuiltinActionName::Dissociate]
        .into_iter()
        .map(BuiltinActionName::as_str)
        .find(|name| toolbar.iter().chain(&rows).any(|declared| declared == name))
        .ok_or_else(|| laravel::abort(403))?;
    let related = panel.related_resources(&*manager);
    let transactions = panel.writes.database_transactions;
    let actions = manager.actions();
    let in_toolbar = toolbar.iter().any(|declared| declared == unlink);
    let records = match in_toolbar {
        true => {
            let outcome = actions
                .run_bulk_action(
                    &user,
                    unlink,
                    &keys,
                    BTreeMap::new(),
                    Map::new(),
                    &related,
                    transactions,
                )
                .await?;
            outcome.to_schema().records
        }
        false => {
            let mut outcome = BulkOutcome::new(&keys);
            for key in &keys {
                let ran = actions
                    .run_action(&user, key, unlink, Map::new(), None, &related, transactions)
                    .await;
                let record = match ran {
                    Ok(_) => RecordOutcome::Succeeded,
                    Err(error) if error.status().is_client_error() => RecordOutcome::Rejected(Some(error.to_string())),
                    Err(error) => return Err(error),
                };
                outcome.set(key, None, record);
            }
            outcome.to_schema().records
        }
    };
    Ok(Json(json!({ "records": records, "data": null })).into_response())
}

/// The caller, and the relation manager that the path names, bound to its owner record as the
/// record's edit page binds it, once the resource's `ApiAccess` opens the manager and the credential
/// grants `write`.
async fn bound<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    request: &Request,
    place: &Place,
    params: &RouteParams,
) -> laravel::Result<(U, Box<dyn BoundRelation<U> + 'a>)> {
    let caller = auth::caller::<U>(request)?;
    let (key, relation) = (params.key()?, params.relation.as_deref().unwrap_or_default());
    let slug = place.whole_slug(params.parent_key.as_deref())?;
    let resource = panel.resource_at(&caller.user, &slug).await?;
    if !resource.schema().api_access().relation_managers().contains(&relation) {
        return Err(laravel::abort(404));
    }
    let resource_slug = resource.identity().slug();
    if !caller.grant.allows(Scope::Write, resource_slug) {
        let needed = caller.grant.needed(Scope::Write, resource_slug);
        auth::authorize(panel, request, Decision::InsufficientScope(needed))?;
    }
    let manager = relation_managers::bind(panel, &caller.user, &slug, key, relation).await?;
    Ok((caller.user.clone(), manager))
}

/// The header action that links records through `manager` for `user`: its attach, or its associate.
async fn linking<U: PanelUser>(manager: &dyn BoundRelation<U>, user: &U) -> laravel::Result<Option<ManagerAction>> {
    let offered = manager.header_actions_for(user).await?;
    let names: Vec<&str> = offered
        .iter()
        .flat_map(ActionItem::actions)
        .map(|action| action.name.as_str())
        .collect();
    Ok([ManagerAction::Attach, ManagerAction::Associate]
        .into_iter()
        .find(|action| names.contains(&action.name())))
}

/// The body's `keys`, at least one.
fn keys(body: &Map<String, Value>) -> laravel::Result<Vec<String>> {
    let keys: Vec<String> = match body.get("keys") {
        Some(Value::Array(keys)) => keys.iter().filter_map(option_text).collect(),
        _ => Vec::new(),
    };
    match keys.is_empty() {
        true => Err(InvalidInput::new()
            .with("keys", "Name the records by their keys.")
            .into()),
        false => Ok(keys),
    }
}

/// A link's invalid input as the body has it: the records that it can't link under `keys`, and the
/// join row's values under `input`.
fn to_body(error: laravel::Error) -> laravel::Error {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error;
    };
    let mut moved = InvalidInput::new();
    for (key, messages) in invalid.errors() {
        let key = match key.as_str() {
            LINKED => "keys".to_owned(),
            "" => String::new(),
            field => format!("input.{field}"),
        };
        for message in messages {
            moved.add(key.clone(), message.clone());
        }
    }
    moved.into()
}
