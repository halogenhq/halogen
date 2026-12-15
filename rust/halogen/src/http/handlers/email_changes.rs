//! The links of the panel's email change verification, which
//! [`Panel::email_change_verification`] adds and
//! [`request_email_change`](crate::auth::request_email_change) mails: the new address's, which makes
//! it the user's, and the old address's, which reverts the change. Both are signed, behind
//! `ValidateSignature`.

use laravel::http::middleware::ValidateSignature;
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::PanelId;
use crate::auth::email_change::{Link, REVERT_HOURS, VERIFICATION_MINUTES, block, is_blocked};
use crate::auth::{HasEmailChangeVerification, user_param};
use crate::events::{EmailChangeReverted, EmailChanged, dispatch_security};
use crate::http::handlers::dashboard;
use crate::http::{PanelUser, throttle};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};

/// Openings of the links from one IP address, and for one user.
const LIMIT: Limit = Limit::per_minute(6);

/// The new address's link, which the panel's logged-in routes add.
pub(crate) fn verify_routes<U, I: PanelId>(route: &mut Router)
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    route
        .get("/email-change/verify", verify::<U, I>)
        .middleware(ValidateSignature);
}

/// The old address's link, which works without a login.
pub(crate) fn revert_routes<U, I: PanelId>(route: &mut Router)
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    route
        .get("/email-change/revert", revert::<U, I>)
        .middleware(ValidateSignature);
}

/// The signed links of a change in the panel `I`: `verify`'s for the new address, which works for 60
/// minutes, and `revert`'s for the old one, which works for a day.
pub(crate) fn links<U, I: PanelId>(verify_link: Link, revert_link: Link) -> laravel::Result<(String, String)>
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    Ok((
        laravel::url::temporary_signed_route(verify::<U, I>, VERIFICATION_MINUTES.minutes(), verify_link)?,
        laravel::url::temporary_signed_route(revert::<U, I>, REVERT_HOURS.hours(), revert_link)?,
    ))
}

/// What a link names: the user, the address it makes theirs, and the one that it replaces.
#[laravel::query]
pub(crate) struct EmailChangeLink {
    user: String,
    email: String,
    from: String,
}

/// Makes the new address the user's, `GET {panel}/email-change/verify`, which the link mailed to it
/// opens: for the user it was sent to, logged in, while their address is still the one it replaces
/// and the old address's link hasn't blocked it. It dispatches [`EmailChanged`]. A link that no
/// longer works leads home with a toast that says so, and a link for another user is a `403`.
pub(crate) async fn verify<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    Query(link): Query<EmailChangeLink>,
    request: Request,
) -> laravel::Result<Redirect>
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    let id = user_param(&user)?;
    throttle_link(&panel, &request, &link.user).await?;
    laravel::abort_unless(link.user == id, 403)?;
    let home = laravel::url::route(dashboard::show::<U, I>, ())?;
    if user.email_for_verification() != link.from || is_blocked(&panel.path, &id, &link.email).await? {
        expired(&panel)?;
        return Ok(Redirect::to(home));
    }
    user.change_email(&link.email).await?;
    dispatch_security(EmailChanged {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Notification::new(panel.trans("auth.email_change.verified", &[("email", &link.email)]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::to(home))
}

/// Keeps the old address, `GET {panel}/email-change/revert`, which the notice mailed to it opens,
/// whoever is logged in: it puts the address back when the change went through, and blocks the new
/// address's link otherwise. It dispatches [`EmailChangeReverted`]. A link whose change was replaced
/// by another leads to the login page with a toast that says it no longer works.
pub(crate) async fn revert<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Query(link): Query<EmailChangeLink>,
    request: Request,
) -> laravel::Result<Redirect>
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    throttle_link(&panel, &request, &link.user).await?;
    let id: U::Id = serde_json::from_str(&link.user).map_err(|_| laravel::abort(403))?;
    let Some(mut user) = U::find_for_email_change(id).await? else {
        return Err(laravel::abort(404));
    };
    let to = panel.login_url();
    let current = user.email_for_verification().to_owned();
    if current != link.from && current != link.email {
        expired(&panel)?;
        return Ok(Redirect::to(to));
    }
    block(&panel.path, &link.user, &link.from).await?;
    if current == link.from {
        user.change_email(&link.email).await?;
    }
    dispatch_security(EmailChangeReverted {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Notification::new(panel.trans("auth.email_change.reverted", &[("email", &link.email)]))
        .status(Status::Success)
        .persistent()
        .send()?;
    Ok(Redirect::to(to))
}

/// Counts an opening against the address's and the user's limits.
async fn throttle_link<U: PanelUser>(panel: &AnyPanel<U>, request: &Request, user: &str) -> laravel::Result<()> {
    throttle(
        panel,
        &format!("halogen.email_change.ip:{}|{}", panel.path, request.ip()),
        LIMIT,
    )
    .await?;
    throttle(panel, &format!("halogen.email_change:{}|{user}", panel.path), LIMIT).await
}

/// Says that the link no longer works.
fn expired<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<()> {
    Notification::new(panel.trans("auth.email_change.expired", &[]))
        .status(Status::Danger)
        .send()
}
