//! The resource server of the panel's MCP server, `{panel}/mcp` and `{panel}/{tenant}/mcp`: it
//! authenticates each request with a personal access token or an OAuth access token, and answers
//! the challenges of MCP's authorization spec, never the login page.
//!
//! - **No credential, or an invalid one:** `401` with `WWW-Authenticate: Bearer resource_metadata=..,
//!   scope="read"`, which leads the client to the protected resource's metadata (RFC 9728) of the
//!   URL that it called, at `/.well-known/oauth-protected-resource` before the URL's path, and from
//!   there to the panel's authorization server when it has one.
//! - **A scope the credential lacks:** `403` with `error="insufficient_scope"` and the one scope to
//!   step up to, from [`insufficient_scope`].
//! - **Audience (RFC 8707):** an OAuth access token works at the URL that it was issued for, the
//!   panel's MCP URL, which reaches every tenant that its grant does, or one tenant's MCP URL. The
//!   panel's session cookie never does: there is no token passthrough.
//! - **Tenants:** in a panel with tenants a call runs under a tenant's URL, and the panel's own URL
//!   answers `403`. A credential that its user limited to some tenants works under their URLs
//!   alone. Another tenant is a `404`, as one that the user doesn't belong to.
//! - **Origin:** a request whose `Origin` is neither the panel's nor one of
//!   [`Mcp::allowed_origins`] gets `403`, as MCP's transport asks against DNS rebinding.
//!
//! Until the framework's request guards can shape these challenges (U35), the MCP route
//! authenticates itself with this module's `authenticate`, and the tools take the user as a value.

use laravel::http::{HeaderValue, StatusCode, header};
use laravel::prelude::*;

use super::{Grant, Mcp, ResourceScope, Scope, TokenRefusal};
use crate::PanelUser;
use crate::ai::oauth::servers::Server;
use crate::events::{ACTOR, PANEL};
use crate::http::middleware::panel_access;
use crate::panel::AnyPanel;
use crate::panel_user::enter_user;
use crate::tenancy::Identified;

/// Who calls the panel's MCP server: a user of the panel, through a credential whose grant narrows
/// what the user may do.
#[non_exhaustive]
pub struct AiCaller<U> {
    /// The user the client acts as.
    pub user: U,
    /// What the credential lets the client do.
    pub grant: Grant,
    /// The credential.
    pub credential: Credential,
}

impl<U> AiCaller<U> {
    // What a confirmation and a task are bound to. A client keeps its own across the tokens that it refreshes.
    pub(crate) fn credential_key(&self) -> String {
        match &self.credential {
            Credential::AccessToken { id, .. } => format!("token:{id}"),
            Credential::Oauth { client, .. } => format!("oauth:{client}"),
        }
    }
}

impl<U: PanelUser> AiCaller<U> {
    pub(crate) fn user_key(&self) -> laravel::Result<String> {
        Ok(format!("user:{}", serde_json::to_string(&self.user.auth_id())?))
    }
}

impl<U> std::fmt::Debug for AiCaller<U> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiCaller")
            .field("grant", &self.grant)
            .field("credential", &self.credential)
            .finish_non_exhaustive()
    }
}

/// The credential of an [`AiCaller`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Credential {
    /// A personal access token, by its ID and name.
    AccessToken {
        /// The token's ID.
        id: String,
        /// The token's name, such as `Claude Code`.
        name: String,
    },
    /// An OAuth access token, by its row's ID and its client's, with its client's name.
    Oauth {
        /// The token's row's ID.
        token: String,
        /// The ID of its client's row.
        client: String,
        /// The name that the client registered, such as `Claude`, which the consent page showed, or
        /// the ID of its row once the user's consent is gone.
        name: String,
    },
}

pub(crate) fn mcp_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.root_url("/mcp")
}

pub(crate) fn called_url<U: PanelUser>(panel: &AnyPanel<U>, request: &Request) -> String {
    Server::Mcp.called_url(panel, request)
}

