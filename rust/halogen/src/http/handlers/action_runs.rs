use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::inertia;
use laravel::prelude::*;
use laravel::{cache, crypt, url};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::action::files::{RanAt, keep_files};
use crate::action::run::RunInput;
use crate::action::{QueuedRun, undo};
use crate::export::owner;
use crate::http::precognition::{self, Precognition};
use crate::macro_support::boxed;
use crate::resource::RunsOn;
use crate::resource::pages::refuse_read_only;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::version::{ExpectedVersion, VersionMissing};
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

pub(super) const DOWNLOAD_LIFETIME_MINUTES: i64 = 5;

// A download's run that its request checked, which its one-time link runs with.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct PendingDownload {
    pub(super) owner: String,
    // The address that the link is under, which names what the action runs on.
    pub(super) path: String,
    pub(super) action: String,
    pub(super) input: Map<String, Value>,
    pub(super) key: String,
    pub(super) version: ExpectedVersion,
    pub(super) keys: Vec<String>,
    pub(super) versions: BTreeMap<String, ExpectedVersion>,
}

impl PendingDownload {
    // Keeps the run for its link, and answers the link's token.
    pub(super) async fn keep<U: PanelUser>(self, user: &U) -> laravel::Result<String> {
        let token = laravel::str::ulid().to_string();
        let pending = Self {
            owner: owner(user),
            ..self
        };
        let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
        cache::put(&download_key(&token), crypt::encrypt(&pending)?, lifetime).await?;
        Ok(token)
    }

    // The run whose link `user` follows, which works once.
    pub(super) async fn claim<U: PanelUser>(user: &U, path: &str, token: &str) -> laravel::Result<Self> {
        let key = download_key(token);
        let pending = cache::get::<String>(&key)
            .await?
            .and_then(|sealed| crypt::decrypt::<Self>(&sealed).ok())
            .filter(|pending| pending.owner == owner(user) && pending.path == path)
            .ok_or_else(|| laravel::abort(404))?;
        // Of visits at the same time, only the one whose delete removes the entry goes on.
        if !cache::forget(&key).await? {
            return Err(laravel::abort(404));
        }
        Ok(pending)
    }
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
    let input = RunInput::sent(input, Precognition::current());
    let checks = input.is_check();
    // Validating isn't running, so a save since the page opened is no conflict yet.
    let version = if checks {
        ExpectedVersion::Any
    } else {
        ExpectedVersion::of_request(request.headers(), &key)
    };
    keep_files(false);
    let ran = resource
        .actions()
        .run_action(user, &key, &action, input, &version, &related)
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
            super::bulk_action_runs::queued_response(panel, request.header("referer"), queued)
        }
        Ok(mut result) => match result.take_pending_download() {
            Some(input) => {
                let pending = PendingDownload {
                    path: slug.clone(),
                    action,
                    input,
                    key,
                    version,
                    ..PendingDownload::default()
                };
                let token = pending.keep(user).await?;
                let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
                let params = crate::tenancy::with_tenant([("resource", slug), ("token", token)]);
                let link = url::temporary_signed_route(downloads::show::<U, I>, lifetime, params)?;
                Ok(inertia::location(link)?.into_response())
            }
            None => {
                undo::reversed(panel, user, (&slug, &key, &action), request.uri().query()).await;
                let ran_at = (RanAt::resource(&slug), &*action);
                let mut result = result.with_file(panel, user, ran_at).await?;
                // The run's own undo may put back more than the record's values.
                let result = if let Some(name) = result.take_undo() {
                    let page = (&*format!("/{slug}"), &*key);
                    match undo::offer_own(panel, user, &**resource, page, name).await? {
                        Some(undo) => result.with_undo_action(undo, panel),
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
                && !error.is::<VersionMissing>()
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

#[laravel::query]
pub(crate) struct ModalQuery {
    pub(super) action: Option<String>,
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
    let resource = panel.resource_at(&user, &slug).await?;
    let (action, input) = query.into_parts()?;
    let modal = resource.actions().action_modal(&user, &key, &action, input).await?;
    Ok(super::uncached(modal))
}

fn download_key(token: &str) -> String {
    format!("halogen.actions.download:{token}")
}

pub(crate) mod downloads {
    use laravel::prelude::*;

    use super::PendingDownload;
    use crate::Panel;
    use crate::action::run::RunInput;
    use crate::action::start_download;
    use crate::http::handlers::page_action_runs::respond_file;
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};

    // The record is read again, and the action authorized, before the first byte.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, token))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let pending = PendingDownload::claim(&user, &slug, &token).await?;
        let resource = &panel.resource_at(&user, &slug).await?;
        let related = panel.related_resources(&**resource);
        start_download();
        let ran = resource
            .actions()
            .run_action(
                &user,
                &pending.key,
                &pending.action,
                RunInput::new(pending.input),
                &pending.version,
                &related,
            )
            .await;
        respond_file(&*panel, ran)
    }
}

pub(crate) mod queued {
    use crate::tenancy::Segments;
    use laravel::prelude::*;

    use crate::PanelUser;

    // Another user's run is a `404`.
    pub(crate) async fn destroy<U: PanelUser>(
        Authenticated(user): Authenticated<U>,
        Params(Segments(id)): Params<Segments<String>>,
    ) -> laravel::Result<Redirect> {
        crate::action::followed::cancel(&user, &id).await?;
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
