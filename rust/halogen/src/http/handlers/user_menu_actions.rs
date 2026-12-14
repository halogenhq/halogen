use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::action::MenuAction;
use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::panel::AnyPanel;
use crate::tenancy::Segments;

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
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(action)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let menu_action = panel
        .user_menu_action(&action)
        .filter(|_| !panel.navigation.shell.without_user_menu)
        .ok_or_else(|| laravel::abort(404))?;
    run(&panel, menu_action, &user, input).await
}

/// Runs `menu_action`, an action of the user menu or of the tenant menu, for `user` with `input`, as
/// [`store`] describes.
pub(crate) async fn run<U: PanelUser>(
    panel: &AnyPanel<U>,
    menu_action: &MenuAction<U>,
    user: &U,
    input: Map<String, Value>,
) -> laravel::Result<Response> {
    let ran = menu_action.run(user, input).await;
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
            match panel.notifications.errors.message(error.to_string()) {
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
