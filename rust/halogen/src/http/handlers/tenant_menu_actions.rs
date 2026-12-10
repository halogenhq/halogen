use laravel::prelude::*;
use serde_json::{Map, Value};

use super::user_menu_actions;
use crate::Panel;
use crate::PanelId;
use crate::http::PanelUser;
use crate::tenancy::Segments;

/// Runs an action of the tenant menu, `POST {panel}/{tenant}/tenant-menu/actions/{action}`, for the
/// logged-in user under the request's tenant, as an action of the user menu runs: an unknown action,
/// and one of a panel [`without_tenant_menu`](Panel::without_tenant_menu), is a `404`.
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
