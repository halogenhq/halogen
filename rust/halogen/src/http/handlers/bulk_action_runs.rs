use std::collections::{BTreeMap, BTreeSet};

use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::action::{
    BulkOutcome, BulkReason, MAX_QUEUED_RECORDS, Outcome, QueuedRun, RecordOutcome, Selection, undo, version_text,
};
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::resource::TableQuery;
use crate::schema::{ActionItem, BuiltinActionName, Status};
use crate::tenancy::Segments;
use crate::{ActionResult, Notification, NotificationAction, Panel, Resource};

/// A run of a bulk action: on the route keys in `keys`, or with `all`, on every record that the
/// table's search, filters and tab in the query string match but those in `except`, as the "select
/// all" banner offers, with the modal's `input`. `versions` holds the selected rows' versions as
/// the list showed them, by route key, for an action that requires them. [`selection`](Self::selection)
/// refuses a body that mixes the two.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub(crate) struct BulkActionRun {
    #[serde(default)]
    keys: Option<Vec<String>>,
    #[serde(default)]
    all: bool,
    #[serde(default)]
    except: Option<Vec<String>>,
    #[serde(default)]
    versions: Option<BTreeMap<String, Value>>,
    #[serde(default)]
    pub(super) input: Map<String, Value>,
}

impl BulkActionRun {
    /// The records that the run selects: a `400` for a body that names some records and every one,
    /// which says nothing sure about what to run on.
    pub(super) fn selection(&self) -> laravel::Result<Selection> {
        match (self.all, &self.keys, &self.except, &self.versions) {
            (true, None, except, None) => Ok(Selection::All {
                except: except.clone().unwrap_or_default(),
            }),
            (false, keys, None, _) => Ok(Selection::Keys(keys.clone().unwrap_or_default())),
            _ => Err(laravel::abort(400)),
        }
    }

    /// The selected rows' versions, as text.
    pub(super) fn versions(&self) -> BTreeMap<String, String> {
        self.versions
            .iter()
            .flatten()
            .map(|(key, version)| (key.clone(), version_text(version)))
            .collect()
    }
}

/// The route keys of the records of `resource` that `selection` resolves to with the table's search,
/// filters and tab in `query`. None when they are more than `max`, the table's
/// `max_selectable_records` or [`MAX_QUEUED_RECORDS`] for a queued action's run, which a danger toast
/// then tells (D12).
pub(super) async fn selected_up_to<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    (selection, max): (&Selection, u64),
    query: &str,
) -> laravel::Result<Option<Vec<String>>> {
    let keys = selection
        .resolve_up_to(resource, user, TableQuery::parse(query), max)
        .await?;
    if keys.is_none() {
        Notification::new(panel.trans("bulk_actions.too_many", &[("max", &max)]))
            .status(Status::Danger)
            .send()?;
    }
    Ok(keys)
}

/// Runs a bulk action, `POST {panel}/{resource}/bulk-actions/{action}`, on the selected records,
/// then goes back with a toast that sums up the run, and the run's outcome on each selected record
/// in the flash's `bulkOutcome`. The panel's middleware authenticates the request, and the resource
/// authorizes each record, rejecting those the action doesn't allow rather than failing the whole
/// selection. A bulk collection action's own result, its toast and the page it leads to, stands in
/// for the summary. A selection of more records than the table's `max_selectable_records` runs on
/// none, and goes back with a danger toast (D12), as does `all` for an action that requires the
/// rows' versions, which only the rows on the page carry. An unknown action is a `404`, a selection
/// of some records and every one a `400`, and invalid input a `422` with the fields' errors.
///
/// A [queued](crate::ActionDefinition::queued) action validates the input and counts the run here,
/// then queues its run on the selected keys, frozen as they resolve now, and goes back at once with
/// a toast that says so (see [`crate::action::QueuedRun`]).
///
/// A Precognition request (D29), from a wizard's "Next", validates the input once, whatever the
/// selection, and runs nothing: it answers `204` when the input is valid.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    input: ValidRequest<BulkActionRun>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    crate::resource::pages::refuse_read_only(&**resource, &user, &action, crate::resource::pages::Run::Selection)
        .await?;
    let table = resource.schema().declared().table;
    let (run, request) = input.into_parts();
    let related = panel.related_resources(&**resource);
    if Precognition::current().is_some() {
        let validated = resource
            .actions()
            .run_bulk_action(&user, &action, &[], BTreeMap::new(), run.input, &related)
            .await;
        return precognition::respond(validated);
    }
    let Some(definition) = table
        .toolbar_actions
        .iter()
        .flat_map(ActionItem::actions)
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
    let max = match definition.queued {
        true => MAX_QUEUED_RECORDS,
        false => table.max_selectable_records,
    };
    let Some(keys) = selected_up_to(&panel, &user, &**resource, (&selection, max), query).await? else {
        return Ok(Redirect::back().into_response());
    };
    let versions = run.versions();
    if definition.queued {
        // A run on no record validates the input and counts the run against the rate limit; the
        // queue's jobs then run it on the selected records, which the selection freezes.
        resource
            .actions()
            .run_bulk_action(&user, &action, &[], BTreeMap::new(), run.input.clone(), &related)
            .await?;
        let queued = QueuedRun::bulk(&user, (&slug, &action, &definition.label), keys, versions, run.input);
        resource.actions().queue_run(&user, queued).await?;
        return queued_response(&panel, &definition.label, request.header("referer"));
    }
    let outcome = resource
        .actions()
        .run_bulk_action(&user, &action, &keys, versions, run.input, &related)
        .await?;
    let undo = bulk_undo(&panel, &user, &**resource, &action, &succeeded(&outcome)).await?;
    bulk_response(
        &panel,
        &action,
        &definition.label,
        outcome,
        undo,
        request.header("referer"),
    )
}

