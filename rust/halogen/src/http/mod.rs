mod default_home;
mod handlers;
pub(crate) mod memo;
pub(crate) mod middleware;
pub(crate) mod partial;
pub(crate) mod precognition;
pub(crate) mod request_id;
pub(crate) mod routes;
pub(crate) mod user_decisions;

use laravel::rate_limit::{self, Limit};

pub(crate) use self::handlers::dashboard::show as home;
use crate::dashboard::{Dashboard, RegisteredDashboard};
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::{Notification, PanelId, PanelUser, Resource, Status};

pub(crate) fn home_url<U: PanelUser, P: PanelId>() -> laravel::Result<String> {
    laravel::url::route(home::<U, P>, ())
}

pub(crate) fn page_url<P: Page, W: PanelId>() -> laravel::Result<String> {
    laravel::url::route(handlers::pages::show::<P, W>, crate::tenancy::route_params_in::<W>())
}

pub(crate) fn dashboard_url<D: Dashboard, W: PanelId>() -> laravel::Result<String> {
    let params = crate::tenancy::route_params_in::<W>();
    if RegisteredDashboard::<D>::is_home() {
        return laravel::url::route(home::<D::User, W>, params);
    }
    laravel::url::route(handlers::dashboard::page::<D, W>, params)
}

// The policy's method to check once `method` has refused, such as `PostPolicy::view_any`. A policy without `view` answers
// with `update`.
fn policy_method<U: PanelUser>(resource: &dyn Resource<U>, method: &str) -> Option<String> {
    let abilities = resource.authorization().abilities();
    let asked = |method: &str| abilities.iter().find(|ability| ability.method() == method);
    let ability = asked(method).or_else(|| asked("update").filter(|_| method == "view"));
    ability.map(|ability| ability.name())
}

pub(crate) async fn throttle<U: PanelUser>(panel: &AnyPanel<U>, key: &str, limit: Limit) -> laravel::Result<()> {
    let Err(too_many) = rate_limit::attempt(key, limit).await? else {
        return Ok(());
    };
    throttled_toast(panel, too_many.retry_after().as_millis().div_ceil(1000))?;
    Err(too_many.into())
}

pub(crate) fn throttled_toast<U: PanelUser>(panel: &AnyPanel<U>, seconds: u128) -> laravel::Result<()> {
    Notification::new(panel.trans("actions.throttled.title", &[]))
        .body(panel.trans("actions.throttled.body", &[("seconds", &seconds.max(1))]))
        .status(Status::Danger)
        .send()
}
