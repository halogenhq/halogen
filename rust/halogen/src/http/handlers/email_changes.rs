use laravel::http::middleware::ValidateSignature;
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::auth::email_change::{Link, REVERT_HOURS, VERIFICATION_MINUTES, block, in_turn, is_blocked};
use crate::auth::{HasEmailChangeVerification, user_param};
use crate::events::{EmailChangeReverted, EmailChanged, dispatch_security};
use crate::http::handlers::dashboard;
use crate::http::network::ip_network;
use crate::http::throttle;
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

const LIMIT: Limit = Limit::per_minute(6);

pub(crate) fn verify_routes<U, I: PanelId>(route: &mut Router)
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    route
        .get("/email-change/verify", verify::<U, I>)
        .middleware(ValidateSignature);
}

pub(crate) fn revert_routes<U, I: PanelId>(route: &mut Router)
where
    U: PanelUser + HasEmailChangeVerification,
    for<'a> &'a U: Into<Address>,
{
    route
        .get("/email-change/revert", revert::<U, I>)
        .middleware(ValidateSignature);
}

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

#[laravel::query]
pub(crate) struct EmailChangeLink {
    user: String,
    email: String,
    from: String,
}

// Only for the user it was sent to, logged in, while their address is still the one it replaces and the old address's
// link hasn't blocked it.
pub(crate) async fn verify<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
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
    let is_changed = in_turn(&panel.path, &id, || async {
        let Some(mut user) = U::find_for_email_change(user.auth_id()).await? else {
            return Err(laravel::abort(404));
        };
        if user.email_for_verification() != link.from || is_blocked(&panel.path, &id, &link.email).await? {
            return Ok(false);
        }
        user.change_email(&link.email).await?;
        Ok(true)
    })
    .await?;
    if !is_changed {
        expired(&panel)?;
        return Ok(Redirect::to(home));
    }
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

// Whoever is logged in, and it blocks the new address's link when the change hasn't gone through.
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
    let to = panel.login_url();
    let reverted = in_turn(&panel.path, &link.user, || async {
        let Some(mut user) = U::find_for_email_change(id).await? else {
            return Err(laravel::abort(404));
        };
        let current = user.email_for_verification().to_owned();
        if current != link.from && current != link.email {
            return Ok(None);
        }
        block(&panel.path, &link.user, &link.from).await?;
        if current == link.from {
            user.change_email(&link.email).await?;
        }
        Ok(Some(user))
    })
    .await?;
    let Some(user) = reverted else {
        expired(&panel)?;
        return Ok(Redirect::to(to));
    };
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

async fn throttle_link<U: PanelUser>(panel: &AnyPanel<U>, request: &Request, user: &str) -> laravel::Result<()> {
    throttle(
        panel,
        &format!("halogen.email_change.ip:{}|{}", panel.path, ip_network(request)),
        LIMIT,
    )
    .await?;
    throttle(panel, &format!("halogen.email_change:{}|{user}", panel.path), LIMIT).await
}

fn expired<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<()> {
    Notification::new(panel.trans("auth.email_change.expired", &[]))
        .status(Status::Danger)
        .send()
}
