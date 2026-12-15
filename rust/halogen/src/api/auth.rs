//! The API's resource server: [`AuthenticateApi`] authenticates each request with a bearer
//! credential, as the MCP server's does, and answers RFC 6750's challenges as problems.
//!
//! - **No credential, or one that doesn't work:** `401` with `WWW-Authenticate: Bearer
//!   resource_metadata=.., scope="read"`, and `error="invalid_token"` when the request sent one. The
//!   metadata (RFC 9728) answers at `/.well-known/oauth-protected-resource{panel}/api`, under the
//!   tenant's segment in a panel with tenants.
//! - **A scope that the credential lacks:** `403` with `error="insufficient_scope"` and the scope to
//!   step up to, from [`authorize`].
//! - **Origin:** none is checked. A bearer token is no credential that a browser sends on its own, and
//!   the API answers no CORS preflight.
//!
//! The API takes the users' personal access tokens. The panel's authorization server issues OAuth
//! tokens for its MCP server alone (RFC 8707), so none of them works here.

use std::sync::Arc;

use laravel::http::{Method, Middleware, Next, StatusCode, header};
use laravel::prelude::*;

use super::problem::ApiPaths;
use crate::ai::admission::{self, Limits};
use crate::ai::resource_server::{self, AiCaller, Credential};
use crate::ai::{Decision, Scope};
use crate::events::{ACTOR, AuthorizationDenied, Origin, PANEL, dispatch_security};
use crate::http::PanelUser;
use crate::http::middleware::panel_access;
use crate::panel::AnyPanel;
use crate::{Admin, Panel, PanelId};

/// The path under a resource's URL of its protected resource's metadata (RFC 9728, section 3.1).
pub(crate) const METADATA_PATH: &str = "/.well-known/oauth-protected-resource";

/// Authenticates a request to the panel's API, then, in a panel with tenants, finds the tenant that
/// its path names among the user's, and keeps the caller for the handlers, which
/// [`caller`] reads. It runs inside the API's throttle per address and before its limits per
/// credential and per user, and a `403` that the request ends with dispatches
/// [`AuthorizationDenied`] with the origin [`Origin::Api`].
pub(crate) struct AuthenticateApi<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for AuthenticateApi<U, P> {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        let panel = &self.0;
        let resource = resource_url(panel, &request);
        let Some(bearer) = request.bearer_token() else {
            return Err(unauthorized(&resource, None));
        };
        let Some(caller) = resource_server::caller(panel, bearer, None).await? else {
            return Err(unauthorized(&resource, Some("invalid_token")));
        };
        let (method, path) = (request.method().clone(), request.uri().path().to_owned());
        let actor = serde_json::to_value(caller.user.auth_id())?;
        let denied = || AuthorizationDenied {
            panel: panel.path.to_string(),
            actor: actor.clone(),
            origin: Origin::current(),
            method: method.to_string(),
            path: path.clone(),
        };
        origin(&caller.credential).enter();
        if let Err(error) = panel_access(panel, &caller.user).await?.authorize() {
            dispatch_security(denied()).await;
            return Err(error);
        }
        laravel::context::add_hidden(ACTOR, caller.user.auth_id());
        laravel::context::add_hidden(PANEL, panel.path.clone());
        panel.enter_as(&request, &caller.user);
        panel.layout.form_defaults.share();
        if let Some(members) = panel.tenancy.members() {
            panel.tenancy.routing(panel.root_url(""), &panel.path).enter();
            let has_tenant = request
                .current_route()
                .is_some_and(|route| route.param("tenant").is_some());
            if has_tenant {
                members
                    .identify(&mut request, &caller.user, panel.tenancy.attribute())
                    .await?;
            }
        }
        if let Some(api) = &panel.ai.api {
            let writes = !matches!(method, Method::GET | Method::HEAD | Method::OPTIONS);
            let limits = Limits {
                calls: api.rate_limit,
                writes: api.write_rate_limit,
            };
            admission::admit(panel, &caller, writes, limits, "halogen.api").await??;
        }
        request.extensions_mut().insert(Arc::new(caller));
        let response = next.run(request).await;
        if response.status() == StatusCode::FORBIDDEN {
            dispatch_security(denied()).await;
        }
        Ok(response)
    }
}

/// The origin of the writes of a call with `credential`: the client is the token's name, or its
/// OAuth client's ID, and the token is its ID.
fn origin(credential: &Credential) -> Origin {
    match credential {
        Credential::AccessToken { id, name } => Origin::Api {
            client: name.clone(),
            token: id.clone(),
        },
        Credential::Oauth { token, client } => Origin::Api {
            client: client.clone(),
            token: token.clone(),
        },
    }
}

