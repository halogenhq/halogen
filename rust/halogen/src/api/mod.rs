//! The panel's HTTP API: one more door into the panel's own handlers, beside its pages and its MCP
//! server, which [`Panel::api`](crate::Panel::api) turns on with [`Api`]'s settings and a resource
//! opens to scripts with [`ApiAccess`].
//!
//! - **Routes:** `{panel}/api`, or `{panel}/{tenant}/api` in a panel with tenants, outside the
//!   panel's session, CSRF check and Inertia, behind a throttle per address, a body limit and the
//!   resource server, which authenticates a bearer credential and answers a request without one
//!   with a `401` challenge, never the login page.
//! - **Errors:** every error is RFC 9457's `application/problem+json`, a `422` with one entry per
//!   failed input and its JSON Pointer.
//! - **Description:** `GET {panel}/api/openapi.json` is an OpenAPI 3.1 document of what the panel
//!   opens, which `halogen:openapi` writes to a file.

mod access;
pub(crate) mod auth;
pub(crate) mod handlers;
mod limits;
pub(crate) mod openapi;
pub(crate) mod problem;
pub(crate) mod routes;

use laravel::rate_limit::Limit;

pub use self::access::ApiAccess;
use crate::action::ActionName;

/// The calls that one credential, and one user across their credentials, make a minute unless
/// [`Api::rate_limit`] sets another limit, as many as the MCP server's tool calls.
const RATE_LIMIT: Limit = Limit::per_minute(120);

/// The writes and actions among them unless [`Api::write_rate_limit`] sets another limit.
const WRITE_RATE_LIMIT: Limit = Limit::per_minute(30);

/// The settings of a panel's HTTP API, which [`Panel::api`](crate::Panel::api) serves at
/// `{panel}/api`, or under each tenant at `{panel}/{tenant}/api`:
///
/// ```
/// use halogen::api::Api;
/// use laravel::rate_limit::Limit;
///
/// let api = Api::new()
///     .rate_limit(Limit::per_minute(300))
///     .write_rate_limit(Limit::per_minute(20))
///     .search();
/// # let _ = api;
/// ```
///
/// A script calls it with a personal access token of one of the panel's users, whose scopes narrow
/// what the user may do, and reaches a resource only as far as its [`ApiAccess`] opens it.
#[derive(Debug, Clone)]
pub struct Api {
    pub(crate) rate_limit: Limit,
    pub(crate) write_rate_limit: Limit,
    pub(crate) has_search: bool,
    pub(crate) actions: Vec<&'static str>,
}

impl Default for Api {
    fn default() -> Self {
        Self {
            rate_limit: RATE_LIMIT,
            write_rate_limit: WRITE_RATE_LIMIT,
            has_search: false,
            actions: Vec::new(),
        }
    }
}

impl Api {
    /// The default settings: 120 calls a minute per credential and per user, of which 30 may write
    /// or run actions, with no search and no action of a page.
    pub fn new() -> Self {
        Self::default()
    }

    /// The calls that one credential, and one user across their credentials, make within `limit`,
    /// such as `Limit::per_minute(300)`. A call over it is a `429` with `Retry-After`.
    #[must_use]
    pub fn rate_limit(mut self, limit: Limit) -> Self {
        self.rate_limit = limit;
        self
    }

    /// The writes and actions among those calls, counted apart within `limit`, which is smaller
    /// than [`rate_limit`](Self::rate_limit)'s.
    #[must_use]
    pub fn write_rate_limit(mut self, limit: Limit) -> Self {
        self.write_rate_limit = limit;
        self
    }

    /// Serves `GET {panel}/api/search?search=`, the panel's global search over the resources whose
    /// [`ApiAccess`] opens their reads, apart from the MCP server's search.
    #[must_use]
    pub fn search(mut self) -> Self {
        self.has_search = true;
        self
    }

    /// Serves the header action `A` of one of the panel's pages at `POST {panel}/api/actions/{name}`,
    /// under the page's access check and the action's own. The panel fails to boot when no page of
    /// its runs `A`, or when several do.
    #[must_use]
    pub fn action<A: ActionName>(mut self) -> Self {
        if !self.actions.contains(&A::NAME) {
            self.actions.push(A::NAME);
        }
        self
    }
}