/// The route keys of the records that a bulk action's run ran on.
pub(super) fn succeeded(outcome: &BulkOutcome) -> Vec<String> {
    outcome
        .records()
        .iter()
        .filter(|record| record.outcome == RecordOutcome::Succeeded)
        .map(|record| record.key.clone())
        .collect()
}

/// What the toast of a run of the bulk action named `action` on the records of `resource` whose
/// route keys are `ran` offers under it, and whether it keeps the toast until the user closes it: a
/// delete on a resource that soft-deletes its records is undone by restoring them, and an undoable
/// action's run by putting back what it changed. The undo names the resource by its whole slug,
/// under its cluster's path too, as its write events do.
pub(super) async fn bulk_undo<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    action: &str,
    ran: &[String],
) -> laravel::Result<Option<(NotificationAction, bool)>> {
    let slug = resource.identity().slug();
    Ok(match action == BuiltinActionName::Delete.as_str() {
        true => undo::offer_restore(panel, user, resource, slug, ran)
            .await?
            .map(|action| (action, true)),
        false => {
            let ran: BTreeSet<&str> = ran.iter().map(String::as_str).collect();
            undo::offer(panel, user, resource, slug, |key| ran.contains(key))
                .await?
                .map(|action| (action, false))
        }
    })
}

/// Goes back from a request that queued the action labelled `label`, with a toast that says it runs
/// in the background and that a notification follows. The pages show its progress from then on.
pub(super) fn queued_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    label: &str,
    referer: Option<&str>,
) -> laravel::Result<Response> {
    ActionResult::notify(
        Notification::new(panel.trans("actions.queued.started", &[("label", &label)]))
            .body(panel.trans("actions.queued.started_body", &[]))
            .status(Status::Info),
    )
    .respond(panel, referer)
}

/// Refuses a run on every record of an action that requires the rows' versions, `definition`, with a
/// danger toast: the records that the selection matches beyond the page carry none.
pub(super) fn refuses_all<U: PanelUser>(
    panel: &AnyPanel<U>,
    selection: &Selection,
    definition: &crate::schema::Action,
) -> laravel::Result<bool> {
    if !(matches!(selection, Selection::All { .. }) && definition.requires_version) {
        return Ok(false);
    }
    Notification::new(panel.trans("bulk_actions.requires_selection", &[]))
        .status(Status::Danger)
        .send()?;
    Ok(true)
}

/// Goes back from a run of the bulk action named `action`, labelled `label`, with its toast, the
/// action's own result or else the summary of `outcome`, with `undo` under it, which keeps the toast
/// until the user closes it when it says so, and `outcome` itself in the flash.
pub(super) fn bulk_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    action: &str,
    label: &str,
    mut outcome: BulkOutcome,
    undo: Option<(NotificationAction, bool)>,
    referer: Option<&str>,
) -> laravel::Result<Response> {
    // Flashing fails only without Inertia's middleware, where no page follows.
    let _ = inertia::flash("bulkOutcome", outcome.to_schema());
    let result = outcome
        .result
        .take()
        .unwrap_or_else(ActionResult::none)
        .or_notify(|| summary(panel, action, label, &outcome));
    match undo {
        Some((undo, true)) => result.with_undo_action(undo, panel),
        Some((undo, false)) => result.with_toast_action(undo, panel),
        None => result,
    }
    .respond(panel, referer)
}