// The well-known path precedes the server's own (RFC 9728, section 3.1).
pub(crate) fn metadata_url(resource: &str) -> String {
    let origin = origin_of(resource);
    format!(
        "{origin}/.well-known/oauth-protected-resource{}",
        &resource[origin.len()..]
    )
}

pub(crate) fn origin_of(url: &str) -> &str {
    let after_scheme = url.find("://").map_or(0, |index| index + 3);
    match url[after_scheme..].find('/') {
        Some(index) => &url[..after_scheme + index],
        None => url,
    }
}

// It keeps the user's key and the panel's path in the request's hidden context, as `Authenticate` does.
pub(crate) async fn authenticate<U: PanelUser>(
    panel: &AnyPanel<U>,
    mcp: &Mcp,
    request: &Request,
) -> laravel::Result<Result<AiCaller<U>, Response>> {
    let resource = called_url(panel, request);
    if let Some(origin) = request.header(header::ORIGIN)
        && !mcp.is_allowed_origin(origin, origin_of(&resource))
    {
        return Ok(Err((
            StatusCode::FORBIDDEN,
            "The request's origin may not reach this server.",
        )
            .into_response()));
    }
    let Some(bearer) = request.bearer_token() else {
        return Ok(Err(challenge(&resource, None)));
    };
    // A token of the panel's MCP URL works under each tenant that its grant reaches.
    let root = mcp_url(panel);
    let audiences = [root.as_str(), resource.as_str()];
    let caller = match caller(panel, bearer, &audiences).await? {
        Ok(caller) => caller,
        Err(refusal) => return Ok(Err(challenge(&resource, Some(refusal)))),
    };
    if !panel_access(panel, &caller.user).await?.allowed() {
        return Ok(Err((
            StatusCode::FORBIDDEN,
            "The panel doesn't admit the token's user.",
        )
            .into_response()));
    }
    laravel::context::add_hidden(ACTOR, caller.user.auth_id());
    enter_user(&caller.user).await;
    laravel::context::add_hidden(PANEL, panel.path.clone());
    Ok(Ok(caller))
}

// A personal access token passes at the panel that issued it, and an OAuth token for the `audiences`, one of which it
// was issued for, alone.
pub(crate) async fn caller<U: PanelUser>(
    panel: &AnyPanel<U>,
    bearer: &str,
    audiences: &[&str],
) -> laravel::Result<Result<AiCaller<U>, TokenRefusal>> {
    if let Some(tokens) = &panel.ai.access_tokens {
        match tokens.authenticate(panel, bearer).await? {
            Ok((user, token)) => {
                return Ok(Ok(AiCaller {
                    user,
                    grant: token.grant,
                    credential: Credential::AccessToken {
                        id: token.id,
                        name: token.name,
                    },
                }));
            }
            Err(TokenRefusal::WithoutPanel) => return Ok(Err(TokenRefusal::WithoutPanel)),
            Err(TokenRefusal::Invalid) => {}
        }
    }
    if let Some(oauth) = &panel.ai.oauth
        && let Some((user, token)) = oauth.authenticate(bearer).await?
        && audiences.contains(&token.resource.as_str())
    {
        let name = oauth
            .connected_clients(&user)
            .await?
            .into_iter()
            .find(|connected| connected.client.id == token.client)
            .map_or_else(|| token.client.clone(), |connected| connected.client.name);
        return Ok(Ok(AiCaller {
            user,
            grant: token.grant,
            credential: Credential::Oauth {
                token: token.id,
                client: token.client,
                name,
            },
        }));
    }
    Ok(Err(TokenRefusal::Invalid))
}

