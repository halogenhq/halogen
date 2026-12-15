use laravel::rate_limit::{self, Limit, TooManyAttempts};

use super::resource_server::AiCaller;
use crate::PanelUser;
use crate::panel::AnyPanel;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) calls: Limit,
    pub(crate) writes: Limit,
}

// Checks every limit, then takes the call from each with the limiter's atomic attempt, so that calls at the same moment
// never pass one together.
pub(crate) async fn admit<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &AiCaller<U>,
    writes: bool,
    limits: Limits,
    prefix: &str,
) -> laravel::Result<Result<(), TooManyAttempts>> {
    let subjects = [caller.credential_key(), caller.user_key()?];
    let channel = panel.channel_path();
    let mut counted: Vec<(String, Limit)> = subjects
        .iter()
        .map(|subject| (key(prefix, &channel, "calls", subject), limits.calls))
        .collect();
    if writes {
        counted.extend(
            subjects
                .iter()
                .map(|subject| (key(prefix, &channel, "writes", subject), limits.writes)),
        );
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
    use crate::ai::{Credential, Grant};

    fn oauth(token: &str) -> AiCaller<()> {
        AiCaller {
            user: (),
            grant: Grant::default(),
            credential: Credential::Oauth {
                token: token.to_owned(),
                client: "claude".to_owned(),
            },
        }
    }

    #[test]
    fn a_client_keeps_its_count_across_its_refreshed_tokens() {
        assert_eq!(oauth("1").credential_key(), "oauth:claude");
        assert_eq!(oauth("1").credential_key(), oauth("2").credential_key());
        let token = AiCaller {
            credential: Credential::AccessToken {
                id: "7".to_owned(),
                name: "Claude Code".to_owned(),
            },
            ..oauth("1")
        };
        assert_eq!(token.credential_key(), "token:7");
    }

    #[test]
    fn the_server_and_the_api_count_one_client_under_their_own_prefixes() {
        let subject = oauth("1").credential_key();
        let mcp = key("halogen.mcp", "/admin", "calls", &subject);
        let api = key("halogen.api", "/admin", "calls", &subject);
        assert_eq!(mcp, "halogen.mcp|/admin|calls|oauth:claude");
        assert_eq!(api, "halogen.api|/admin|calls|oauth:claude");
        assert_eq!(mcp.strip_prefix("halogen.mcp"), api.strip_prefix("halogen.api"));
    }
}
