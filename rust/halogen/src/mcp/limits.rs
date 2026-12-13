//! The rate limits of the server's tool calls (T55.6), through the framework's limiter: each
//! credential and each user across their credentials gets [`Mcp::rate_limit`] calls, and the calls
//! that write get [`Mcp::write_rate_limit`] besides. A call over any of them counts against none,
//! and is a tool error that says when to try again. Listing the tools doesn't count.
//!
//! [`Mcp::rate_limit`]: crate::ai::Mcp::rate_limit
//! [`Mcp::write_rate_limit`]: crate::ai::Mcp::write_rate_limit

use laravel::rate_limit::{self, Limit};

use super::server::Caller;
use super::tools::Tool;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Counts a call of `tool` by `caller` against the limits that it falls under, or else answers how
/// many seconds until each of them lets it in again, the longest of their waits.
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
            let seconds = u64::try_from(too_many.retry_after().as_millis().div_ceil(1000))
                .unwrap_or(u64::MAX)
                .max(1);
            wait = Some(wait.map_or(seconds, |longest| longest.max(seconds)));
        }
    }
    if wait.is_some() {
        return Ok(wait);
    }
    for (key, limit) in &limits {
        rate_limit::hit(key, *limit).await?;
    }
    Ok(None)
}
