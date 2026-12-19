// An OAuth access token works here when the panel's authorization server issued it for this very URL (RFC 8707): the
// API at the panel's URL, or under the tenant that the request names.

use std::sync::Arc;

use laravel::http::{Method, Middleware, Next, StatusCode, header};
use laravel::prelude::*;

use super::problem::ApiPaths;
use crate::ai::admission::{self, Limits};
use crate::ai::oauth::servers::Server;
use crate::ai::resource_server::{self, AiCaller, Credential};
use crate::ai::{Decision, Scope};
use crate::events::{ACTOR, AuthorizationDenied, Origin, PANEL, dispatch_security};
use crate::http::middleware::panel_access;
use crate::http::user_decisions;
use crate::panel::AnyPanel;
use crate::{Admin, Panel, PanelId, PanelUser};

// RFC 9728, section 3.1.
pub(crate) const METADATA_PATH: &str = "/.well-known/oauth-protected-resource";

// Runs after the API's throttle per address and before its limits per user.
pub(crate) struct AuthenticateApi<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for AuthenticateApi<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            let panel = &self.0;
            let resource = resource_url(panel, &request);
            let Some(bearer) = request.bearer_token() else {
                return Err(unauthorized(&resource, None));
            };
            let audience = Server::Api.called_url(panel, &request);
            let Some(caller) = resource_server::caller(panel, bearer, &[audience.as_str()]).await? else {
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
            user_decisions::enter(&method).await;
            if let Err(error) = panel_access(panel, &caller.user).await?.authorize() {
                dispatch_security(denied()).await;
                return Err(error);
            }
            laravel::context::add_hidden(ACTOR, caller.user.auth_id());
            laravel::context::add_hidden(PANEL, panel.path.clone());
            panel.enter_as(&request, &caller.user);
            panel.share_forms(&request).await;
            if let Err(error) = resource_server::enter_tenant(panel, &caller, &mut request).await {
                if error.status() == StatusCode::FORBIDDEN {
                    dispatch_security(denied()).await;
                }
                return Err(error);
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
            let response = panel.translating(next.run(request)).await;
            if response.status() == StatusCode::FORBIDDEN {
                dispatch_security(denied()).await;
            }
            Ok(response)
        })
    }
}

fn origin(credential: &Credential) -> Origin {
    match credential {
        Credential::AccessToken { id, name } => Origin::Api {
            client: name.clone(),
            token: id.clone(),
        },
        Credential::Oauth { token, name, .. } => Origin::Api {
            client: name.clone(),
            token: token.clone(),
        },
    }
}

pub(crate) fn caller<U: Send + Sync + 'static>(request: &Request) -> laravel::Result<Arc<AiCaller<U>>> {
    request
        .extension::<Arc<AiCaller<U>>>()
        .cloned()
        .ok_or_else(|| laravel::abort(401))
}

// A resource or an operation that `ApiAccess` doesn't open has no route, so it is a `404`.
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

fn unauthorized(resource: &str, error: Option<&str>) -> laravel::Error {
    let mut challenge = format!(
        "Bearer resource_metadata=\"{}\", scope=\"{}\"",
        metadata_url(resource),
        Scope::Read
    );
    let detail = match error {
        Some(error) => {
            challenge.push_str(&format!(", error=\"{error}\""));
            "The credential is unknown, expired, revoked or for another server: send a token that works here."
        }
        None => "Send a personal access token or an OAuth access token in an `Authorization: Bearer` header.",
    };
    laravel::abort_with(401, detail).with_header(header::WWW_AUTHENTICATE, challenge)
}

fn resource_url<U>(panel: &AnyPanel<U>, request: &Request) -> String {
    let path = request.path();
    let resource = ApiPaths::of(panel).resource(path).unwrap_or(path);
    format!("{}{resource}", request.origin())
}

pub(crate) fn metadata_url(resource: &str) -> String {
    resource_server::metadata_url(resource)
}

// It names the panel's authorization server when it has one, which issues tokens for this URL.
pub(crate) async fn metadata<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = format!(
        "{}{}",
        request.origin(),
        request.path().strip_prefix(METADATA_PATH).unwrap_or_default()
    );
    let issuer = panel.ai.oauth.is_some().then(|| panel.root_url(""));
    let metadata = crate::ai::oauth::protected_resource_metadata(&resource, issuer.as_deref(), panel.brand());
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}

pub(crate) fn takes_credentials<U>(panel: &AnyPanel<U>) -> bool {
    panel.ai.access_tokens.is_some() || panel.ai.oauth.is_some()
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
