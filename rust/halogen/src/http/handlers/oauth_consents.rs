// Served with `frame-ancestors 'none'`, so that no other site frames the page to trick a click. Every answer carries
// RFC 9207's `iss`.

use std::collections::BTreeSet;

use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::http::{StatusCode, header};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::ai::account::Offer;
use crate::ai::oauth::{
    AuthorizationError, AuthorizationRequest, OauthClient, PendingAuthorization, is_redirect_uri, redirect_with,
};
use crate::ai::resource_server::mcp_url;
use crate::ai::{Grant, Mcp, Oauth, Scope};
use crate::hash::sha256_hex;
use crate::panel::AnyPanel;
use crate::schema::{AiScope, ConsentResource, ConsentScope, OauthClientInfo, PageComponent};
use crate::{Panel, PanelId, PanelUser};

// In the cache, not the session, which each request writes whole as it ends: one that overlapped the consent page would
// drop the pending request.
const PENDING: &str = "halogen.oauth_request";

const PENDING_MINUTES: i64 = 10;

const PENDING_ID_LENGTH: usize = 40;

#[laravel::input]
pub(crate) struct ConsentAnswer {
    request: String,
    #[serde(default)]
    allow: bool,
    #[serde(default)]
    scopes: Vec<String>,
    #[serde(default)]
    resources: Vec<String>,
    #[serde(default)]
    tenants: Vec<String>,
}

// An untrusted client or redirect URI shows an error and goes nowhere. Any other wrong request goes back to the client
// with its error.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    let (mcp, oauth) = server(&panel)?;
    let issuer = panel.root_url("");
    let invalid = |error: AuthorizationError| match error {
        AuthorizationError::Invalid(message) => laravel::abort_with(400, message),
        AuthorizationError::Redirect { description, .. } => laravel::abort_with(400, description),
    };
    let asked = AuthorizationRequest::parse(request.uri().query().unwrap_or_default())
        .map_err(|message| laravel::abort_with(400, message))?;
    let client = oauth
        .client(mcp, asked.client_id().map_err(invalid)?)
        .await
        .map_err(|error| laravel::abort_with(400, error.description))?;
    let redirect_uri = asked.redirect_uri(&client.redirect_uris).map_err(invalid)?;
    let state = asked.get("state");
    let pending = match asked.validate(&client.id, &client.client_id, redirect_uri, &mcp_url(&panel)) {
        Ok(pending) => pending,
        Err(AuthorizationError::Redirect { error, description }) => {
            let mut params = vec![("error", error), ("error_description", description.as_str())];
            params.extend(state.map(|state| ("state", state)));
            params.push(("iss", &issuer));
            return send_back(&request, redirect_with(redirect_uri, &params));
        }
        Err(error) => return Err(invalid(error)),
    };

    let consent = oauth.consent(&user, &client).await?;
    let offer = Offer::of_client(&panel, &user).await?;
    let is_offered = pending.grant.scopes().all(|asked| offer.offers(asked.scope));
    if is_offered && let Some(consent) = &consent {
        let grant = pending.grant.clone().where_allowed(consent);
        if grant.is_within(consent) {
            let code = oauth.issue_code(&user, &pending, grant).await?;
            return send_back(&request, answer_url(&pending, &issuer, Ok(&code)));
        }
    }

    let id = laravel::str::random(PENDING_ID_LENGTH);
    let key = key(&panel.path, &user, &request.session()?.id(), &id)?;
    cache::put(&key, &pending, PENDING_MINUTES.minutes()).await?;
    let scopes: Vec<ConsentScope> = Scope::ALL
        .into_iter()
        .filter(|scope| offer.offers(*scope) && pending.grant.scopes().any(|asked| asked.scope == *scope))
        .map(|scope| ConsentScope {
            scope: wire(scope),
            label: panel.trans(label(scope), &[]),
            is_granted: consent
                .as_ref()
                .is_some_and(|consent| consent.scopes().any(|granted| granted.scope == scope)),
        })
        .collect();
    let mut selected_resources: Vec<String> = pending
        .grant
        .scopes()
        .filter_map(|asked| asked.resource.clone())
        .collect();
    selected_resources.dedup();
    let mut props = props! {
        url => panel.root_url(PATH),
        request => id,
        client => client_info(&client),
        redirectUri => pending.redirect_uri.clone(),
        scopes => scopes,
        resources => consent_resources(&offer),
        selectedResources => selected_resources,
        isStepUp => consent.is_some(),
    };
    if let Some(tenants) = offer.tenant_options() {
        props = props.with("tenantOptions", tenants);
    }
    if let Some(selected) = consent.as_ref().and_then(|consent| selected_tenants(consent, &offer)) {
        props = props.with("selectedTenants", selected);
    }
    let page = inertia::render(PageComponent::OauthAuthorize, props).without_ssr();
    let mut response = page.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "no-store".parse()?);
    headers.insert(header::X_FRAME_OPTIONS, "DENY".parse()?);
    headers.append(header::CONTENT_SECURITY_POLICY, "frame-ancestors 'none'".parse()?);
    Ok(response)
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Response> {
    let (mcp, oauth) = server(&panel)?;
    request.load_input().await?;
    let answer: ConsentAnswer = request.parse()?;
    let key = key(&panel.path, &user, &request.session()?.id(), &answer.request)?;
    let pending = take(&key)
        .await?
        .ok_or_else(|| laravel::abort_with(400, panel.trans("oauth.consent.expired", &[])))?;
    let issuer = panel.root_url("");
    // A forged answer may tick a scope or a resource that the page didn't show.
    let offer = Offer::of_client(&panel, &user).await?;
    let ticked: Vec<String> = answer
        .scopes
        .iter()
        .filter(|scope| scope.parse().is_ok_and(|scope| offer.offers(scope)))
        .cloned()
        .collect();
    let offered: Vec<String> = offer
        .resources()
        .iter()
        .map(|resource| resource.value.clone())
        .collect();
    let mut grant = chosen(&pending.grant, &ticked, &answer.resources, &offered);
    if !answer.tenants.is_empty() {
        grant = grant.within_tenants(offer.tenant_ids(&answer.tenants));
    }
    if !answer.allow || grant.is_empty() {
        return send_back(&request, answer_url(&pending, &issuer, Err("access_denied")));
    }
    let client = oauth
        .known_client(mcp, &pending.client_id)
        .await
        .map_err(|error| laravel::abort_with(400, error.description))?;
    oauth.allow(&user, &client, &grant).await?;
    let code = oauth.issue_code(&user, &pending, grant).await?;
    send_back(&request, answer_url(&pending, &issuer, Ok(&code)))
}

