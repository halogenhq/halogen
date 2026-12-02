use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{ActionResult, Notification, Panel};

/// Runs a record action, `POST {panel}/{resource}/{key}/actions/{action}`, with the modal's input as
/// the JSON body, then shows the action's toast and goes where it leads, or back.
///
/// A request for an action that the record doesn't offer the user is a `403`: the page never sends
/// one. An error of the action's own `handle`, such as `laravel::abort_with(409, "..")`, shows its
/// message as a danger toast on the page instead. An unknown action or record stays a `404`, and
/// invalid input a `422` with the fields' errors.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key, action)): Params<(String, String, String)>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let ran = panel
        .find(&slug)?
        .run_action(&user, &key, &action, input, panel.database_transactions)
        .await;
    match ran {
        Ok(ActionResult { notification, redirect }) => {
            if let Some(notification) = notification {
                notification.send()?;
            }
            Ok(redirect.map_or_else(Redirect::back, Redirect::to))
        }
        Err(error)
            if error.status().is_client_error()
                && ![
                    StatusCode::FORBIDDEN,
                    StatusCode::NOT_FOUND,
                    StatusCode::UNPROCESSABLE_ENTITY,
                ]
                .contains(&error.status()) =>
        {
            Notification::new(error.to_string()).status(Status::Danger).send()?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}