/// The caller that [`AuthenticateApi`] authenticated for `request`.
///
/// # Errors
///
/// A `401` outside the API's routes, where nothing authenticated the request.
pub(crate) fn caller<U: Send + Sync + 'static>(request: &Request) -> laravel::Result<Arc<AiCaller<U>>> {
    request
        .extension::<Arc<AiCaller<U>>>()
        .cloned()
        .ok_or_else(|| laravel::abort(401))
}

/// What [`ai::can`](crate::ai::can) decided of a call, as the API answers it: a resource or an
/// operation that the resource's `ApiAccess` doesn't open is a `404`, since it has no route; a scope
/// that the credential lacks a `403` with the challenge that names it; and a policy's denial a `403`
/// with its message.
///
/// # Errors
///
/// When the decision isn't [`Decision::Allowed`].
pub(crate) fn authorize<U>(panel: &AnyPanel<U>, request: &Request, decision: Decision) -> laravel::Result<()> {
    match decision {
        Decision::Allowed => Ok(()),
        Decision::Closed => Err(laravel::abort(404)),
        Decision::InsufficientScope(scope) => Err(laravel::abort_with(
            403,
            format!("The credential doesn't grant `{scope}`: ask for a token that does."),
        )
        .with_header(
            header::WWW_AUTHENTICATE,
            format!(
                "Bearer error=\"insufficient_scope\", scope=\"{scope}\", resource_metadata=\"{}\"",
                metadata_url(&resource_url(panel, request))
            ),
        )),
        Decision::Denied(access) => access.authorize(),
    }
}

/// The `401` of a request to the API at `resource` without a working credential, which asks for
/// one with the least scope, `read`, and says `error` when the request sent one.
fn unauthorized(resource: &str, error: Option<&str>) -> laravel::Error {
    let mut challenge = format!(
        "Bearer resource_metadata=\"{}\", scope=\"{}\"",
        metadata_url(resource),
        Scope::Read
    );
    let detail = match error {
        Some(error) => {
            challenge.push_str(&format!(", error=\"{error}\""));
            "The credential is unknown, expired or revoked: send a personal access token that works."
        }
        None => "Send a personal access token in an `Authorization: Bearer` header.",
    };
    laravel::abort_with(401, detail).with_header(header::WWW_AUTHENTICATE, challenge)
}

/// The URL of the panel's API that `request` calls, its origin and its path up to `/api`: the
/// panel's, or under a tenant, the tenant's.
fn resource_url<U>(panel: &AnyPanel<U>, request: &Request) -> String {
    let path = request.path();
    let resource = ApiPaths::of(panel).resource(path).unwrap_or(path);
    format!("{}{resource}", request.origin())
}

/// The URL of the metadata of the protected resource at `resource` (RFC 9728, section 3.1): the
/// well-known path with the resource's path after it.
pub(crate) fn metadata_url(resource: &str) -> String {
    let origin = resource_server::origin_of(resource);
    format!("{origin}{METADATA_PATH}{}", &resource[origin.len()..])
}

/// The metadata of the panel's API as a protected resource, `GET
/// /.well-known/oauth-protected-resource{panel}/api`: the API's URL, the four scopes and the
/// `Authorization` header as the one way to send a token. It names no authorization server, since
/// the API takes personal access tokens alone.
pub(crate) async fn metadata<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = format!(
        "{}{}",
        request.origin(),
        request.path().strip_prefix(METADATA_PATH).unwrap_or_default()
    );
    let metadata = crate::ai::oauth::protected_resource_metadata(&resource, None, panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

/// Whether `panel` lets the API's callers in at all: an API that takes no credential is one that
/// nobody calls, which the boot refuses.
pub(crate) fn takes_credentials<U>(panel: &AnyPanel<U>) -> bool {
    panel.ai.access_tokens.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_metadata_of_the_api_is_under_the_well_known_path() {
        assert_eq!(
            metadata_url("http://localhost/admin/forge/api"),
            "http://localhost/.well-known/oauth-protected-resource/admin/forge/api"
        );
    }

    #[test]
    fn a_token_s_name_is_the_client_of_its_calls() {
        let credential = Credential::AccessToken {
            id: "01JF".to_owned(),
            name: "Moderation script".to_owned(),
        };
        assert_eq!(
            origin(&credential),
            Origin::Api {
                client: "Moderation script".to_owned(),
                token: "01JF".to_owned(),
            }
        );
    }
}
