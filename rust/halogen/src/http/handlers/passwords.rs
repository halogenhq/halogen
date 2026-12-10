//! The user's own password, which the profile's "Update password" form changes, and which a host's
//! profile checks before a new email address through [`check_current_password`].

use std::sync::Arc;

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;

use crate::PanelId;
use crate::http::{PanelUser, throttle};
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::{Notification, Panel, Status};

/// Checks of one user's current password, as in Filament's `EditProfile`, which the password's update
/// and the profile's save share. A wrong guess counts, so that neither form can be used to guess it.
const CURRENT_PASSWORD_LIMIT: Limit = Limit::per_minute(5);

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

/// Checks `password` against the user's current one, as a profile's `submit` does before it saves a
/// new email address. A wrong password is invalid input on `current_password`.
///
/// Every check counts against the user's budget of 5 a minute, which the panel's password update
/// shares, so that a session can't guess the password through either form. One over the budget is a
/// `429` with a toast that tells when to try again.
///
/// # Errors
///
/// [`InvalidInput`] on `current_password` for a wrong password, a `429` over the budget, and an error
/// when the panel of `U` isn't registered.
pub async fn check_current_password<U: PanelUser>(user: &U, password: &str) -> laravel::Result<()> {
    if is_current_password(user, password).await? {
        return Ok(());
    }
    let mut errors = InvalidInput::new();
    // laravel-rust's own wording of its `current_password` rule, until its messages translate (U7).
    errors.add("current_password", "The password is incorrect.");
    Err(errors.into())
}

/// The check of a form field's [`current_password`](crate::form::TextInput::current_password) for
/// the users of `U`, which the panel registers, since a form's validation knows its user only as a
/// type without the panel's bounds.
pub(crate) struct CurrentPasswordCheck<U>(BoxPasswordCheck<U>);

type BoxPasswordCheck<U> = Arc<dyn for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, bool> + Send + Sync>;

impl<U> Clone for CurrentPasswordCheck<U> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<U: PanelUser> CurrentPasswordCheck<U> {
    pub(crate) fn new() -> Self {
        Self(Arc::new(|user, password| Box::pin(is_current_password(user, password))))
    }
}

impl<U> CurrentPasswordCheck<U> {
    /// Whether `password` is the user's current one, which counts against their budget of guesses.
    pub(crate) async fn check(&self, user: &U, password: &str) -> laravel::Result<bool> {
        (self.0)(user, password).await
    }
}

async fn is_current_password<U: PanelUser>(user: &U, password: &str) -> laravel::Result<bool> {
    let panel = crate::panel::current::<U>().await?;
    throttle_current_password(&panel, user).await?;
    Ok(match user.auth_password() {
        Some(hash) => laravel::hash::check(password, hash).await,
        None => false,
    })
}

async fn throttle_current_password<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<()> {
    let id = serde_json::to_value(user.auth_id())?;
    throttle(
        panel,
        &format!("halogen.password:{}|{id}", panel.path),
        CURRENT_PASSWORD_LIMIT,
    )
    .await
}
