use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::{ActionResult, Panel};

/// Runs an action of the user menu, `POST {panel}/user-menu/actions/{action}`, for the logged-in user
/// with the modal's input as the JSON body, under the action's `authorize`, then shows the action's
/// toast and goes where it leads, or back.
///
/// An error of the action's own `handle` with a message for the user, such as
/// `laravel::abort_with(409, "..")`, shows it as a toast, unless the panel is
/// [`without_error_notifications`](Panel::without_error_notifications). An unknown action is a
/// `404`, a denied one a `403`, invalid input a `422` with the fields' errors, and a run over the
/// action's rate limit a `429`. A Precognition request (D29) validates the input and runs nothing,
/// answering `204` when it is valid.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(action): Params<String>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let menu_action = panel
        .user_menu_action(&action)
        .filter(|_| !panel.shell.without_user_menu)
        .ok_or_else(|| laravel::abort(404))?;
    let ran = menu_action.run(&user, input).await;
    if Precognition::current().is_some() {
        return precognition::respond(ran);
    }
    match ran {
        Ok(ActionResult { notification, redirect }) => {
            if let Some(notification) = notification {
                notification.send()?;
            }
            Ok(redirect.map_or_else(Redirect::back, Redirect::to).into_response())
        }
        Err(error)
            if error.status().is_client_error()
                && ![
                    StatusCode::FORBIDDEN,
                    StatusCode::NOT_FOUND,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    StatusCode::TOO_MANY_REQUESTS,
                ]
                .contains(&error.status()) =>
        {
            match panel.error_notifications.message(error.to_string()) {
                Some(toast) => {
                    toast.send()?;
                    Ok(Redirect::back().into_response())
                }
                None => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}
