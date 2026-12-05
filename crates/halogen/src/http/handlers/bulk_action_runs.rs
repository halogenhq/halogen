use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::action::BulkOutcome;
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::resource::TableQuery;
use crate::schema::{ActionItem, BuiltinActionName, Status};
use crate::{Notification, Panel};

/// A run of a bulk action: on the route keys in `keys`, or with `all`, on every record that the
/// table's search and filters in the query string match, as the "select all" banner offers, with
/// the modal's `input`.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct BulkActionRun {
    #[serde(default)]
    keys: Vec<String>,
    #[serde(default)]
    all: bool,
    #[serde(default)]
    input: Map<String, Value>,
}

/// Runs a bulk action, `POST {panel}/{resource}/bulk-actions/{action}`, on the selected records,
/// then goes back with a toast that sums up the run. The panel's middleware authenticates the
/// request, and the resource authorizes each record, skipping those the action doesn't allow rather
/// than failing the whole selection. A selection of more records than the table's
/// `max_selectable_records` runs on none, and goes back with a danger toast (D12). An unknown
/// action is a `404`, and invalid input a `422` with the fields' errors.
///
/// A Precognition request (D29), from a wizard's "Next", validates the input once, whatever the
/// selection, and runs nothing: it answers `204` when the input is valid.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, action)): Params<(String, String)>,
    input: ValidRequest<BulkActionRun>,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let table = resource.schema().table;
    let max = table.max_selectable_records;
    let (run, request) = input.into_parts();
    let related = panel.related_resources(&**resource);
    if Precognition::current().is_some() {
        let validated = resource
            .run_bulk_action(&user, &action, &[], run.input, &related, panel.database_transactions)
            .await;
        return precognition::respond(validated);
    }
    let keys: Vec<String> = if run.all {
        let query = TableQuery::parse(request.uri().query().unwrap_or_default());
        resource.matching_keys(&user, query, max.saturating_add(1)).await?
    } else {
        run.keys.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
    };
    if keys.len() as u64 > max {
        Notification::new(panel.trans("bulk_actions.too_many", &[("max", &max)]))
            .status(Status::Danger)
            .send()?;
        return Ok(Redirect::back().into_response());
    }
    let outcome = resource
        .run_bulk_action(&user, &action, &keys, run.input, &related, panel.database_transactions)
        .await?;
    let label = table
        .toolbar_actions
        .into_iter()
        .flat_map(|item| match item {
            ActionItem::Action(candidate) => vec![*candidate],
            ActionItem::Group(group) => group.group,
        })
        .find_map(|candidate| (candidate.name == action).then_some(candidate.label))
        .unwrap_or_default();
    summary(&panel, &action, &label, outcome).send()?;
    Ok(Redirect::back().into_response())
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
