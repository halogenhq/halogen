use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::http::PanelUser;
use crate::http::handlers::multi_factor_challenge::multi_factor_authentication;
use crate::http::handlers::user_menu_actions;
use crate::tenancy::Segments;

/// Runs an action that manages a host's multi-factor authentication provider, such as setting up
/// codes by text message: `POST {panel}/multi-factor-authentication/{provider}/actions/{action}`,
/// for the logged-in user, with the modal's input as the JSON body. The profile and the set-up page
/// post to it.
///
/// It runs as a user menu's action does, under the action's `authorize`, then shows the action's toast
/// and goes back, so that the page reads the provider's state again. An unknown provider or action is a
/// `404`, a denied one a `403`, invalid input a `422` with the fields' errors, and a run over the
/// action's rate limit a `429`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((provider, action))): Params<Segments<(String, String)>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let menu_action = multi_factor_authentication(&panel)?
        .provider_action(&provider, &action)
        .ok_or_else(|| laravel::abort(404))?;
    user_menu_actions::run(&panel, menu_action, &user, input).await
}
