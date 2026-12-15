use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::http::handlers::multi_factor_challenge::multi_factor_authentication;
use crate::http::handlers::user_menu_actions;
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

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
