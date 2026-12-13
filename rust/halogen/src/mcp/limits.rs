//! The rate limits of the server's tool calls (T55.6), through the framework's limiter: each
//! credential and each user across their credentials gets [`Mcp::rate_limit`] calls, and the calls
//! that write get [`Mcp::write_rate_limit`] besides. A call over any of them is a tool error that
//! says when to try again, and counts against none, unless calls at the same moment took the last
//! of a limit between its check and its count. Listing the tools doesn't count.
//!
//! [`Mcp::rate_limit`]: crate::ai::Mcp::rate_limit
//! [`Mcp::write_rate_limit`]: crate::ai::Mcp::write_rate_limit

use laravel::rate_limit::{self, Limit, TooManyAttempts};

use super::server::Caller;
use super::tools::Tool;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Counts a call of `tool` by `caller` against the limits that it falls under, or else answers how
/// many seconds until each of them lets it in again, the longest of their waits. It checks every
/// limit first, then takes the call from each with the limiter's atomic attempt, so calls at the same
/// moment never pass a limit together.
///
/// # Errors
///
/// Fails when the limiter's cache store can't be read or written.
pub(super) async fn admit<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    tool: Tool,
) -> laravel::Result<Option<u64>> {
    let mcp = panel.mcp_settings();
    let subjects = [
        format!("credential:{}", caller.credential_key()),
        format!("user:{}", caller.user_key()),
    ];
    let mut limits: Vec<(String, Limit)> = subjects
        .iter()
        .map(|subject| (format!("halogen.mcp:{}|{subject}", panel.path), mcp.rate_limit))
        .collect();
    if tool.writes() {
        limits.extend(subjects.iter().map(|subject| {
            (
                format!("halogen.mcp.write:{}|{subject}", panel.path),
                mcp.write_rate_limit,
            )
        }));
    }
    let mut wait: Option<u64> = None;
    for (key, limit) in &limits {
        if let Err(too_many) = rate_limit::check(key, *limit).await? {
            wait = Some(longest(wait, &too_many));
        }
    }
    if wait.is_some() {
        return Ok(wait);
    }
    for (key, limit) in &limits {
        if let Err(too_many) = rate_limit::attempt(key, *limit).await? {
            return Ok(Some(longest(None, &too_many)));
        }
    }
    Ok(None)
}

/// The longer of `wait` and how many whole seconds `too_many` asks to wait, one at least.
fn longest(wait: Option<u64>, too_many: &TooManyAttempts) -> u64 {
    let seconds = u64::try_from(too_many.retry_after().as_millis().div_ceil(1000))
        .unwrap_or(u64::MAX)
        .max(1);
    wait.map_or(seconds, |longest| longest.max(seconds))
}
