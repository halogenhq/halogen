use laravel::auth::{Access, Auth};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::Session;

use crate::PanelId;
use crate::auth::{HasImpersonation, impersonation};
use crate::events::{ImpersonationStarted, ImpersonationStopped, dispatch_security};
use crate::http::handlers::dashboard;
use crate::http::network::ip_network;
use crate::http::throttle;
use crate::{Notification, Panel, Status};

const START_LIMIT: Limit = Limit::per_minute(6);

pub(crate) fn start_routes<U: HasImpersonation, I: PanelId>(route: &mut Router) {
    route
        .get("/impersonation/{user}", store::<U, I>)
        .middleware(ValidateSignature);
}

// An impersonated user who hasn't verified their address or passed a second factor still reaches it.
pub(crate) fn stop_routes<U: HasImpersonation, I: PanelId>(route: &mut Router) {
    route.delete("/impersonation", destroy::<U, I>);
}

// The run itself sends the browser there.
const LINK_SECONDS: i64 = 60;

pub(crate) fn link<U: HasImpersonation, I: PanelId>(user: String) -> laravel::Result<String> {
    laravel::url::temporary_signed_route(store::<U, I>, LINK_SECONDS.seconds(), user)
}

// The checks of the action run again here.
pub(crate) async fn store<U: HasImpersonation, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(impersonator): Authenticated<U>,
    Params(user): Params<String>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let actor = serde_json::to_value(impersonator.auth_id())?;
    for key in [
        format!("halogen.impersonation.ip:{}|{}", panel.path, ip_network(&request)),
        format!("halogen.impersonation:{}|{actor}", panel.path),
    ] {
        throttle(&panel, &key, START_LIMIT).await?;
    }
    let id: U::Id = serde_json::from_str(&user).map_err(|_| laravel::abort(404))?;
    let Some(user) = U::find_for_impersonation(id).await? else {
        return Err(laravel::abort(404));
    };
    let denied = |key| Access::deny(panel.trans(key, &[]));
    let access = if impersonation::is_impersonating(&session) || !impersonator.can_impersonate() {
        denied("auth.impersonation.denied")
    } else if user.auth_id() == impersonator.auth_id() || !user.can_be_impersonated() {
        denied("auth.impersonation.protected")
    } else if !panel.access.rule.check(&user).await?.allowed() {
        denied("auth.impersonation.no_access")
    } else {
        Access::allow()
    };
    access.authorize()?;

    auth.login(&user).await?;
    impersonation::begin(&session, &impersonator, &user)?;
    dispatch_security(ImpersonationStarted {
        panel: panel.path.to_string(),
        actor,
        impersonated: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Ok(Redirect::to(laravel::url::route(dashboard::show::<U, I>, ())?))
}

pub(crate) async fn destroy<U: HasImpersonation, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Redirect> {
    let Some(id) = impersonation::impersonator::<U>(&session) else {
        return Err(laravel::abort(404));
    };
    let Some(impersonator) = U::find_for_impersonation(id).await? else {
        return Err(laravel::abort(404));
    };
    auth.login(&impersonator).await?;
    impersonation::end(&session, &impersonator)?;
    dispatch_security(ImpersonationStopped {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(impersonator.auth_id())?,
        impersonated: serde_json::to_value(user.auth_id())?,
    })
    .await;
    Notification::new(panel.trans("auth.impersonation.stopped", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::to(laravel::url::route(dashboard::show::<U, I>, ())?))
}
