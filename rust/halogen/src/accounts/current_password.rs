use std::sync::Arc;

use laravel::context::Context;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;

use crate::PanelUser;
use crate::accounts::confirmation;
use crate::form::word;
use crate::http::throttle;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;

// A wrong guess counts, so that neither form can be used to guess it.
const CURRENT_PASSWORD_LIMIT: Limit = Limit::per_minute(5);

/// Checks `password` against the user's current one, as a profile's `submit` does before it saves a
/// new email address. A wrong password is invalid input on `current_password`.
///
/// Every check counts against the user's budget of 5 a minute, which the panel's password update
/// shares, so that a session can't guess the password through either form. One over the budget is a
/// `429` with a toast that tells when to try again. A password that the form's own
/// [`current_password`](crate::form::TextInput::current_password) field took in the same request
/// isn't checked again.
///
/// A user who has no password that the panel takes confirms that it's them instead, on the page that
/// asks for a second factor or for another login.
///
/// # Errors
///
/// [`InvalidInput`] on `current_password` for a wrong password, a `429` over the budget, a `423` for a
/// user who has yet to confirm, and an error when the panel of `U` isn't registered.
pub async fn check_current_password<U: PanelUser>(user: &U, password: &str) -> laravel::Result<()> {
    if confirmation::is_given() {
        return Ok(());
    }
    if !takes_password(user).await {
        return confirmation::require_recent::<U>().await;
    }
    if is_current_password(user, password).await? {
        return Ok(());
    }
    let mut errors = InvalidInput::new();
    errors.add("current_password", word("validation.current_password").await);
    Err(errors.into())
}

// A form's validation knows its user only as a type without the panel's bounds, so the panel registers the check.
pub(crate) struct CurrentPasswordCheck<U> {
    check: BoxPasswordCheck<U>,
    takes: fn(&AnyPanel<U>, &U) -> bool,
}

type BoxPasswordCheck<U> = Arc<dyn for<'a> Fn(&'a U, &'a str) -> BoxFuture<'a, bool> + Send + Sync>;

impl<U> Clone for CurrentPasswordCheck<U> {
    fn clone(&self) -> Self {
        Self {
            check: Arc::clone(&self.check),
            takes: self.takes,
        }
    }
}

impl<U: PanelUser> CurrentPasswordCheck<U> {
    pub(crate) fn new() -> Self {
        Self {
            check: Arc::new(|user, password| Box::pin(is_current_password(user, password))),
            takes: has_password,
        }
    }
}

impl<U> CurrentPasswordCheck<U> {
    pub(crate) async fn check(&self, user: &U, password: &str) -> laravel::Result<bool> {
        (self.check)(user, password).await
    }
}

fn has_password<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> bool {
    confirmation::password_of(panel, user).is_some()
}

/// Whether the panel takes the password of `user`, which it does wherever it can't tell.
pub(crate) async fn takes_password<U: Send + Sync + 'static>(user: &U) -> bool {
    if Context::current().is_none() {
        return true;
    }
    let Ok(check) = laravel::resolve::<CurrentPasswordCheck<U>>().await else {
        return true;
    };
    let Ok(panel) = crate::panel::current::<U>().await else {
        return true;
    };
    (check.takes)(&panel, user)
}

async fn is_current_password<U: PanelUser>(user: &U, password: &str) -> laravel::Result<bool> {
    let panel = crate::panel::current::<U>().await?;
    throttle_current_password(&panel, user).await?;
    let is_current = match user.auth_password() {
        Some(hash) => laravel::hash::check(password, hash).await,
        None => false,
    };
    if is_current {
        confirmation::note_given();
    }
    Ok(is_current)
}

pub(crate) async fn throttle_current_password<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<()> {
    let id = serde_json::to_value(user.auth_id())?;
    throttle(
        panel,
        &format!("halogen.password:{}|{id}", panel.path),
        CURRENT_PASSWORD_LIMIT,
    )
    .await
}
