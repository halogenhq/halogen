use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::action::{BulkOutcome, Run, check_relationships};
use crate::http::PanelUser;
use crate::schema::{ActionItem, BuiltinActionName, Status};
use crate::{Notification, Panel, TableQuery};

/// The most records one bulk action runs on, whether listed in `keys` or matched with `all` (D12).
const MAX_BULK_RECORDS: u64 = 1000;

/// A run of a bulk action: on the route keys in `keys`, or with `all`, on every record that the
/// table's search and filters in the query string match, as the "select all" banner offers, with
/// the modal's `input`.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct BulkActionRun {
    #[serde(default)]
    #[validate(max_items(1000))]
    keys: Vec<String>,
    #[serde(default)]
    all: bool,
    #[serde(default)]
    input: Map<String, Value>,
}

/// Runs a bulk action, `POST {panel}/{resource}/bulk-actions/{action}`, on the selected records,
/// then goes back with a toast that sums up the run. The panel's middleware authenticates the
/// request, and the resource authorizes each record, skipping those the action doesn't allow rather
/// than failing the whole selection. An unknown action is a `404`, and invalid input a `422` with the
/// fields' errors.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, action)): Params<(String, String)>,
    input: ValidRequest<BulkActionRun>,
) -> laravel::Result<Redirect> {
    let resource = panel.find(&slug)?;
    let (run, request) = input.into_parts();
    let related = panel.related_resources(&**resource);
    check_relationships(&**resource, &user, Run::Bulk, &action, &run.input, &related).await?;
    let keys = if run.all {
        let query = TableQuery::parse(request.uri().query().unwrap_or_default());
        let keys = resource.matching_keys(&user, query, MAX_BULK_RECORDS + 1).await?;
        if keys.len() as u64 > MAX_BULK_RECORDS {
            Notification::new(panel.trans("bulk_actions.too_many", &[("max", &MAX_BULK_RECORDS)]))
                .status(Status::Danger)
                .send()?;
            return Ok(Redirect::back());
        }
        keys
    } else {
        run.keys.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
    };
    let outcome = resource
        .run_bulk_action(&user, &action, &keys, run.input, panel.database_transactions)
        .await?;
    let label = resource
        .schema()
        .table
        .toolbar_actions
        .into_iter()
        .find_map(|item| match item {
            ActionItem::Action(candidate) if candidate.name == action => Some(candidate.label),
            _ => None,
        })
        .unwrap_or_default();
    summary(&panel, &action, &label, outcome).send()?;
    Ok(Redirect::back())
}

/// The toast of a run of the bulk action named `action`: how many records it ran on, and how many
/// it skipped or failed on. It is a success when it ran on every record, a warning when it ran on
/// some, and a danger when it ran on none.
fn summary<U: PanelUser>(panel: &Panel<U>, action: &str, label: &str, outcome: BulkOutcome) -> Notification {
    let (succeeded, unprocessed) = (outcome.succeeded, outcome.unprocessed());
    let message = match (action == BuiltinActionName::Delete.as_str(), unprocessed) {
        (true, 0) => panel.trans("bulk_actions.deleted", &[("deleted", &succeeded)]),
        (true, _) => panel.trans(
            "bulk_actions.deleted_and_skipped",
            &[("deleted", &succeeded), ("skipped", &unprocessed)],
        ),
        (false, 0) => panel.trans("bulk_actions.ran", &[("label", &label), ("count", &succeeded)]),
        (false, _) => panel.trans(
            "bulk_actions.ran_and_skipped",
            &[("label", &label), ("count", &succeeded), ("skipped", &unprocessed)],
        ),
    };
    let status = match (succeeded, unprocessed) {
        (_, 0) => Status::Success,
        (0, _) => Status::Danger,
        _ => Status::Warning,
    };
    Notification::new(message).status(status)
}
