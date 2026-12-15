pub(crate) mod handlers;
pub(crate) mod memo;
pub(crate) mod middleware;
pub(crate) mod precognition;
pub(crate) mod routes;

use laravel::rate_limit::{self, Limit};

pub(crate) use self::handlers::bulk_action_runs::summary as bulk_summary;
pub(crate) use self::handlers::dashboard::show as home;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::{Notification, PanelId, PanelUser, Status};

/// The URL of the panel `P`'s home, its own path, from its home route, which names its domain.
pub(crate) fn home_url<U: PanelUser, P: PanelId>() -> laravel::Result<String> {
    laravel::url::route(home::<U, P>, ())
}

/// The URL of the schema page `P` in the panel `W`, from the page's route there, under the request's
/// tenant.
pub(crate) fn page_url<P: Page, W: PanelId>() -> laravel::Result<String> {
    laravel::url::route(handlers::pages::show::<P, W>, crate::tenancy::route_params_in::<W>())
}

/// Counts an attempt under `key` against `limit`. One over the limit is
/// [`TooManyAttempts`](rate_limit::TooManyAttempts), a `429`, and flashes a danger toast that tells
/// when to try again, which the page shows without leaving.
pub(crate) async fn throttle<U: PanelUser>(panel: &AnyPanel<U>, key: &str, limit: Limit) -> laravel::Result<()> {
    let Err(too_many) = rate_limit::attempt(key, limit).await? else {
        return Ok(());
    };
    let seconds = too_many.retry_after().as_millis().div_ceil(1000).max(1);
    Notification::new(panel.trans("actions.throttled.title", &[]))
        .body(panel.trans("actions.throttled.body", &[("seconds", &seconds)]))
        .status(Status::Danger)
        .send()?;
    Err(too_many.into())
}
