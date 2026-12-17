use laravel::rate_limit::{self, Limit, TooManyAttempts};

use super::resource_server::AiCaller;
use crate::PanelUser;
use crate::panel::AnyPanel;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) calls: Limit,
    pub(crate) writes: Limit,
}

// Counts a call against the limit of its user, across the credentials that act as them. A client that many users connect
// has one ID, so its own count would be the whole team's. Checks every limit, then takes the call from each with the
// limiter's atomic attempt, so that calls at the same moment never pass one together.
pub(crate) async fn admit<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &AiCaller<U>,
    writes: bool,
    limits: Limits,
    prefix: &str,
) -> laravel::Result<Result<(), TooManyAttempts>> {
    let user = caller.user_key()?;
    let channel = panel.channel_path();
    let mut counted = vec![(key(prefix, &channel, "calls", &user), limits.calls)];
    if writes {
        counted.push((key(prefix, &channel, "writes", &user), limits.writes));
    }
    let mut refused: Option<TooManyAttempts> = None;
    for (key, limit) in &counted {
        if let Err(too_many) = rate_limit::check(key, *limit).await? {
            refused = Some(match refused {
                Some(longest) if longest.retry_after() >= too_many.retry_after() => longest,
                _ => too_many,
            });
        }
    }
    if let Some(too_many) = refused {
        return Ok(Err(too_many));
    }
    for (key, limit) in &counted {
        if let Err(too_many) = rate_limit::attempt(key, *limit).await? {
            return Ok(Err(too_many));
        }
    }
    Ok(Ok(()))
}

fn key(prefix: &str, channel: &str, counter: &str, subject: &str) -> String {
    format!("{prefix}|{channel}|{counter}|{subject}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_and_the_api_count_one_user_under_their_own_prefixes() {
        let mcp = key("halogen.mcp", "/admin", "calls", "user:1");
        let api = key("halogen.api", "/admin", "calls", "user:1");
        assert_eq!(mcp, "halogen.mcp|/admin|calls|user:1");
        assert_eq!(api, "halogen.api|/admin|calls|user:1");
    }
}
