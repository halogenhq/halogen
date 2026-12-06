use std::collections::BTreeSet;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::action::BulkOutcome;
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::i18n::Label;
use crate::resource::TableQuery;
use crate::schema::{ActionItem, BuiltinActionName, Status};
use crate::{ActionResult, Notification, Panel, Resource};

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
    pub(super) input: Map<String, Value>,
}

/// The route keys of the records of `resource` that `run` selects: its `keys`, or with `all`, those of
/// every record that the table's search and filters in `query` match. None when they are more than
/// the table's `max_selectable_records`, which a danger toast then tells (D12).
pub(super) async fn selected_keys<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    run: &BulkActionRun,
    query: &str,
) -> laravel::Result<Option<Vec<String>>> {
    let max = resource.schema().table.max_selectable_records;
    let keys: Vec<String> = if run.all {
        resource
            .matching_keys(user, TableQuery::parse(query), max.saturating_add(1))
            .await?
    } else {
        run.keys.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect()
    };
    if keys.len() as u64 > max {
        Notification::new(panel.trans("bulk_actions.too_many", &[("max", &max)]))
            .status(Status::Danger)
            .send()?;
        return Ok(None);
    }
    Ok(Some(keys))
}

/// Runs a bulk action, `POST {panel}/{resource}/bulk-actions/{action}`, on the selected records,
/// then goes back with a toast that sums up the run. The panel's middleware authenticates the
/// request, and the resource authorizes each record, skipping those the action doesn't allow rather
/// than failing the whole selection. A bulk collection action's own result, its toast and the page
/// it leads to, stands in for the summary. A selection of more records than the table's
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
    let (run, request) = input.into_parts();
    let related = panel.related_resources(&**resource);
    if Precognition::current().is_some() {
        let validated = resource
            .run_bulk_action(&user, &action, &[], run.input, &related, panel.database_transactions)
            .await;
        return precognition::respond(validated);
    }
    let query = request.uri().query().unwrap_or_default();
    let Some(keys) = selected_keys(&panel, &user, &**resource, &run, query).await? else {
        return Ok(Redirect::back().into_response());
    };
    let mut outcome = resource
        .run_bulk_action(&user, &action, &keys, run.input, &related, panel.database_transactions)
        .await?;
    let label = table
        .toolbar_actions
        .iter()
        .flat_map(ActionItem::actions)
        .find_map(|candidate| (candidate.name == action).then(|| candidate.label.clone()))
        .unwrap_or_default();
    let result = outcome.result.take().unwrap_or_else(ActionResult::none);
    result
        .or_notify(|| summary(&panel, &action, &label, outcome))
        .respond(request.header("referer"))
}

/// The toast of a run of the bulk action named `action`: how many records it ran on, and how many
/// it skipped or failed on, or the action's own title for either, with the records that each
/// [`Skip`](crate::Skip) and [`Fail`](crate::Fail) reason held back in its body. It is a success when
/// it ran on every record, a warning when it ran on some, and a danger when it ran on none.
pub(super) fn summary<U: PanelUser>(panel: &Panel<U>, action: &str, label: &str, outcome: BulkOutcome) -> Notification {
    let (succeeded, unprocessed) = (outcome.succeeded, outcome.unprocessed());
    let title = match unprocessed {
        0 => outcome.titles.success.as_ref(),
        _ => outcome.titles.failure.as_ref(),
    };
    let message = match (action == BuiltinActionName::Delete.as_str(), unprocessed) {
        _ if title.is_some() => title.map(Label::text).unwrap_or_default(),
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
    let reasons: Vec<String> = outcome
        .reasons
        .iter()
        .map(|held| {
            let key = match held.failed {
                true => "bulk_actions.failed_because",
                false => "bulk_actions.skipped_because",
            };
            panel.trans(key, &[("count", &held.count), ("reason", &held.reason)])
        })
        .collect();
    let notification = Notification::new(message).status(status);
    match reasons.is_empty() {
        true => notification,
        false => notification.body(reasons.join(" ")),
    }
}
