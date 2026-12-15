use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::app_authentication::{Confirmation, app, confirm};
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let app = app(&panel)?;
    if !app.can_regenerate_recovery_codes() || !app.is_enabled(&user) {
        return Err(laravel::abort(403));
    }
    request.load_input().await?;
    let confirmation: Confirmation = request.validate().await?;
    confirm(&panel, app, &user, request.session()?, &confirmation).await?;
    let codes = app.regenerate_recovery_codes(&mut user).await?;
    inertia::flash("recoveryCodes", codes)?;
    Notification::new(panel.trans("auth.multi_factor.recovery_codes.regenerated", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
