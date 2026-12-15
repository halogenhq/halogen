use std::sync::Arc;

use laravel::inertia;
use laravel::prelude::*;
use laravel::{cache, url};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::PanelId;
use crate::action::{QueuedRun, undo};
use crate::export::owner;
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::panel::AnyPanel;
use crate::schema::{BuiltinActionName, Status};
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};

/// How long the link to a download action's file works, once.
const DOWNLOAD_LIFETIME_MINUTES: i64 = 5;

/// A download action's run that a user checked and hasn't downloaded yet, which its one-time link
/// names.
#[derive(Serialize, Deserialize)]
struct PendingDownload {
    owner: String,
    resource: String,
    key: String,
    action: String,
    input: Map<String, Value>,
    version: Option<String>,
}

/// Runs a record action, `POST {panel}/{resource}/{key}/actions/{action}`, with the modal's input as
/// the JSON body, then shows the action's toast and goes where it leads, or back. A redirect to the
/// list that the request came from, such as after a delete from one of its rows, keeps the list's
/// search, filters and page. The action's name may be a footer action's, after its parent's, as
/// `publish.schedule-post`.
///
/// An action that [requires the version](crate::ActionDefinition::requires_version) reads the
/// record's version as the page or the row showed it from the query string's `version`, and a
/// record that changed since is a `409`, which shows as a danger toast, before the action runs.
///
/// A request for an action that the record doesn't offer the user is a `403`: the page never sends
/// one. So is one for a row's action of a table that is read-only for the user, unless the record's
/// View or edit page offers it too. An error of the action's own `handle`, such as `laravel::abort_with(409, "..")`, shows its
/// message as a danger toast on the page instead. An unknown action or record stays a `404`, and
/// invalid input a `422` with the fields' errors, as is a modal's relationship select that chooses a
/// record outside the related resource's scope. A run over the action's rate limit is a `429` with
/// the toast that tells when to try again.
///
/// A Precognition request (D29), from a wizard's "Next" or before a footer action opens, is
/// authorized as the run is, validates the input, and runs nothing: it answers `204` when the input
/// is valid, and as the run would otherwise.
///
/// A [queued](crate::ActionDefinition::queued) action runs nothing here either, once the run is
/// authorized and its input valid: its job runs it, and the answer goes back at once with a toast
/// that says so.
///
/// A download action (see [`ActionDefinition::downloads`](crate::ActionDefinition::downloads)) runs
/// nothing here either, once its input is valid: the answer sends the browser to a signed link,
/// which works once, within five minutes, for the user who ran it, where [`downloads::show`] runs
/// the action and streams its file while the page stays.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, action))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    run(&panel, &user, resource, key, action, request).await
}

