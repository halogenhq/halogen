//! What the panel opens to scripts and AI clients: the users' personal access tokens, the MCP
//! server and its OAuth authorization server, and the HTTP API.

use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::ai::oauth::OauthStore;
use crate::ai::oauth::enterprise::EnterpriseIdentityStore;
use crate::ai::{AccessTokenStore, AccessTokens, Mcp, Oauth};
use crate::api::Api;
use crate::http::PanelUser;
use crate::panel_id::PanelId;

pub(crate) struct Ai<U> {
    pub(crate) access_tokens: Option<AccessTokens<U>>,
    pub(crate) mcp: Option<Mcp>,
    /// The tables of the panel's authorization server.
    pub(crate) oauth: Option<Oauth<U>>,
    pub(crate) api: Option<Api>,
    /// The API's OpenAPI document, built once the panel serves it.
    pub(crate) openapi: Arc<OnceLock<String>>,
}

impl<U> Default for Ai<U> {
    fn default() -> Self {
        Self {
            access_tokens: None,
            mcp: None,
            oauth: None,
            api: None,
            openapi: Arc::default(),
        }
    }
}

impl<U> Clone for Ai<U> {
    fn clone(&self) -> Self {
        Self {
            access_tokens: self.access_tokens.clone(),
            mcp: self.mcp.clone(),
            oauth: self.oauth.clone(),
            api: self.api.clone(),
            openapi: Arc::clone(&self.openapi),
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Keeps the users' personal access tokens, with which AI clients act as them, in the table of the
    /// model `S`, which `#[halogen::access_token]` declares and `halogen:install --ai` writes.
    /// `halogen:prune` deletes the tokens that expired or were revoked more than a day ago.
    pub fn access_tokens<S: AccessTokenStore<U>>(mut self) -> Self {
        self.checks.sets("access_tokens");
        self.ai.access_tokens = Some(AccessTokens::of::<S>());
        self
    }

    /// Serves the panel's MCP server at `{panel}/mcp`, with `mcp`'s settings, such as
    /// `Mcp::new().token_prefix("forge_").max_token_lifetime(30.days())`, through which AI clients
    /// act as the panel's users with a [personal access token](Panel::access_tokens) or, with
    /// [`Mcp::oauth`], an OAuth access token, each within its grant. The route has no session and no
    /// CSRF token: the resource server authenticates each request, and answers a client without a
    /// credential with MCP's `401` challenge rather than the login page. The protected resource's
    /// metadata answers at `/.well-known/oauth-protected-resource{panel}/mcp`. Each resource opens
    /// what its [`McpAccess`](crate::mcp::McpAccess) declares, its reads by default.
    pub fn mcp(mut self, mcp: Mcp) -> Self {
        self.checks.sets("mcp");
        self.ai.mcp = Some(mcp);
        self
    }

    /// Serves the panel's HTTP API at `{panel}/api`, or in a panel with tenants under each tenant at
    /// `{panel}/{tenant}/api`, with `api`'s settings, such as `Api::new().search()`, through which
    /// scripts act as the panel's users with a [personal access token](Panel::access_tokens), within
    /// its scopes and the user's policies. Its routes have no session, no CSRF token and no Inertia:
    /// a request without a credential gets a `401` challenge as a problem, never the login page. Each
    /// resource opens what its [`ApiAccess`](crate::api::ApiAccess) declares, nothing by default, and
    /// `GET {panel}/api/openapi.json` describes it.
    ///
    /// The panel fails to boot when it keeps no personal access tokens, which the API takes.
    pub fn api(mut self, api: Api) -> Self {
        self.checks.sets("api");
        self.ai.api = Some(api);
        self
    }

    /// Keeps the tables of the panel's OAuth 2.1 authorization server, which [`Mcp::oauth`] turns
    /// on, in the host type `S`, which `#[halogen::oauth_store]` declares over the models that
    /// `halogen:install --ai` writes: the clients, the users' consents, the authorization codes,
    /// the tokens, and the links between an organization's identity provider's users and the panel's,
    /// which its grant finds a user through. `halogen:prune` deletes the codes and tokens that expired
    /// or were revoked more than a day ago.
    pub fn oauth_store<S: OauthStore<U> + EnterpriseIdentityStore<U>>(mut self) -> Self {
        self.checks.sets("oauth_store");
        self.ai.oauth = Some(Oauth::of::<S>());
        self
    }
}

impl<U> AnyPanel<U> {
    /// The settings of the panel's AI access: those that [`mcp`](Panel::mcp) set, or the defaults.
    pub(crate) fn mcp_settings(&self) -> Cow<'_, Mcp> {
        self.ai
            .mcp
            .as_ref()
            .map_or_else(|| Cow::Owned(Mcp::default()), Cow::Borrowed)
    }
}

/// What keeps the panel's MCP server or its HTTP API from serving.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = mcp_problems(panel);
    problems.extend(api_problems(panel));
    problems
}

