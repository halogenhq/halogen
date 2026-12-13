//! The API's limits after authentication (D49): each call counts against its credential's
//! [`Api::rate_limit`] and its user's, which the user's credentials share, and a write or an action
//! counts against [`Api::write_rate_limit`] too, under keys of their own, through the framework's
//! limiter. A call over one of them is a `429` with `Retry-After`, which it checks before it counts
//! the call against any.

use laravel::rate_limit;

use super::Api;
use crate::ai::resource_server::{AiCaller, Credential};
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Counts a call of `caller` to `panel`'s API, a write when `writes`, against every limit that it
/// falls under.
///
/// # Errors
///
/// A `429` with its headers over a limit, or when the cache store can't count it.
pub(super) async fn attempt<U: PanelUser>(
    panel: &AnyPanel<U>,
    api: &Api,
    caller: &AiCaller<U>,
    writes: bool,
) -> laravel::Result<()> {
    let credential = match &caller.credential {
        Credential::AccessToken { id, .. } => format!("token:{id}"),
        Credential::Oauth { token, .. } => format!("oauth:{token}"),
    };
    let user = format!("user:{}", serde_json::to_string(&caller.user.auth_id())?);
    let mut limits = vec![
        (key(panel, "calls", &credential), api.rate_limit),
        (key(panel, "calls", &user), api.rate_limit),
    ];
    if writes {
        limits.push((key(panel, "writes", &credential), api.write_rate_limit));
        limits.push((key(panel, "writes", &user), api.write_rate_limit));
    }
    for (key, limit) in &limits {
        rate_limit::check(key, *limit).await??;
    }
    for (key, limit) in &limits {
        rate_limit::attempt(key, *limit).await??;
    }
    Ok(())
}

/// The limiter's key of `subject`'s `counter` in `panel`'s API, as `halogen.api|/admin|calls|user:7`.
fn key<U>(panel: &AnyPanel<U>, counter: &str, subject: &str) -> String {
    format!("halogen.api|{}|{counter}|{subject}", panel.channel_path())
}