// Puts a call under the tenant that its URL names, which must be one of its user's and one that its credential works in.
// Either refusal is the same `404`, so that a credential doesn't tell which tenants exist. In a panel with tenants a call
// runs under one, as the panel's pages do, since its checks and the hooks that answer them hold per tenant.
pub(crate) async fn enter_tenant<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &AiCaller<U>,
    request: &mut Request,
) -> laravel::Result<()> {
    let mut tenant = None;
    if let Some(members) = panel.tenancy.members() {
        let has_tenant = request
            .current_route()
            .is_some_and(|route| route.param("tenant").is_some());
        if !has_tenant {
            return Err(laravel::abort_with(
                403,
                "The panel has tenants: call the server under the URL of one of yours.",
            ));
        }
        panel.tenancy.routing(panel.root_url(""), &panel.path).enter();
        members
            .identify(request, &caller.user, panel.tenancy.attribute())
            .await?;
        tenant = Identified::current().map(|tenant| tenant.id());
    }
    if caller.grant.works_in(tenant.as_deref()) {
        return Ok(());
    }
    if tenant.is_none() {
        return Err(laravel::abort_with(
            403,
            "The credential is limited to some tenants: call the server under the URL of one of them.",
        ));
    }
    Identified::leave();
    Err(laravel::abort(404))
}

pub(crate) fn challenge(resource: &str, refusal: Option<TokenRefusal>) -> Response {
    refuse(StatusCode::UNAUTHORIZED, bearer_challenge(resource, refusal))
}

// RFC 6750's challenge at the server whose URL is `resource`, which describes a token without a panel, since its
// client holds its secret.
pub(crate) fn bearer_challenge(resource: &str, refusal: Option<TokenRefusal>) -> String {
    let mut value = format!(
        "Bearer resource_metadata=\"{}\", scope=\"{}\"",
        metadata_url(resource),
        Scope::Read
    );
    match refusal {
        Some(TokenRefusal::Invalid) => value.push_str(", error=\"invalid_token\""),
        Some(TokenRefusal::WithoutPanel) => value.push_str(&format!(
            ", error=\"invalid_token\", error_description=\"{}\"",
            TokenRefusal::WithoutPanel.description()
        )),
        None => {}
    }
    value
}

/// The `403` of a credential that lacks `scope` at the server whose URL is `resource`, which names
/// the one scope that the client steps up to, with a new consent or a new token.
pub fn insufficient_scope(resource: &str, scope: &ResourceScope) -> Response {
    let value = format!(
        "Bearer error=\"insufficient_scope\", scope=\"{scope}\", resource_metadata=\"{}\"",
        metadata_url(resource)
    );
    refuse(StatusCode::FORBIDDEN, value)
}

fn refuse(status: StatusCode, challenge: String) -> Response {
    let mut response = status.into_response();
    if let Ok(value) = HeaderValue::from_str(&challenge) {
        response.headers_mut().insert(header::WWW_AUTHENTICATE, value);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_origin_of_a_url_keeps_its_scheme_host_and_port() {
        assert_eq!(origin_of("https://forge.test/admin/mcp"), "https://forge.test");
        assert_eq!(origin_of("http://127.0.0.1:8401/admin/mcp"), "http://127.0.0.1:8401");
        assert_eq!(origin_of("https://forge.test"), "https://forge.test");
    }

    #[test]
    fn a_client_keeps_its_key_across_its_refreshed_tokens() {
        let key = |credential| {
            AiCaller {
                user: (),
                grant: Grant::default(),
                credential,
            }
            .credential_key()
        };
        let refreshed = |token: &str| {
            key(Credential::Oauth {
                token: token.to_owned(),
                client: "claude".to_owned(),
                name: "Claude".to_owned(),
            })
        };
        assert_eq!(refreshed("1"), "oauth:claude");
        assert_eq!(refreshed("1"), refreshed("2"));
        assert_eq!(
            key(Credential::AccessToken {
                id: "7".to_owned(),
                name: "Claude Code".to_owned(),
            }),
            "token:7"
        );
    }
}
