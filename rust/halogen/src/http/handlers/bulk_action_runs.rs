use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::prelude::*;
use laravel::queue::BatchId;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::action_runs::{DOWNLOAD_LIFETIME_MINUTES, PendingDownload};
use crate::action::files::{RanAt, keep_files};
use crate::action::run::RunInput;
use crate::action::{BulkOutcome, MAX_QUEUED_RECORDS, QueuedRun, Selection, undo};
use crate::broadcast::gathered;
use crate::http::precognition::{self, Precognition};
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::resource::pages::{refuse_read_only, table_schema};
use crate::resource::{RunsOn, TableQuery, UnreadQuery};
use crate::schema::{self, ActionItem, Status};
use crate::tenancy::Segments;
use crate::version::{ExpectedVersion, VersionMissing};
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
    versions: Option<BTreeMap<String, String>>,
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

    // Whether the run of `action` names no versions where it needs them.
    pub(super) fn misses_versions<U>(&self, resource: &dyn Resource<U>, action: &schema::Action) -> bool {
        action.requires_version && self.versions.is_none() && resource.schema().has_version_check()
    }

    pub(super) fn versions(&self) -> BTreeMap<String, ExpectedVersion> {
        self.versions
            .iter()
            .flatten()
            .map(|(key, version)| (key.clone(), ExpectedVersion::named(version, key)))
            .collect()
    }
}

// None for a run that a toast on the page refuses: of too many records, or of every one that a query matches which the
// list doesn't read whole, since the part left out would widen it to records that the user didn't select.
pub(super) async fn selected_up_to<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    (selection, max): (&Selection, u64),
    query: &str,
) -> laravel::Result<Option<Vec<String>>> {
    let refuse = |message: String| Notification::new(message).status(Status::Danger).send();
    let query = match selection {
        Selection::Keys(_) => TableQuery::default(),
        Selection::All { .. } => {
            let Some(mut asked) = TableQuery::parse_whole(query) else {
                refuse(panel.trans("bulk_actions.stale_list", &[]))?;
                return Ok(None);
            };
            asked.apply_filter_defaults(&table_schema(resource, Some(user)).await?, query);
            asked
        }
    };
    let keys = match selection.resolve(resource, user, query, max).await {
        Err(error) if error.downcast_ref::<UnreadQuery>().is_some() => {
            refuse(panel.trans("bulk_actions.stale_list", &[]))?;
            return Ok(None);
        }
        keys => keys?,
    };
    if keys.is_none() {
        refuse(panel.trans("bulk_actions.too_many", &[("max", &max)]))?;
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
    boxed(|| run(&panel, &user, (&slug, resource), &action, input)).await
}

async fn run<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    (path, resource): (&str, &Arc<dyn Resource<U>>),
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
    if run.misses_versions(&**resource, &definition) {
        // A selection that the user may not run it on is a 403 first.
        resource.actions().check_bulk_action(user, action, &[]).await?;
        return Err(VersionMissing::error());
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
        return queued_response(panel, request.header("referer"), queued);
    }
    let actions = resource.actions();
    let sent = versions.clone();
    keep_files(false);
    let mut outcome =
        gathered(actions.run_bulk_action(user, action, &keys, versions, RunInput::new(run.input))).await?;
    if let Some(input) = outcome.result.as_mut().and_then(ActionResult::take_pending_download) {
        let keys = outcome.succeeded_keys();
        if keys.is_empty() || outcome.unprocessed() > 0 {
            outcome.summary(panel, action, &definition.label).send()?;
        }
        if keys.is_empty() {
            return Ok(Redirect::back().into_response());
        }
        let pending = PendingDownload {
            path: format!("{path}/bulk-actions"),
            action: action.to_owned(),
            input,
            keys,
            versions: sent,
            ..PendingDownload::default()
        };
        let token = pending.keep(user).await?;
        let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
        let params = crate::tenancy::with_tenant([("resource", path.to_owned()), ("token", token)]);
        let link = laravel::url::temporary_signed_route(downloads::show::<U, I>, lifetime, params)?;
        return Ok(laravel::inertia::location(link)?.into_response());
    }
    let undo = undo::offer_bulk(panel, user, &**resource, action, &outcome.succeeded_keys()).await?;
    let outcome = with_file(panel, user, (RanAt::resource(path), action), outcome).await?;
    bulk_response(
        panel,
        action,
        &definition.label,
        outcome,
        undo,
        request.header("referer"),
    )
}

