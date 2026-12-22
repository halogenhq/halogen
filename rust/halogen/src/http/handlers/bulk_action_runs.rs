use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laravel::prelude::*;
use laravel::queue::BatchId;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::action::run::RunInput;
use crate::action::{
    BulkOutcome, BulkReason, MAX_QUEUED_RECORDS, Outcome, QueuedRun, RecordOutcome, Selection, undo, version_text,
};
use crate::broadcast::gathered;
use crate::http::precognition::{self, Precognition};
use crate::i18n::Label;
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::resource::pages::refuse_read_only;
use crate::resource::{RunsOn, TableQuery};
use crate::schema::{ActionItem, BuiltinActionName, Status};
use crate::tenancy::Segments;
use crate::{ActionResult, Notification, NotificationAction, Panel, Resource};
use crate::{PanelId, PanelUser};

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
    pub(super) fn selection(&self) -> laravel::Result<Selection> {
        match (self.all, &self.keys, &self.except, &self.versions) {
            (true, None, except, None) => Ok(Selection::All {
                except: except.clone().unwrap_or_default(),
            }),
            (false, keys, None, _) => Ok(Selection::Keys(keys.clone().unwrap_or_default())),
            _ => Err(laravel::abort(400)),
        }
    }

    pub(super) fn versions(&self) -> BTreeMap<String, String> {
        self.versions
            .iter()
            .flatten()
            .map(|(key, version)| (key.clone(), version_text(version)))
            .collect()
    }
}

pub(super) async fn selected_up_to<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    (selection, max): (&Selection, u64),
    query: &str,
) -> laravel::Result<Option<Vec<String>>> {
    let keys = selection.resolve(resource, user, TableQuery::parse(query), max).await?;
    if keys.is_none() {
        Notification::new(panel.trans("bulk_actions.too_many", &[("max", &max)]))
            .status(Status::Danger)
            .send()?;
    }
    Ok(keys)
}

// Each record is authorized on its own, and one that the action doesn't allow is rejected without failing the
// selection. A Precognition request (D29) runs nothing.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    input: ValidRequest<BulkActionRun>,
) -> laravel::Result<Response> {
    let resource = &panel.list_at(&user, &slug).await?;
    boxed(|| run(&panel, &user, resource, &action, input)).await
}

async fn run<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    action: &str,
    input: ValidRequest<BulkActionRun>,
) -> laravel::Result<Response> {
    refuse_read_only(&**resource, user, action, RunsOn::Selection).await?;
    let table = resource.schema().declared().table;
    let (run, request) = input.into_parts();
    if let Some(check) = Precognition::current() {
        let validated = resource
            .actions()
            .run_bulk_action(
                user,
                action,
                &[],
                BTreeMap::new(),
                RunInput::sent(run.input, Some(check)),
            )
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
    if refuses_all(panel, &selection, &definition)? {
        return Ok(Redirect::back().into_response());
    }
    let query = request.uri().query().unwrap_or_default();
    let max = if definition.queued {
        MAX_QUEUED_RECORDS
    } else {
        table.max_selectable_records
    };
    let Some(keys) = selected_up_to(panel, user, &**resource, (&selection, max), query).await? else {
        return Ok(Redirect::back().into_response());
    };
    let versions = run.versions();
    if definition.queued {
        // A run on no record validates the input and counts the run against the rate limit; the
        // queue's jobs then run it on the selected records, which the selection freezes.
        resource
            .actions()
            .run_bulk_action(user, action, &[], BTreeMap::new(), RunInput::new(run.input.clone()))
            .await?;
        let slug = resource.identity().slug();
        let queued = QueuedRun::bulk(user, (slug, action, &definition.label), keys, versions, run.input);
        let queued = resource.actions().queue_run(user, queued).await;
        return queued_response(panel, &definition.label, request.header("referer"), queued);
    }
    let actions = resource.actions();
    let outcome = gathered(actions.run_bulk_action(user, action, &keys, versions, RunInput::new(run.input))).await?;
    let undo = bulk_undo(panel, user, &**resource, action, &succeeded(&outcome)).await?;
    bulk_response(
        panel,
        action,
        &definition.label,
        outcome,
        undo,
        request.header("referer"),
    )
}

pub(crate) fn succeeded(outcome: &BulkOutcome) -> Vec<String> {
    outcome
        .records()
        .iter()
        .filter(|record| record.outcome == RecordOutcome::Succeeded)
        .map(|record| record.key.clone())
        .collect()
}

pub(crate) async fn bulk_undo<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    action: &str,
    ran: &[String],
) -> laravel::Result<Option<(NotificationAction, bool)>> {
    let slug = resource.identity().slug();
    Ok(if action == BuiltinActionName::Delete.as_str() {
        undo::offer_restore(panel, user, resource, slug, ran)
            .await?
            .map(|action| (action, true))
    } else {
        let ran: BTreeSet<&str> = ran.iter().map(String::as_str).collect();
        undo::offer(panel, user, resource, slug, |key| ran.contains(key))
            .await?
            .map(|action| (action, false))
    })
}

pub(super) fn queued_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    label: &str,
    referer: Option<&str>,
    queued: laravel::Result<BatchId>,
) -> laravel::Result<Response> {
    queued_result(panel, label, queued)?.respond(panel, referer)
}

// A run that another run of its action holds back is refused in a toast, on the page that asked for it.
pub(super) fn queued_result<U: PanelUser>(
    panel: &AnyPanel<U>,
    label: &str,
    queued: laravel::Result<BatchId>,
) -> laravel::Result<ActionResult> {
    let toast = match queued {
        Ok(_) => Notification::new(panel.trans("actions.queued.started", &[("label", &label)]))
            .body(panel.trans("actions.queued.started_body", &[]))
            .status(Status::Info),
        Err(error) if error.status() == StatusCode::CONFLICT => {
            Notification::new(laravel::errors::public_message(&error)).status(Status::Warning)
        }
        Err(error) => return Err(error),
    };
    Ok(ActionResult::notify(toast))
}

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

pub(super) fn bulk_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    action: &str,
    label: &str,
    mut outcome: BulkOutcome,
    undo: Option<(NotificationAction, bool)>,
    referer: Option<&str>,
) -> laravel::Result<Response> {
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

const NAMED_RECORDS: usize = 3;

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
            // The message ends the sentence that a policy's denial is.
            let reason = group.reason.as_deref().unwrap_or_default();
            let reason = reason.strip_suffix('.').unwrap_or(reason);
            panel.trans(key, &[("records", &records), ("reason", &reason)])
        })
        .collect();
    let notification = Notification::new(message).status(status);
    if reasons.is_empty() {
        notification
    } else {
        notification.body(reasons.join(" "))
    }
}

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
                except: Some(vec!["3".into()]),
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