/// Runs the record action `action` of `resource` on the record whose route key is `key`, as
/// [`store`] describes it. A nested resource's links, to a download or an undo, name it by its whole
/// slug under its parent record.
async fn run<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: String,
    action: String,
    request: Request,
) -> laravel::Result<Response> {
    let slug = resource.identity().slug().to_owned();
    let input: Map<String, Value> = request.json()?;
    crate::resource::pages::refuse_read_only(&**resource, user, &action, crate::resource::pages::Run::Record).await?;
    let related = panel.related_resources(&**resource);
    let version = sent_version(&request);
    let ran = resource
        .actions()
        .run_action(user, &key, &action, input, version.as_deref(), &related)
        .await;
    if Precognition::current().is_some() {
        return precognition::respond(ran);
    }
    match ran {
        Ok(mut result) if result.is_pending_queue() => {
            let (input, label) = result.take_pending_queue().unwrap_or_default();
            let queued = QueuedRun::record(user, (&slug, &action, &label), key, version, input);
            resource.actions().queue_run(user, queued).await?;
            super::bulk_action_runs::queued_response(panel, &label, request.header("referer"))
        }
        Ok(mut result) => match result.take_pending_download() {
            Some(input) => {
                let token = laravel::str::ulid().to_string();
                let pending = PendingDownload {
                    owner: owner(user),
                    resource: slug.clone(),
                    key,
                    action,
                    input,
                    version,
                };
                let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
                cache::put(&download_key(&token), pending, lifetime).await?;
                let params = crate::tenancy::with_tenant([("resource", slug), ("token", token)]);
                let link = url::temporary_signed_route(downloads::show::<U, I>, lifetime, params)?;
                Ok(inertia::location(link)?.into_response())
            }
            None => {
                let undo = undo::offer(panel, user, &**resource, &slug, |ran| ran == key).await?;
                let undo_run = match result.take_undo() {
                    Some(name) => resource.actions().undo_offer(user, &key, name).await?.map(|action| {
                        match builtin_label(panel, name) {
                            Some(label) => action.label(label),
                            None => action,
                        }
                    }),
                    None => None,
                };
                let result = match (undo, undo_run) {
                    (Some(undo), _) => result.with_toast_action(undo, panel),
                    (None, Some(undo)) => result.with_undo_action(undo, panel),
                    (None, None) => result,
                };
                result.respond(panel, request.header("referer"))
            }
        },
        Err(error)
            if error.status().is_client_error()
                && ![
                    StatusCode::FORBIDDEN,
                    StatusCode::NOT_FOUND,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    StatusCode::TOO_MANY_REQUESTS,
                    StatusCode::LOCKED,
                ]
                .contains(&error.status()) =>
        {
            Notification::new(error.to_string()).status(Status::Danger).send()?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => Err(error),
    }
}

/// The record's version that a run of a record action sends in its query string's `version`, as
/// the page or the row showed it.
pub(super) fn sent_version(request: &Request) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(name, _)| name == "version")
        .map(|(_, version)| version.into_owned())
}

/// The query string of a record action's modal: the action's name, the route key of the record that
/// it runs on and, for a footer action, its parent's input as JSON.
#[laravel::query]
pub(crate) struct ModalQuery {
    action: Option<String>,
    record: Option<String>,
    input: Option<String>,
}

impl ModalQuery {
    /// The action's name and the record's route key, a `404` without either, and the parent's input,
    /// a `400` when it isn't a JSON object.
    pub(super) fn into_parts(self) -> laravel::Result<(String, String, Option<Map<String, Value>>)> {
        let (Some(action), Some(key)) = (self.action, self.record) else {
            return Err(laravel::abort(404));
        };
        let input = self
            .input
            .map(|input| serde_json::from_str::<Map<String, Value>>(&input))
            .transpose()
            .map_err(|_| laravel::abort(400))?;
        Ok((action, key, input))
    }
}

/// What the modal of a record action shows of its record, `GET
/// {panel}/{resource}/action-modal?action={name}&record={key}`, as a
/// [`schema::ActionModal`](crate::schema::ActionModal) in JSON (see
/// [`ResourceActions::action_modal`](crate::ResourceActions::action_modal)), which the modal reads as it
/// opens, under the run's authorization: a refusal is a `403` with its message, and an unknown action
/// or record a `404`. A footer action's modal, as `publish.schedule-post`, reads its parent's input
/// from `input`, as JSON, which the parent's rules validate: invalid input is a `422` with its fields'
/// errors. The answer is never cached.
pub(crate) async fn modal<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Query(query): Query<ModalQuery>,
) -> laravel::Result<Response> {
    let (action, key, input) = query.into_parts()?;
    let resource = panel.resource_at(&user, &slug).await?;
    let related = panel.related_resources(&*resource);
    let modal = resource
        .actions()
        .action_modal(&user, &key, &action, input, &related)
        .await?;
    Ok(super::uncached(modal))
}

/// The label in the panel's words of the built-in action named `name` that undoes a run from its
/// toast, which the renderer can't word there as it words the action's own trigger.
fn builtin_label<U: PanelUser>(panel: &AnyPanel<U>, name: &str) -> Option<String> {
    (name == BuiltinActionName::Restore.as_str()).then(|| panel.trans("actions.restore", &[]))
}

