use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::precognition::{self, Precognition};
use crate::page::PanelPage;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{ActionResult, Notification, Panel};
use crate::{PanelId, PanelUser};

/// Runs an action in the header of a page, schema or custom, `POST {panel}/{slug}/actions/{action}`,
/// with the modal's input as the JSON body, under the page's policy and the action's `authorize`,
/// in the panel's database transaction when it has one (see [`transaction`](crate::page::transaction)), then shows
/// the action's toast and goes where it leads, or back (see [`respond`]).
pub(crate) async fn store<P: PanelPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(action)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let (page, actions) = panel.find_page_actions::<P>()?;
    page.authorize(&user).await?.authorize()?;
    let ran = crate::page::transaction(
        panel.writes.database_transactions,
        Box::pin(actions.run(&user, page.slug(), &action, input)),
    )
    .await;
    respond(&*panel, ran)
}

/// The answer to a run of an action that runs on no record, a schema page's or a resource's: its
/// toast, then the page it leads to, or back.
///
/// An error of the action's own `handle`, such as `laravel::abort_with(409, "..")`, shows its message
/// as a danger toast on the page. An unknown action stays a `404`, a denied one a `403`, invalid input
/// a `422` with the fields' errors, and a run over the action's rate limit a `429`. A Precognition
/// request (D29) validates the input and runs nothing, answering `204` when it is valid.
pub(super) fn respond<U: PanelUser>(
    panel: &AnyPanel<U>,
    ran: laravel::Result<ActionResult>,
) -> laravel::Result<Response> {
    if Precognition::current().is_some() {
        return precognition::respond(ran);
    }
    match ran {
        Ok(result) => result.respond(panel, None),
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