/// How many titles the toast's body names in one of its groups, before "and 2 more".
const NAMED_RECORDS: usize = 3;

/// The toast of a run of the bulk action named `action`: how many records it ran on, and how many it
/// didn't, or the action's own title for either, with the records that it rejected, failed on or
/// didn't attempt in its body, grouped by reason and named by their titles. It is a success when it
/// ran on every record, a warning when it ran on some, and a danger when it ran on none.
pub(crate) fn summary<U: PanelUser>(
    panel: &AnyPanel<U>,
    action: &str,
    label: &str,
    outcome: &BulkOutcome,
) -> Notification {
    let (succeeded, unprocessed) = (outcome.succeeded(), outcome.unprocessed());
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
        .reasons()
        .iter()
        .map(|group| {
            let records = records(panel, group);
            let key = match (group.outcome, group.reason.is_some()) {
                (Outcome::Failed, false) => "bulk_actions.failed",
                (Outcome::Failed, true) => "bulk_actions.failed_because",
                (Outcome::NotAttempted, false) => "bulk_actions.not_attempted",
                (Outcome::NotAttempted, true) => "bulk_actions.not_attempted_because",
                (_, false) => "bulk_actions.skipped",
                (_, true) => "bulk_actions.skipped_because",
            };
            let reason = group.reason.as_deref().unwrap_or_default();
            panel.trans(key, &[("records", &records), ("reason", &reason)])
        })
        .collect();
    let notification = Notification::new(message).status(status);
    match reasons.is_empty() {
        true => notification,
        false => notification.body(reasons.join(" ")),
    }
}

/// The records of `group`, as its line of the toast names them: their titles, up to
/// [`NAMED_RECORDS`] and how many more, or their count when the run didn't find each one's title.
fn records<U: PanelUser>(panel: &AnyPanel<U>, group: &BulkReason) -> String {
    if group.titles.len() as u64 != group.count {
        return group.count.to_string();
    }
    let named = group
        .titles
        .iter()
        .take(NAMED_RECORDS)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match group.titles.len().checked_sub(NAMED_RECORDS) {
        Some(more) if more > 0 => panel.trans("bulk_actions.records_and_more", &[("records", &named), ("more", &more)]),
        _ => named,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::props::{BulkSelection, RecordVersions};

    #[test]
    fn a_run_reads_the_contracts_body() {
        let keys = crate::schema::props::BulkActionRun {
            selection: BulkSelection::Keys {
                keys: vec!["4".into(), "7".into()],
                versions: Some(RecordVersions([("4".to_owned(), json!(2))].into())),
            },
            input: json!({ "reason": "spam" }).as_object().unwrap().clone(),
        };
        let run: BulkActionRun = serde_json::from_value(serde_json::to_value(keys).unwrap()).unwrap();
        assert_eq!(
            run.selection().unwrap(),
            Selection::Keys(vec!["4".to_owned(), "7".to_owned()])
        );
        assert_eq!(run.versions()["4"], "2");
        assert_eq!(run.input["reason"], json!("spam"));
        let all = crate::schema::props::BulkActionRun {
            selection: BulkSelection::All {
                all: true,
                except: vec!["3".into()],
            },
            input: Map::new(),
        };
        let run: BulkActionRun = serde_json::from_value(serde_json::to_value(all).unwrap()).unwrap();
        assert_eq!(
            run.selection().unwrap(),
            Selection::All {
                except: vec!["3".to_owned()]
            }
        );
    }

    #[test]
    fn a_run_on_some_records_and_every_one_is_refused() {
        for body in [
            json!({ "keys": ["4"], "all": true, "except": ["3"] }),
            json!({ "keys": [], "all": true, "except": [] }),
            json!({ "keys": ["4"], "except": ["3"] }),
            json!({ "all": true, "except": [], "versions": { "4": 2 } }),
        ] {
            let run: BulkActionRun = serde_json::from_value(body.clone()).unwrap();
            assert_eq!(run.selection().unwrap_err().status(), StatusCode::BAD_REQUEST, "{body}");
        }
    }
}
