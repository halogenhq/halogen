//! AI access to a panel (D48, D49): an AI client signs in as a user of the panel, never as a service
//! account, with a credential whose [`Grant`] narrows, and never widens, what the user may do.
//!
//! - [`Scope`]s say what a client may do, `read`, `write`, `delete` and `actions`, each over every
//!   resource or narrowed to one, as `read:posts`.
//! - [`AiAccess`] is what a resource opens to AI at most, as its `fn ai` declares it.
//! - One access check runs for every AI call: the resource's AI access, the credential's grant and
//!   the policy method that the panel calls for the same operation.
//! - [`AccessTokens`] are the users' personal access tokens, which a host model keeps with
//!   `#[derive(halogen::AccessTokenStore)]` and `halogen:install --ai` writes.
//! - [`Mcp`] holds the panel's settings of its AI access: the tokens' prefix and longest lifetime,
//!   the origins its MCP server accepts besides its own, its tools' rate limits, and its OAuth 2.1
//!   server.
//! - The [resource server](resource_server) authenticates each request to the panel's MCP server
//!   with either credential, and [`oauth`] is the panel's authorization server, with which MCP hosts
//!   connect as a user after the user's consent.

mod access;
pub(crate) mod account;
pub(crate) mod admission;
mod declared;
pub mod oauth;
pub mod resource_server;
mod scope;
pub(crate) mod tokens;
pub(crate) mod tools;

use laravel::rate_limit::Limit;
use laravel::time::{ToSpan, ZonedDateTimeArithmetic};

use crate::action::ActionName;
pub use access::Operation;
pub(crate) use access::{Decision, can};
pub use declared::AiAccess;
pub use oauth::Oauth;
pub use resource_server::{AiCaller, Credential};
pub use scope::{Grant, ParseScopeError, ResourceScope, Scope};
pub use tokens::{
    AccessTokenRow, AccessTokens, NewAccessToken, PendingAccessToken, PersonalAccessToken, TokenCredential,
};
pub use tools::Tool;

/// The prefix of a panel's personal access tokens unless [`Mcp::token_prefix`] sets another.
pub const DEFAULT_TOKEN_PREFIX: &str = "halogen_";

/// The tool calls that a credential, and a user, make a minute unless [`Mcp::rate_limit`] sets
/// another limit.
pub const DEFAULT_RATE_LIMIT: Limit = Limit::per_minute(120);

/// The calls of tools that write or run actions that a credential, and a user, make a minute unless
/// [`Mcp::write_rate_limit`] sets another limit, beside [`DEFAULT_RATE_LIMIT`].
pub const DEFAULT_WRITE_RATE_LIMIT: Limit = Limit::per_minute(30);

/// The settings of a panel's AI access.
///
/// ```
/// use halogen::ai::Mcp;
/// use laravel::time::ToSpan;
///
/// let mcp = Mcp::new()
///     .token_prefix("forge_")
///     .max_token_lifetime(30.days())
///     .allowed_origins(["https://claude.ai"]);
/// assert!(mcp.is_allowed_origin("https://claude.ai", "https://forge.test"));
/// ```
#[derive(Debug, Clone)]
pub struct Mcp {
    pub(crate) token_prefix: String,
    pub(crate) max_token_lifetime: ZonedDateTimeArithmetic,
    allowed_origins: Vec<String>,
    pub(crate) has_oauth: bool,
    pub(crate) has_dynamic_client_registration: bool,
    pub(crate) rate_limit: Limit,
    pub(crate) write_rate_limit: Limit,
    pub(crate) actions: Vec<&'static str>,
}

impl Default for Mcp {
    fn default() -> Self {
        Self {
            token_prefix: DEFAULT_TOKEN_PREFIX.to_owned(),
            max_token_lifetime: 90.days().into(),
            allowed_origins: Vec::new(),
            has_oauth: false,
            has_dynamic_client_registration: false,
            rate_limit: DEFAULT_RATE_LIMIT,
            write_rate_limit: DEFAULT_WRITE_RATE_LIMIT,
            actions: Vec::new(),
        }
    }
}

