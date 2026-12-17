use laravel::prelude::*;
use serde_json::{Map, Value};

use super::bulk_action_runs::queued_response;
use super::page_action_runs::respond;
use crate::PanelId;
use crate::action::QueuedRun;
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
    let mut ran = resource.actions().run_record_less_action(&user, &action, input).await;
    if Precognition::current().is_none()
        && let Ok(result) = &mut ran
        && let Some(pending) = result.take_pending_queue()
    {
        let run =
            QueuedRun::record_less(&user, (&slug, &action, &pending.label), pending.input).options(pending.options);
        let queued = resource.actions().queue_run(&user, run).await;
        return queued_response(&panel, &pending.label, None, queued);
    }
    respond(&*panel, ran)
}