/// What keeps the panel's MCP server from authenticating anyone: no credential that it could
/// accept, or an OAuth server without its tables, or tables without the server.
fn mcp_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    let has_oauth = panel.ai.mcp.as_ref().is_some_and(|mcp| mcp.has_oauth);
    if let Some(mcp) = &panel.ai.mcp {
        if panel.ai.access_tokens.is_none() && !mcp.has_oauth {
            problems.push(
                "its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, \
                 or turn OAuth on with `Mcp::new().oauth()`"
                    .to_owned(),
            );
        }
        if mcp.has_dynamic_client_registration && !mcp.has_oauth {
            problems.push(
                "it lets clients register without an authorization server: add `.oauth()` to its `Mcp`".to_owned(),
            );
        }
        problems.extend(page_action_problems(panel, "its MCP server opens", &mcp.actions));
    }
    if has_oauth && panel.ai.oauth.is_none() {
        problems.push(
            "its MCP server turns OAuth on without the server's tables: name them with `.oauth_store::<S>()`, \
             which `halogen:install --ai` writes"
                .to_owned(),
        );
    }
    if !has_oauth && panel.ai.oauth.is_some() {
        problems.push(
            "it names the OAuth server's tables, but no MCP server turns OAuth on: add `.mcp(Mcp::new().oauth())`"
                .to_owned(),
        );
    }
    problems
}

/// What keeps the panel's HTTP API from serving: no credential that it takes, a resource whose
/// slug its own paths shadow, an action of a page that no page or several run, and a search whose
/// results lead to pages that a panel without UI has none of.
fn api_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let Some(api) = &panel.ai.api else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    if !crate::api::auth::takes_credentials(panel) {
        problems.push(
            "its API takes personal access tokens, which the panel keeps none of: add \
             `.access_tokens::<S>()`, with the model that `halogen:install --ai` writes"
                .to_owned(),
        );
    }
    for resource in &panel.resources {
        let slug = resource.identity().slug();
        if resource.schema().api_access().is_open() && crate::api::routes::SEGMENTS.contains(&slug) {
            problems.push(format!(
                "the `{slug}` resource opens to the API, whose own `/{slug}` path would shadow it: give it \
                 another slug"
            ));
        }
    }
    problems.extend(page_action_problems(panel, "its API serves", &api.actions));
    if api.has_search && !panel.has_ui {
        problems.push(
            "its API searches the records with the global search, whose results lead to pages that a panel \
             without UI has none of: drop `.search()`"
                .to_owned(),
        );
    }
    problems
}

/// The page actions of `names`, which an interface such as the API serves, that no page of the
/// panel runs, or that several pages run, so that the interface can't tell which page's checks
/// apply.
fn page_action_problems<U: PanelUser>(panel: &AnyPanel<U>, interface: &str, names: &[&'static str]) -> Vec<String> {
    let mut problems = Vec::new();
    for name in names {
        let pages: Vec<&str> = panel
            .page_actions
            .iter()
            .filter(|runner| (runner.names)(panel).iter().any(|action| action == name))
            .filter_map(|runner| {
                let page = panel.pages.iter().find(|page| page.page_type() == runner.page)?;
                Some(page.slug())
            })
            .collect();
        match pages.as_slice() {
            [] => problems.push(format!(
                "{interface} the action `{name}`, which no page of the panel runs: add it to a page's header \
                 actions, or drop `.action::<A>()`"
            )),
            [_] => {}
            pages => problems.push(format!(
                "{interface} the action `{name}`, which the pages {} all run: keep it in one page's header",
                pages
                    .iter()
                    .map(|page| format!("`{page}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
    problems
}
