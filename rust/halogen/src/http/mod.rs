pub(crate) mod handlers;
pub(crate) mod memo;
pub(crate) mod middleware;
pub(crate) mod precognition;
pub(crate) mod routes;

use laravel::auth::Authenticatable;
use laravel::rate_limit::{self, Limit};
use serde::Serialize;

pub(crate) use self::handlers::bulk_action_runs::summary as bulk_summary;
pub(crate) use self::handlers::dashboard::show as home;
use crate::panel::AnyPanel;
use crate::{Notification, PanelId, Status};

/// A user of a panel: the host's authenticatable model, which the panel shares with its pages. Every
/// type that is `Authenticatable` and `Serialize` is one, so that a plugin or a helper generic over
/// the panel's users bounds its user type with `U: PanelUser`.
pub trait PanelUser: Authenticatable + Serialize {}

impl<U: Authenticatable + Serialize> PanelUser for U {}

/// The URL of the panel `P`'s home, its own path, from its home route, which names its domain.
pub(crate) fn home_url<U: PanelUser, P: PanelId>() -> laravel::Result<String> {
    laravel::url::route(home::<U, P>, ())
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
