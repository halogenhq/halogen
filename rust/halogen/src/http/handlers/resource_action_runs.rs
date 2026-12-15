use laravel::prelude::*;
use serde_json::{Map, Value};

use super::page_action_runs::respond;
use crate::Panel;
use crate::PanelId;
use crate::http::PanelUser;
use crate::tenancy::Segments;

/// Runs a resource action, one that runs on no record, `POST {panel}/{resource}/actions/{action}`,
/// with the modal's input as the JSON body, under the action's `authorize`, then shows the action's
/// toast and goes where it leads, or back. The list's header, the create page's and the table's
/// toolbar run their actions here, and so do the edit and View pages' for an action that runs on no
/// record. A request for one that the resource offers nowhere, or that is a record action, is a
/// `404`, and one that the page doesn't offer the user a `403`, as is a toolbar's action of a table
/// that is read-only for the user; the rest is answered as a schema page's action is (see
/// `page_action_runs::respond`).
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    crate::resource::pages::refuse_read_only(&**resource, &user, &action, crate::resource::pages::Run::NoRecord)
        .await?;
    let related = panel.related_resources(&**resource);
    respond(
        &*panel,
        resource
            .actions()
            .run_record_less_action(&user, &action, input, &related)
            .await,
    )
}
