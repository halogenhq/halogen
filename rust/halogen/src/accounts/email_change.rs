// Nothing is stored while a change waits: the link names both addresses and works while the user's is still the old
// one, so it works once.

use std::future::Future;

use laravel::auth::MustVerifyEmail;
use laravel::cache;
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::accounts::{confirmation, user_param};
use crate::events::{EmailChangeRequested, current_ip, dispatch_security};
use crate::hash::cache_key;
use crate::http::throttle;
use crate::mail::{EmailChangeNotice, EmailChangeVerification, Reader};
use crate::{Notification, PanelUser, Status};

pub(crate) const VERIFICATION_MINUTES: i64 = 60;

const LOCK_SECONDS: i64 = 10;

pub(crate) const REVERT_HOURS: i64 = 24;

const REQUEST_LIMIT: Limit = Limit::per_minute(2);

/// A user whose email address changes only once the new one is verified, as Filament's email change
/// verification does.
///
/// The host implements it on the `#[model]` user, whose `email_for_verification` is the address that
/// a change replaces:
///
/// ```ignore
/// impl HasEmailChangeVerification for User {
///     async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
///         self.update().email(email).email_verified_at(laravel::now()).await
///     }
///
///     async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
///         User::find(id).await
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no email change verification",
    note = "implement `halogen::accounts::HasEmailChangeVerification` for `{Self}`"
)]
pub trait HasEmailChangeVerification: MustVerifyEmail + Sized {
    /// Makes `email` the user's address, verified, since its owner opened a link mailed to it. A
    /// unique index on the column refuses an address that another user took meanwhile.
    fn change_email(&mut self, email: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The user with the ID `id`, read again from the database, for the old address's link, which
    /// works without a login.
    fn find_for_email_change(id: Self::Id) -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// Asks to change `user`'s email address to `email`, from the profile's `submit` of a panel with
/// [`email_change_verification`](crate::Panel::email_change_verification), instead of writing the
/// address:
///
/// ```ignore
/// async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///     if profile.email != user.email {
///         halogen::accounts::request_email_change(user, &profile.email).await?;
///     }
///     user.clone().update().name(profile.name).await?;
///     Ok(ActionResult::none())
/// }
/// ```
///
/// It mails `email` a link that makes it the user's address, and the user's address a notice with a
/// link that reverts the change, dispatches [`EmailChangeRequested`], and shows a toast that says
/// where the link went. The address stays as it is until the link is opened.
///
/// The user shows that it's them first: with the form's
/// [`current_password`](crate::form::TextInput::current_password) field, or on the page that asks for
/// their password, their second factor or another login, where this sends them otherwise.
///
/// # Errors
///
/// Fails when the panel has no email change verification, when the user left the current password
/// blank, with a `423` when nothing shows that it's them, with a `429` and its toast after two requests
/// in a minute, and when the emails can't be queued.
pub async fn request_email_change<U>(user: &U, email: &str) -> laravel::Result<()>
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    let panel = crate::panel::current::<U>().await?;
    let Some(routes) = panel.auth.email_change else {
        return Err(laravel::Error::msg(
            "`request_email_change` needs the panel's `email_change_verification()`",
        ));
    };
    if email == user.email_for_verification() {
        return Ok(());
    }
    confirmation::require_password_confirmation::<U>().await?;
    let id = user_param(user)?;
    throttle(
        &panel,
        &format!("halogen.email_change.request:{}|{id}", panel.path),
        REQUEST_LIMIT,
    )
    .await?;
    let old = user.email_for_verification().to_owned();
    let link = |to: &str, from: &str| -> Link {
        [
            ("user", id.clone()),
            ("email", to.to_owned()),
            ("from", from.to_owned()),
        ]
    };
    let (verification, revert) = (routes.links)(link(email, &old), link(&old, email))?;
    let reader = Reader::of(user).await?;
    mail::to(Address::new(email))
        .locale(&reader.locale)
        .queue(EmailChangeVerification::new(
            &reader,
            verification,
            email.to_owned(),
            VERIFICATION_MINUTES,
        ))
        .await?;
    mail::to(user)
        .locale(&reader.locale)
        .queue(EmailChangeNotice::new(&reader, revert, email.to_owned(), REVERT_HOURS))
        .await?;
    dispatch_security(EmailChangeRequested {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: current_ip(),
    })
    .await;
    Notification::new(panel.trans("auth.email_change.sent", &[("email", &email)]))
        .status(Status::Info)
        .send()
}

pub(crate) fn blocked_key(panel: &str, user: &str, email: &str) -> String {
    cache_key("halogen.email_change.blocked", &[panel, user, &email.to_lowercase()])
}

// Both links of a change run under it, so that neither reads the address while the other changes it.
pub(crate) async fn in_turn<T, F, Fut>(panel: &str, user: &str, change: F) -> laravel::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = laravel::Result<T>>,
{
    let name = cache_key("halogen.email_change.lock", &[panel, user]);
    cache::lock(&name, LOCK_SECONDS.seconds())?
        .block(LOCK_SECONDS.seconds())
        .get(change)
        .await
}

pub(crate) async fn block(panel: &str, user: &str, email: &str) -> laravel::Result<()> {
    cache::put(&blocked_key(panel, user, email), true, VERIFICATION_MINUTES.minutes()).await
}

pub(crate) async fn is_blocked(panel: &str, user: &str, email: &str) -> laravel::Result<bool> {
    Ok(cache::get::<bool>(&blocked_key(panel, user, email))
        .await?
        .unwrap_or_default())
}

#[derive(Clone, Copy)]
pub(crate) struct EmailChangeRoutes {
    pub(crate) verify: fn(&mut Router),
    pub(crate) revert: fn(&mut Router),
    pub(crate) links: fn(Link, Link) -> laravel::Result<(String, String)>,
}

pub(crate) type Link = [(&'static str, String); 3];