pub(crate) const PATH: &str = "/oauth/authorize";

pub(crate) fn server<U>(panel: &AnyPanel<U>) -> laravel::Result<(&Mcp, &Oauth<U>)> {
    match (&panel.ai.mcp, &panel.ai.oauth) {
        (Some(mcp), Some(oauth)) if mcp.has_oauth => Ok((mcp, oauth)),
        _ => Err(laravel::abort(404)),
    }
}

// No other user, session or panel answers it, and the hash keeps the session's ID out of the cache.
fn key(panel: &str, user: &impl Authenticatable, session: &str, id: &str) -> laravel::Result<String> {
    let user = serde_json::to_string(&user.auth_id())?;
    let hash = sha256_hex(format!("{panel}\0{user}\0{session}\0{id}"));
    Ok(format!("{PENDING}:{hash}"))
}

// Takes it, so that a request is answered once.
async fn take(key: &str) -> laravel::Result<Option<PendingAuthorization>> {
    let pending = cache::get::<PendingAuthorization>(key).await?;
    Ok(if cache::forget(key).await? { pending } else { None })
}

fn answer_url(pending: &PendingAuthorization, issuer: &str, answer: Result<&str, &str>) -> String {
    let mut params = match answer {
        Ok(code) => vec![("code", code)],
        Err(error) => vec![("error", error)],
    };
    params.extend(pending.state.as_deref().map(|state| ("state", state)));
    params.push(("iss", issuer));
    redirect_with(&pending.redirect_uri, &params)
}

// An Inertia visit can't follow a redirect to another site, so it gets a full page load. The client's registration or
// its metadata document checked the redirect URI, and nothing else leaves the panel here, whatever a store holds.
fn send_back(request: &Request, url: String) -> laravel::Result<Response> {
    if !is_redirect_uri(&url) {
        return Err(laravel::abort_with(
            400,
            "the client's redirect URI is neither HTTPS nor on the loopback address",
        ));
    }
    match request.header("x-inertia") {
        Some(_) => Ok(inertia::location(url)?.into_response()),
        None => Ok(Redirect::to(url).status(StatusCode::SEE_OTHER).into_response()),
    }
}

