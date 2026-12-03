//! The user's own password, which the profile's "Update password" form changes.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::{PanelUser, throttle};
use crate::{Notification, Panel, Status};

/// Attempts by one user, as in Filament's `EditProfile`. A wrong current password counts, so that
/// the form can't be used to guess it.
const UPDATE_LIMIT: Limit = Limit::per_minute(5);

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the user's password, `PUT {panel}/password`, after checking their current one. This
/// device stays signed in, and the user's other sessions end.
pub async fn update<U: PanelUser>(
    panel: Inject<Panel<U>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let id = serde_json::to_value(user.auth_id())?;
    throttle(&panel, &format!("halogen.password:{}|{id}", panel.path), UPDATE_LIMIT).await?;
    request.load_input().await?;
    let form: UpdatePassword = request.validate().await?;
    auth.update_password(&form.password).await?;
    Notification::new(panel.trans("auth.profile.password.updated", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
