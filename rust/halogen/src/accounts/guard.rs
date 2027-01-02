use std::any::type_name;

use laravel::auth::{Authenticatable, RequestGuard};
use laravel::container::Container;
use laravel::http::MiddlewareGroup;
use laravel::session::Session;
use serde_json::Value;

use super::{confirmation, multi_factor_authentication as mfa};
use crate::http::handlers::app_authentication;
use crate::http::middleware::{RunGuard, tab_answers};
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;

// The user whom the host's guard last let in to a panel with this session.
const ENTERED: &str = "halogen.guarded";

// The host's guard, which logs the panel's users in in place of Laravel's session guard.
#[derive(Clone, Copy)]
pub(crate) struct Guard {
    pub(crate) middleware: fn() -> MiddlewareGroup,
    // Why it can't run, since a request that it can't check would answer a 500.
    pub(crate) problem: fn(&Container) -> BoxFuture<'_, Option<String>>,
}

impl Guard {
    pub(crate) fn of<G: RequestGuard>() -> Self {
        Self {
            middleware: || MiddlewareGroup::new().with(RunGuard::<G>::new()),
            problem: |app| {
                Box::pin(async move {
                    Ok(app.resolve::<G>().await.err().map(|error| {
                        format!(
                            "its guard `{}` can't be resolved: register it as a service, such as with `#[singleton]`: \
                             {error}",
                            type_name::<G>()
                        )
                    }))
                })
            },
        }
    }
}

// Laravel's session guard gives the session another ID and CSRF token as somebody logs in. The host's leaves it as it
// was for the user before, so the panel does that here, and drops what the session holds without naming whose it is.
pub(crate) fn enter<U: Authenticatable>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
    is_read_only: bool,
) -> laravel::Result<()> {
    let key = format!("{ENTERED}:{}", panel.path);
    let id = serde_json::to_value(user.auth_id())?;
    match session.get::<Value>(&key) {
        Some(last) if last == id => return Ok(()),
        Some(_) => {
            session.regenerate()?;
            mfa::forget_passed::<U>(session);
            session.forget(app_authentication::SECRET);
            session.forget(confirmation::RETURN);
            session.forget("url.intended");
            tab_answers::forget(session);
        }
        None if is_read_only => return Ok(()),
        None => {}
    }
    session.put(&key, id);
    Ok(())
}
