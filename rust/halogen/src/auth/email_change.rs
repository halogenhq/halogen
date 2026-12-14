//! Email change verification, which [`Panel::email_change_verification`](crate::Panel::email_change_verification)
//! turns on: a new address waits aside, in a signed link mailed to it, until its owner opens the link,
//! and the old address gets a notice with a signed link that reverts the change.
//!
//! Nothing is stored while a change waits: the verification link names the user, the new address and
//! the address it replaces, and works for 60 minutes while the user's address is still the one it
//! replaces, so it works once. The notice's link works for a day: it puts the old address back when
//! the change went through, and blocks the verification link either way, through a cache entry that
//! lasts as long as that link.

use std::future::Future;

use laravel::auth::MustVerifyEmail;
use laravel::cache;
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::url;

use crate::auth::user_param;
use crate::events::{EmailChangeRequested, dispatch_security};
use crate::http::handlers::email_changes;
use crate::http::{PanelUser, throttle};
use crate::mail::{EmailChangeNotice, EmailChangeVerification};
use crate::{Notification, PanelId, Status};

/// How long the link to the new address works.
pub(crate) const VERIFICATION_MINUTES: i64 = 60;

/// How long the old address's link works.
pub(crate) const REVERT_HOURS: i64 = 24;

/// Changes that one user may ask for.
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
    note = "implement `halogen::auth::HasEmailChangeVerification` for `{Self}`"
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
///         halogen::check_current_password(user, &profile.current_password.unwrap_or_default()).await?;
///         halogen::auth::request_email_change(user, &profile.email).await?;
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
/// # Errors
///
/// Fails when the panel has no email change verification, with a `429` and its toast after two
/// requests in a minute, and when the emails can't be queued.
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
    mail::to(Address::new(email))
        .queue(EmailChangeVerification {
            url: verification,
            email: email.to_owned(),
            expires_in_minutes: VERIFICATION_MINUTES,
        })
        .await?;
    mail::to(user)
        .queue(EmailChangeNotice {
            url: revert,
            email: email.to_owned(),
            expires_in_hours: REVERT_HOURS,
        })
        .await?;
    dispatch_security(EmailChangeRequested {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
    })
    .await;
    Notification::new(panel.trans("auth.email_change.sent", &[("email", &email)]))
        .status(Status::Info)
        .send()
}

/// The cache key that blocks the verification link of `user`'s change to `email`.
pub(crate) fn blocked_key(panel: &str, user: &str, email: &str) -> String {
    format!("halogen.email_change.blocked:{panel}|{user}|{}", email.to_lowercase())
}

/// Blocks the verification link of `user`'s change to `email`, for as long as it works.
pub(crate) async fn block(panel: &str, user: &str, email: &str) -> laravel::Result<()> {
    cache::put(&blocked_key(panel, user, email), true, VERIFICATION_MINUTES.minutes()).await
}

/// Whether the old address's link blocked `user`'s change to `email`.
pub(crate) async fn is_blocked(panel: &str, user: &str, email: &str) -> laravel::Result<bool> {
    Ok(cache::get::<bool>(&blocked_key(panel, user, email))
        .await?
        .unwrap_or_default())
}

/// The routes of a panel's email change verification, which
/// [`Panel::email_change_verification`](crate::Panel::email_change_verification) captures where the
/// user type's bounds hold.
#[derive(Clone, Copy)]
pub(crate) struct EmailChangeRoutes {
    /// The new address's link, among the logged-in routes.
    pub(crate) verify: fn(&mut Router),
    /// The old address's link, which works without a login.
    pub(crate) revert: fn(&mut Router),
    /// The signed links of a change, the new address's and the old one's, in the panel that
    /// registered the routes.
    pub(crate) links: fn(Link, Link) -> laravel::Result<(String, String)>,
}

/// The parameters of a change's link: its user, the address it sets and the one it replaces.
pub(crate) type Link = [(&'static str, String); 3];

/// The signed links of a change in the panel `I`: `verify`'s for the new address, which works for 60
/// minutes, and `revert`'s for the old one, which works for a day.
pub(crate) fn links<U, I: PanelId>(verify: Link, revert: Link) -> laravel::Result<(String, String)>
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    Ok((
        url::temporary_signed_route(email_changes::verify::<U, I>, VERIFICATION_MINUTES.minutes(), verify)?,
        url::temporary_signed_route(email_changes::revert::<U, I>, REVERT_HOURS.hours(), revert)?,
    ))
}
