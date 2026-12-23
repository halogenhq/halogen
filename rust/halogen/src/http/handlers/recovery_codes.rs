use laravel::inertia;
use laravel::prelude::*;

use crate::events::{RecoveryCodesRegenerated, dispatch_security};
use crate::http::handlers::app_authentication::app;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Redirect> {
    let app = app(&panel)?;
    if !app.can_regenerate_recovery_codes() || !app.is_enabled(&user) {
        return Err(laravel::abort(403));
    }
    let codes = app.regenerate_recovery_codes(&mut user).await?;
    dispatch_security(RecoveryCodesRegenerated {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    inertia::flash("recoveryCodes", codes)?;
    Notification::new(panel.trans("auth.multi_factor.recovery_codes.regenerated", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
