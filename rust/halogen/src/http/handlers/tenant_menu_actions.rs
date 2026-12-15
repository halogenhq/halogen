use laravel::prelude::*;
use serde_json::{Map, Value};

use super::user_menu_actions;
use crate::PanelId;
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(action)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let menu_action = panel
        .tenant_menu_action(&action)
        .filter(|_| panel.tenancy.has_menu)
        .ok_or_else(|| laravel::abort(404))?;
    user_menu_actions::run(&panel, menu_action, &user, input).await
}