/// The cache key of the download action's run that the link `token` names.
fn download_key(token: &str) -> String {
    format!("halogen.actions.download:{token}")
}

pub(crate) mod downloads {
    use crate::PanelId;
    use crate::tenancy::Segments;
    use laravel::cache;
    use laravel::prelude::*;

    use super::{PendingDownload, download_key};
    use crate::Panel;
    use crate::action::start_download;
    use crate::export::owner;
    use crate::http::PanelUser;

    /// Runs a download action that [`store`](super::store) checked, and streams its file: `GET
    /// {panel}/{resource}/action-downloads/{token}`, behind `ValidateSignature`. The link works once,
    /// for the user who ran the action: a second visit, another user's or one through another
    /// resource's URL is a `404`. The record is read again, and the action authorized, throttled and
    /// run as [`store`](super::store) runs one, before the first byte. An action that answers without
    /// a file is a `500`.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, token))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let key = download_key(&token);
        // Of visits at the same time, only the one whose delete removes the entry goes on.
        let pending = cache::get::<PendingDownload>(&key)
            .await?
            .filter(|pending| pending.owner == owner(&user) && pending.resource == slug)
            .ok_or_else(|| laravel::abort(404))?;
        if !cache::forget(&key).await? {
            return Err(laravel::abort(404));
        }
        let resource = &panel.resource_at(&user, &slug).await?;
        let related = panel.related_resources(&**resource);
        start_download();
        let mut result = resource
            .actions()
            .run_action(
                &user,
                &pending.key,
                &pending.action,
                pending.input,
                pending.version.as_deref(),
                &related,
            )
            .await?;
        let download = result.take_download().ok_or_else(|| {
            laravel::Error::msg("a download action answered without a file: return `ActionResult::download`")
        })?;
        Ok(download.into_response())
    }
}

/// The user's runs of queued actions (see [`crate::action::QueuedRun`]).
pub(crate) mod queued {
    use crate::tenancy::Segments;
    use laravel::prelude::*;

    use crate::http::PanelUser;

    /// Cancels one of the user's queued runs, `DELETE {panel}/queued-runs/{id}`, whose batch is `id`:
    /// its jobs that haven't started are skipped, and its notification counts their records as not
    /// attempted. Then goes back, where the run's progress shows it cancelled. A `404` for a batch
    /// that isn't one of the user's runs that go on, which keeps another user's run out of reach.
    pub(crate) async fn destroy<U: PanelUser>(
        Authenticated(user): Authenticated<U>,
        Params(Segments(id)): Params<Segments<String>>,
    ) -> laravel::Result<Redirect> {
        crate::action::queued::cancel(&user, &id).await?;
        Ok(Redirect::back())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn query(action: Option<&str>, record: Option<&str>, input: Option<&str>) -> ModalQuery {
        ModalQuery {
            action: action.map(str::to_owned),
            record: record.map(str::to_owned),
            input: input.map(str::to_owned),
        }
    }

    #[test]
    fn a_modal_reads_its_action_its_record_and_a_footers_parent_input() {
        let (action, key, input) = query(Some("publish.schedule-post"), Some("5"), Some(r#"{"note":"Soon"}"#))
            .into_parts()
            .unwrap();
        assert_eq!((action.as_str(), key.as_str()), ("publish.schedule-post", "5"));
        assert_eq!(input.unwrap()["note"], json!("Soon"));
        assert!(
            query(Some("publish"), Some("5"), None)
                .into_parts()
                .unwrap()
                .2
                .is_none()
        );
    }

    #[test]
    fn a_modal_without_its_action_or_record_is_missing_and_one_with_malformed_input_is_bad() {
        let status = |query: ModalQuery| query.into_parts().unwrap_err().status();
        assert_eq!(status(query(None, Some("5"), None)), StatusCode::NOT_FOUND);
        assert_eq!(status(query(Some("publish"), None, None)), StatusCode::NOT_FOUND);
        assert_eq!(
            status(query(Some("publish"), Some("5"), Some("[1]"))),
            StatusCode::BAD_REQUEST
        );
    }
}
