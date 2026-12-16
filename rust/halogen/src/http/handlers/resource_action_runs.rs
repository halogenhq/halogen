use laravel::prelude::*;
use serde_json::{Map, Value};

use super::page_action_runs::respond;
use crate::PanelId;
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
    let related = panel.related_resources(&**resource);
    respond(
        &*panel,
        resource
            .actions()
            .run_record_less_action(&user, &action, input, &related)
            .await,
    )
}
