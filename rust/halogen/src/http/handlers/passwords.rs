//! The user's own password, which the profile's "Update password" form changes after checking the
//! current one (see [`crate::auth::check_current_password`]).

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::PanelId;
use crate::auth::current_password::throttle_current_password;
use crate::http::PanelUser;
use crate::{Notification, Panel, Status};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the user's password, `PUT {panel}/password`, after checking their current one. This
/// device stays signed in, and the user's other sessions end.
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    throttle_current_password(&panel, &user).await?;
    request.load_input().await?;
    let form: UpdatePassword = request.validate().await?;
    auth.update_password(&form.password).await?;
    Notification::new(panel.trans("auth.profile.password.updated", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