// Never more than the client asked for.
fn chosen(asked: &Grant, scopes: &[String], resources: &[String], allowed: &[String]) -> Grant {
    let ticked: Grant = asked
        .scopes()
        .filter(|scope| scopes.iter().any(|ticked| ticked == scope.scope.as_str()))
        .cloned()
        .collect();
    let resources: Vec<&String> = resources.iter().filter(|slug| allowed.contains(slug)).collect();
    if resources.is_empty() {
        ticked
    } else {
        ticked.only(resources.into_iter().cloned())
    }
}

// The keys of the tenants that the user let the client work in before, or none for wherever they work.
fn selected_tenants(consent: &Grant, offer: &Offer) -> Option<Vec<String>> {
    let allowed: BTreeSet<&str> = consent.tenants()?.collect();
    let selected = offer
        .tenants()
        .iter()
        .filter(|tenant| allowed.contains(tenant.id.as_str()));
    Some(selected.map(|tenant| tenant.key.clone()).collect())
}

fn client_info(client: &OauthClient) -> OauthClientInfo {
    OauthClientInfo {
        name: client.name.clone(),
        host: client.host(),
        logo_uri: client.logo_uri.clone(),
        client_uri: client.client_uri.clone(),
    }
}

fn consent_resources(offer: &Offer) -> Vec<ConsentResource> {
    offer
        .resources()
        .iter()
        .map(|resource| ConsentResource {
            slug: resource.value.clone(),
            label: resource.label.clone(),
        })
        .collect()
}

fn label(scope: Scope) -> &'static str {
    match scope {
        Scope::Read => "oauth.scopes.read",
        Scope::Write => "oauth.scopes.write",
        Scope::Delete => "oauth.scopes.delete",
        Scope::Actions => "oauth.scopes.actions",
    }
}

fn wire(scope: Scope) -> AiScope {
    match scope {
        Scope::Read => AiScope::Read,
        Scope::Write => AiScope::Write,
        Scope::Delete => AiScope::Delete,
        Scope::Actions => AiScope::Actions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant(scopes: &str) -> Grant {
        scopes.parse().unwrap()
    }

    #[test]
    fn the_answer_keeps_the_ticked_scopes_and_never_widens_them() {
        let asked = grant("read:posts write:posts delete:posts");
        let allowed = ["posts".to_owned(), "comments".to_owned()];
        let ticked = ["read".to_owned(), "write".to_owned(), "actions".to_owned()];
        assert_eq!(
            chosen(&asked, &ticked, &[], &allowed).to_string(),
            "read:posts write:posts",
            "Delete unticked, and Actions never asked for"
        );
        assert_eq!(
            chosen(&asked, &ticked, &["comments".to_owned()], &allowed).to_string(),
            "",
            "narrowing to a resource the client didn't ask for grants nothing"
        );
    }

    #[test]
    fn the_answer_narrows_scopes_over_every_resource() {
        let asked = grant("read write");
        let allowed = ["posts".to_owned(), "comments".to_owned()];
        let ticked = ["read".to_owned()];
        assert_eq!(
            chosen(&asked, &ticked, &["posts".to_owned(), "staff".to_owned()], &allowed).to_string(),
            "read:posts",
            "a resource the user can't list is dropped"
        );
        assert_eq!(chosen(&asked, &ticked, &[], &allowed).to_string(), "read");
    }

    #[derive(Clone, serde::Serialize)]
    struct User(i64);

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            self.0
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[test]
    fn a_pending_request_s_key_belongs_to_its_panel_user_and_session() -> laravel::Result<()> {
        let linh = User(1);
        let pending = key("/admin", &linh, "session", "request")?;
        assert!(pending.starts_with("halogen.oauth_request:"), "{pending}");
        assert!(!pending.contains("session"), "the cache never holds the session's ID");
        assert_eq!(pending, key("/admin", &linh, "session", "request")?);
        for other in [
            key("/write", &linh, "session", "request")?,
            key("/admin", &User(2), "session", "request")?,
            key("/admin", &linh, "another session", "request")?,
            key("/admin", &linh, "session", "another request")?,
        ] {
            assert_ne!(pending, other);
        }
        Ok(())
    }
}
