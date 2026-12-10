//! The user's recovery codes, which `POST {panel}/multi-factor-authentication/app/recovery-codes`
//! replaces.

use laravel::inertia;
use laravel::prelude::*;

use crate::PanelId;
use crate::http::PanelUser;
use crate::http::handlers::app_authentication::{Confirmation, app, confirm};
use crate::{Notification, Panel, Status};

/// Replaces the user's recovery codes with new ones, once a current code or a recovery code confirms
/// it, and flashes them once as `recoveryCodes`. A `403` when the panel keeps users from replacing
/// them (`without_recovery_code_regeneration`).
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