impl Mcp {
    /// The default settings: tokens prefixed `halogen_` that live 90 days at most, and an MCP server
    /// that accepts requests from the panel's own origin alone.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts each new personal access token with `prefix`, such as `forge_`, so that secret
    /// scanners recognize a leaked token. Tokens made before the change keep working, since the
    /// guard reads a token from its end.
    pub fn token_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.token_prefix = prefix.into();
        self
    }

    /// The longest lifetime of a personal access token, such as `30.days()`: 90 days unless set.
    /// Every token expires, after this lifetime unless its user picks a shorter one.
    pub fn max_token_lifetime(mut self, lifetime: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.max_token_lifetime = lifetime.into();
        self
    }

    /// Lets requests from `origins`, such as `https://claude.ai`, reach the panel's MCP server
    /// besides those from the panel's own origin. A request from any other `Origin` gets a `403`,
    /// as MCP's transport requires against DNS rebinding.
    pub fn allowed_origins<I>(mut self, origins: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        self.allowed_origins = origins.into_iter().map(|origin| normalized(&origin.into())).collect();
        self
    }

    /// Turns on the panel's OAuth 2.1 authorization server, with which MCP hosts such as Claude and
    /// ChatGPT connect as a user after the user allows them on the panel's consent page. Its tables
    /// are the host's, which `#[derive(halogen::OauthStore)]` declares and
    /// [`Panel::oauth`](crate::Panel::oauth) names. Without it, a client connects with a
    /// personal access token alone.
    pub fn oauth(mut self) -> Self {
        self.has_oauth = true;
        self
    }

    /// Lets clients without a Client ID Metadata Document register themselves (RFC 7591) at
    /// `{panel}/oauth/register`, as a fallback for those that predate the documents. Off unless set,
    /// since a registration is a client that nobody vouches for.
    pub fn dynamic_client_registration(mut self) -> Self {
        self.has_dynamic_client_registration = true;
        self
    }

    /// The tool calls that each user may make, across their tokens and clients, 120 a minute unless
    /// set: a call over it is a tool error that says when to try again. Listing the tools and
    /// describing the server don't count.
    pub fn rate_limit(mut self, limit: Limit) -> Self {
        self.rate_limit = limit;
        self
    }

    /// The calls of the tools that write a record or run an action that each user may make, 30 a
    /// minute unless set, which they count against beside [`rate_limit`](Self::rate_limit).
    pub fn write_rate_limit(mut self, limit: Limit) -> Self {
        self.write_rate_limit = limit;
        self
    }

    /// Opens to AI clients, through `run-action` with no resource, the action `A` that the panel adds with
    /// [`Panel::action`](crate::Panel::action), or the one of a page's header, such as a settings
    /// page's, under the page's access check and the action's own, for a credential with `actions` over
    /// every resource. The panel fails to boot when neither has `A`, or when several places do.
    pub fn action<A: ActionName>(mut self) -> Self {
        if !self.actions.contains(&A::NAME) {
            self.actions.push(A::NAME);
        }
        self
    }

    /// Whether a request whose `Origin` header is `origin` may reach the panel's MCP server, whose
    /// own origin is `panel_origin`, such as `https://forge.test`: the panel's own origin or one of
    /// the [`allowed_origins`](Self::allowed_origins). An opaque origin, `null`, never may.
    pub fn is_allowed_origin(&self, origin: &str, panel_origin: &str) -> bool {
        let origin = normalized(origin);
        origin != "null" && (origin == normalized(panel_origin) || self.allowed_origins.contains(&origin))
    }
}

fn normalized(origin: &str) -> String {
    origin.trim().trim_end_matches('/').to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_prefix_tokens_with_halogen_and_keep_them_90_days_at_most() {
        let mcp = Mcp::new();
        assert_eq!(mcp.token_prefix, "halogen_");
        assert_eq!(
            crate::time::exact(mcp.max_token_lifetime),
            std::time::Duration::from_secs(90 * 24 * 60 * 60)
        );
    }

    #[test]
    fn the_mcp_server_accepts_the_panel_s_origin_and_the_allowed_ones() {
        let mcp = Mcp::new().allowed_origins(["https://Claude.ai/"]);
        assert!(mcp.is_allowed_origin("https://forge.test", "https://forge.test/"));
        assert!(mcp.is_allowed_origin("https://claude.ai", "https://forge.test"));
        assert!(!mcp.is_allowed_origin("https://evil.test", "https://forge.test"));
        assert!(!mcp.is_allowed_origin("http://forge.test", "https://forge.test"));
        assert!(!mcp.is_allowed_origin("null", "null"));
    }
}
