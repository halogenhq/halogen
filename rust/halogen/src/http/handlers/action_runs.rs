use std::sync::Arc;

use laravel::inertia;
use laravel::prelude::*;
use laravel::{cache, url};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::action::run::RunInput;
use crate::action::{QueuedRun, undo};
use crate::export::owner;
use crate::http::precognition::{self, Precognition};
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::resource::RunsOn;
use crate::resource::pages::refuse_read_only;
use crate::schema::{BuiltinActionName, Status};
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

const DOWNLOAD_LIFETIME_MINUTES: i64 = 5;

#[derive(Serialize, Deserialize)]
struct PendingDownload {
    owner: String,
    resource: String,
    key: String,
    action: String,
    input: Map<String, Value>,
    version: Option<String>,
}

// A Precognition request (D29) is authorized as the run is, validates the input and runs nothing.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, action))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    boxed(|| run(&panel, &user, resource, key, action, request)).await
}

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
    refuse_read_only(&**resource, user, &action, RunsOn::Record(&key)).await?;
    let related = panel.related_resources(&**resource);
    let version = sent_version(&request);
    let input = RunInput::sent(input, Precognition::current());
    let checks = input.is_check();
    let ran = resource
        .actions()
        .run_action(user, &key, &action, input, version.as_deref(), &related)
        .await;
    if checks {
        return precognition::respond(ran);
    }
    match ran {
        Ok(mut result) if result.is_pending_queue() => {
            let pending = result.take_pending_queue().unwrap_or_default();
            let label = pending.label;
            let queued =
                QueuedRun::record(user, (&slug, &action, &label), key, version, pending.input).options(pending.options);
            let queued = resource.actions().queue_run(user, queued).await;
            super::bulk_action_runs::queued_response(panel, &label, request.header("referer"), queued)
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
                // The run's own undo may put back more than the record's values.
                let result = if let Some(name) = result.take_undo() {
                    match resource.actions().undo_offer(user, &key, name).await? {
                        Some(action) => {
                            let action = match builtin_label(panel, name) {
                                Some(label) => action.label(label),
                                None => action,
                            };
                            result.with_undo_action(action, panel)
                        }
                        None => result,
                    }
                } else {
                    match undo::offer(panel, user, &**resource, &slug, |ran| ran == key).await? {
                        Some(undo) => result.with_toast_action(undo, panel),
                        None => result,
                    }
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
            Notification::new(laravel::errors::public_message(&error))
                .status(Status::Danger)
                .send()?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => Err(error),
    }
}

pub(super) fn sent_version(request: &Request) -> Option<String> {
    form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(name, _)| name == "version")
        .map(|(_, version)| version.into_owned())
}

#[laravel::query]
pub(crate) struct ModalQuery {
    action: Option<String>,
    input: Option<String>,
}

impl ModalQuery {
    pub(super) fn into_parts(self) -> laravel::Result<(String, Option<Map<String, Value>>)> {
        let action = self.action.ok_or_else(|| laravel::abort(404))?;
        let input = self
            .input
            .map(|input| serde_json::from_str::<Map<String, Value>>(&input))
            .transpose()
            .map_err(|_| laravel::abort(400))?;
        Ok((action, input))
    }
}

pub(crate) async fn modal<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key))): Params<Segments<(String, String)>>,
    Query(query): Query<ModalQuery>,
) -> laravel::Result<Response> {
    let (action, input) = query.into_parts()?;
    let resource = panel.resource_at(&user, &slug).await?;
    let modal = resource.actions().action_modal(&user, &key, &action, input).await?;
    Ok(super::uncached(modal))
}

// The renderer can't word it there as it words the action's own trigger.
fn builtin_label<U: PanelUser>(panel: &AnyPanel<U>, name: &str) -> Option<String> {
    (name == BuiltinActionName::Restore.as_str()).then(|| panel.trans("actions.restore", &[]))
}

fn download_key(token: &str) -> String {
    format!("halogen.actions.download:{token}")
}

pub(crate) mod downloads {
    use crate::action::run::RunInput;
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};
    use laravel::cache;
    use laravel::prelude::*;

    use super::{PendingDownload, download_key};
    use crate::Panel;
    use crate::action::start_download;
    use crate::export::owner;

    // The record is read again, and the action authorized, before the first byte.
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
                RunInput::new(pending.input),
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

pub(crate) mod queued {
    use crate::tenancy::Segments;
    use laravel::prelude::*;

    use crate::PanelUser;

    // Another user's batch is a `404`.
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

    fn query(action: Option<&str>, input: Option<&str>) -> ModalQuery {
        ModalQuery {
            action: action.map(str::to_owned),
            input: input.map(str::to_owned),
        }
    }

    #[test]
    fn a_modal_reads_its_action_and_a_footers_parent_input() {
        let (action, input) = query(Some("publish.schedule-post"), Some(r#"{"note":"Soon"}"#))
            .into_parts()
            .unwrap();
        assert_eq!(action, "publish.schedule-post");
        assert_eq!(input.unwrap()["note"], json!("Soon"));
        assert!(query(Some("publish"), None).into_parts().unwrap().1.is_none());
    }

    #[test]
    fn a_modal_without_its_action_is_missing_and_one_with_malformed_input_is_bad() {
        let status = |query: ModalQuery| query.into_parts().unwrap_err().status();
        assert_eq!(status(query(None, None)), StatusCode::NOT_FOUND);
        assert_eq!(status(query(Some("publish"), Some("[1]"))), StatusCode::BAD_REQUEST);
    }
}
