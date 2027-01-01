use laravel::prelude::*;
use serde_json::{Map, Value};

use super::action_runs::{DOWNLOAD_LIFETIME_MINUTES, PendingDownload};
use super::bulk_action_runs::queued_response;
use super::page_action_runs::respond;
use crate::PanelId;
use crate::action::QueuedRun;
use crate::action::files::{RanAt, keep_files};
use crate::action::run::RunInput;
use crate::http::precognition::Precognition;
use crate::resource::RunsOn;
use crate::resource::pages::refuse_read_only;
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    refuse_read_only(&**resource, &user, &action, RunsOn::NoRecord).await?;
    let input = RunInput::sent(input, Precognition::current());
    let checks = input.is_check();
    keep_files(false);
    let mut ran = resource.actions().run_record_less_action(&user, &action, input).await;
    if !checks
        && let Ok(result) = &mut ran
        && let Some(pending) = result.take_pending_queue()
    {
        let run =
            QueuedRun::record_less(&user, (&slug, &action, &pending.label), pending.input).options(pending.options);
        let queued = resource.actions().queue_run(&user, run).await;
        return queued_response(&panel, None, queued);
    }
    if !checks
        && let Ok(result) = &mut ran
        && let Some(input) = result.take_pending_download()
    {
        let pending = PendingDownload {
            path: format!("{slug}/actions"),
            action,
            input,
            ..PendingDownload::default()
        };
        let token = pending.keep(&user).await?;
        let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
        let params = crate::tenancy::with_tenant([("resource", slug), ("token", token)]);
        let link = laravel::url::temporary_signed_route(downloads::show::<U, I>, lifetime, params)?;
        return Ok(laravel::inertia::location(link)?.into_response());
    }
    let ran = match ran {
        Ok(result) => {
            let ran_at = (RanAt::resource(&slug), &*action);
            result.with_file(&panel, &user, ran_at).await
        }
        Err(error) => Err(error),
    };
    respond(&*panel, ran)
}

pub(crate) mod downloads {
    use super::*;
    use crate::action::start_download;
    use crate::http::handlers::page_action_runs::respond_file;

    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, token))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let pending = PendingDownload::claim(&user, &format!("{slug}/actions"), &token).await?;
        let resource = &panel.resource_at(&user, &slug).await?;
        start_download();
        let input = RunInput::new(pending.input);
        let ran = resource
            .actions()
            .run_record_less_action(&user, &pending.action, input)
            .await;
        respond_file(&*panel, ran)
    }
}
