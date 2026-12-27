use laravel::auth::{Access, Auth};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::Session;
use serde_json::Value;

use crate::PanelId;
use crate::accounts::impersonation::Impersonation;
use crate::accounts::{HasImpersonation, idle, impersonation, user_param};
use crate::events::{ImpersonationStarted, ImpersonationStopped, dispatch_security};
use crate::http::handlers::dashboard;
use crate::http::throttle;
use crate::resource::BoxFuture;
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

pub(crate) fn link<U: HasImpersonation, I: PanelId>(user: String, by: String) -> laravel::Result<String> {
    laravel::url::temporary_signed_route(store::<U, I>, LINK_SECONDS.seconds(), [("user", user), ("by", by)])
}

pub(crate) fn impersonator<U: HasImpersonation>(id: Value) -> BoxFuture<'static, Option<U>> {
    Box::pin(async move {
        let found = U::find_for_impersonation(serde_json::from_value(id)?).await?;
        Ok(found.filter(U::can_impersonate))
    })
}

#[laravel::query]
pub(crate) struct ImpersonationLink {
    // The key of the user who ran the action.
    by: Option<String>,
}

// The checks of the action run again here.
pub(crate) async fn store<U: HasImpersonation, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(impersonator): Authenticated<U>,
    Params(user): Params<String>,
    Query(link): Query<ImpersonationLink>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let actor = serde_json::to_value(impersonator.auth_id())?;
    for key in [
        format!("halogen.impersonation.ip:{}|{}", panel.path, request.ip_network()),
        format!("halogen.impersonation:{}|{actor}", panel.path),
    ] {
        throttle(&panel, &key, START_LIMIT).await?;
    }
    let id: U::Id = serde_json::from_str(&user).map_err(|_| laravel::abort(404))?;
    let Some(user) = U::find_for_impersonation(id).await? else {
        return Err(laravel::abort(404));
    };
    let denied = |key| Access::deny(panel.trans(key, &[]));
    let is_own = link.by == Some(user_param(&impersonator)?);
    let access = if !is_own || impersonation::is_impersonating(&session) || !impersonator.can_impersonate() {
        denied("auth.impersonation.denied")
    } else if user.auth_id() == impersonator.auth_id() || !user.can_be_impersonated() {
        denied("auth.impersonation.protected")
    } else if !panel.access.rule.check(&user).await?.allowed() {
        denied("auth.impersonation.no_access")
    } else {
        Access::allow()
    };
    access.authorize()?;

    idle::start_impersonation::<U>(&session, actor.clone());
    auth.login(&user).await?;
    impersonation::begin(&panel, &session, &impersonator, &user).await?;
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
    request: Request,
) -> laravel::Result<Redirect> {
    let Some((id, impersonation)) = impersonation::impersonator::<U>(&session).zip(Impersonation::of(&session)) else {
        return Err(laravel::abort(404));
    };
    laravel::abort_unless(impersonation.is_in(&panel) && impersonation.is_as(&user)?, 404)?;
    let Some(impersonator) = U::find_for_impersonation(id).await? else {
        return Err(laravel::abort(404));
    };
    auth.login(&impersonator).await?;
    impersonation::end(&session, &impersonation, &impersonator).await?;
    dispatch_security(ImpersonationStopped {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(impersonator.auth_id())?,
        impersonated: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Notification::new(panel.trans("auth.impersonation.stopped", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::to(laravel::url::route(dashboard::show::<U, I>, ())?))
}