pub(crate) mod downloads {
    use super::*;
    use crate::action::start_download;
    use crate::http::handlers::page_action_runs::respond_file;

    // Each record is asked again, and one that the action doesn't take keeps the others from the file.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, token))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let pending = PendingDownload::claim(&user, &format!("{slug}/bulk-actions"), &token).await?;
        let resource = &panel.list_at(&user, &slug).await?;
        let (actions, input) = (resource.actions(), RunInput::new(pending.input));
        start_download();
        let run = actions.run_bulk_action(&user, &pending.action, &pending.keys, pending.versions, input);
        let outcome = gathered(run).await?;
        if outcome.unprocessed() > 0 {
            let table = resource.schema().declared().table;
            let label = table
                .toolbar_actions
                .iter()
                .flat_map(ActionItem::actions)
                .find(|action| action.name == pending.action)
                .map(|action| action.label.clone())
                .unwrap_or_default();
            outcome.summary(&panel, &pending.action, &label).send()?;
            return Ok(Redirect::back().into_response());
        }
        respond_file(&*panel, Ok(outcome.result.unwrap_or_else(ActionResult::none)))
    }
}

pub(super) fn queued_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    referer: Option<&str>,
    queued: laravel::Result<BatchId>,
) -> laravel::Result<Response> {
    queued_result(queued)?.respond(panel, referer)
}

// The page that follows has the run. One that another run of its action holds back is refused in a toast.
pub(super) fn queued_result(queued: laravel::Result<BatchId>) -> laravel::Result<ActionResult> {
    match queued {
        Ok(_) => Ok(ActionResult::none()),
        Err(error) if error.status() == StatusCode::CONFLICT => {
            let refused = Notification::new(laravel::errors::public_message(&error)).status(Status::Warning);
            Ok(ActionResult::notify(refused))
        }
        Err(error) => Err(error),
    }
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

pub(super) async fn with_file<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    ran_at: (RanAt, &str),
    mut outcome: BulkOutcome,
) -> laravel::Result<BulkOutcome> {
    if let Some(result) = outcome.result.take() {
        outcome.result = Some(result.with_file(panel, user, ran_at).await?);
    }
    Ok(outcome)
}

pub(super) fn bulk_response<U: PanelUser>(
    panel: &AnyPanel<U>,
    action: &str,
    label: &str,
    mut outcome: BulkOutcome,
    undo: Option<(NotificationAction, bool)>,
    referer: Option<&str>,
) -> laravel::Result<Response> {
    let result = outcome.result.take().unwrap_or_else(ActionResult::none);
    // A file and revealed values show no toast, unless they lack some of the records.
    let result = if (result.has_file() || result.has_revealed()) && outcome.unprocessed() == 0 {
        result
    } else {
        result.or_notify(|| outcome.summary(panel, action, label))
    };
    match undo {
        Some((undo, true)) => result.with_undo_action(undo, panel),
        Some((undo, false)) => result.with_toast_action(undo, panel),
        None => result,
    }
    .respond(panel, referer)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::props::{BulkSelection, RecordVersions};
    use crate::version::etag;

    #[test]
    fn a_run_reads_the_contracts_body() {
        let keys = crate::schema::props::BulkActionRun {
            selection: BulkSelection::Keys {
                keys: vec!["4".into(), "7".into()],
                versions: Some(RecordVersions([("4".to_owned(), etag("4", &json!(2)))].into())),
            },
            input: json!({ "reason": "spam" }).as_object().unwrap().clone(),
        };
        let run: BulkActionRun = serde_json::from_value(serde_json::to_value(keys).unwrap()).unwrap();
        assert_eq!(
            run.selection().unwrap(),
            Selection::Keys(vec!["4".to_owned(), "7".to_owned()])
        );
        assert_eq!(run.versions()["4"], ExpectedVersion::Read(json!(2)));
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
            json!({ "all": true, "except": [], "versions": { "4": "*" } }),
        ] {
            let run: BulkActionRun = serde_json::from_value(body.clone()).unwrap();
            assert_eq!(run.selection().unwrap_err().status(), StatusCode::BAD_REQUEST, "{body}");
        }
    }
}
