//! The consent page, `{panel}/oauth/authorize`, the authorization endpoint of the panel's OAuth 2.1
//! server, where a logged-in user, past the panel's second factor, lets an MCP client act as them.
//!
//! The page names the client, its logo and its host, the redirect URI and each scope it asks for.
//! The user may untick scopes and narrow them to some resources before Allow or Deny, and the answer
//! never widens what the client asked for. A consent is kept per user and client, so a client that
//! asks for what the user granted before is sent back at once, and one that asks for more asks for
//! the rest alone, a step-up. Every answer carries the RFC 9207 `iss`.
//!
//! The page is an Inertia page of the panel's auth layout, behind its CSRF protection, and is served
//! with `frame-ancestors 'none'`, so that no other site frames it to trick a click.

use laravel::http::{StatusCode, header};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::ai::oauth::{
    AuthorizationError, AuthorizationRequest, OAuthClient, PendingAuthorization, host_of, redirect_with,
};
use crate::ai::resource_server::mcp_url;
use crate::ai::{Grant, Mcp, OAuth, Scope};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::{AiScope, ConsentResource, ConsentScope, OAuthClientInfo, PageComponent};
use crate::{Panel, PanelId};

/// The session key under which the pending requests wait for the user's answer, by their IDs.
const PENDING: &str = "halogen.oauth_requests";

/// How many random letters and digits name a pending request.
const PENDING_ID_LENGTH: usize = 40;

/// The user's answer on the consent page.
#[laravel::input]
pub struct ConsentAnswer {
    /// The pending request's ID.
    request: String,
    /// Whether the user allowed the client.
    #[serde(default)]
    allow: bool,
    /// The scopes the user left ticked, by their names, such as `read`.
    #[serde(default)]
    scopes: Vec<String>,
    /// The resources the user narrowed the scopes to, by their slugs, or none for those the client
    /// asked for.
    #[serde(default)]
    resources: Vec<String>,
}

/// The consent page, `GET {panel}/oauth/authorize`. A request whose client or redirect URI can't be
/// trusted shows an error and goes nowhere; any other wrong request goes back to the client with its
/// error. A request within what the user granted the client before goes back with a code at once.
pub async fn create<U: PanelUser, I: PanelId>(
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
    let asked = AuthorizationRequest::parse(request.uri().query().unwrap_or_default()).map_err(invalid)?;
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
    if consent.as_ref().is_some_and(|consent| pending.grant.is_within(consent)) {
        let code = oauth.issue_code(&user, &pending, pending.grant.clone()).await?;
        return send_back(&request, answer_url(&pending, &issuer, Ok(&code)));
    }

    let id = laravel::str::random(PENDING_ID_LENGTH);
    request.session()?.put(&key(&id), &pending);
    let scopes: Vec<ConsentScope> = Scope::ALL
        .into_iter()
        .filter(|scope| pending.grant.scopes().any(|asked| asked.scope == *scope))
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
    let page = inertia::render(
        PageComponent::OAuthAuthorize,
        props! {
            url => panel.root_url(PATH),
            request => id,
            client => client_info(&client),
            redirectUri => pending.redirect_uri.clone(),
            scopes => scopes,
            resources => resources(&panel, &user).await?,
            selectedResources => selected_resources,
            isStepUp => consent.is_some(),
        },
    )
    .without_ssr();
    let mut response = page.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "no-store".parse()?);
    headers.insert(header::X_FRAME_OPTIONS, "DENY".parse()?);
    headers.append(header::CONTENT_SECURITY_POLICY, "frame-ancestors 'none'".parse()?);
    Ok(response)
}

/// The user's answer, `POST {panel}/oauth/authorize`, which takes the pending request once. Deny, or
/// Allow with no scope left ticked, sends `access_denied` back; Allow keeps the consent and sends a
/// code for the scopes the user left, narrowed to the resources they chose.
pub async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Response> {
    let (mcp, oauth) = server(&panel)?;
    request.load_input().await?;
    let answer: ConsentAnswer = request.parse()?;
    let pending: PendingAuthorization = request
        .session()?
        .pull(&key(&answer.request))
        .ok_or_else(|| laravel::abort_with(400, panel.trans("oauth.consent.expired", &[])))?;
    let issuer = panel.root_url("");
    let grant = chosen(
        &pending.grant,
        &answer.scopes,
        &answer.resources,
        &slugs(&panel, &user).await?,
    );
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

/// The consent page's path under the panel's.
pub(crate) const PATH: &str = "/oauth/authorize";

/// The panel's MCP settings and authorization server, or a `404` when the panel has no OAuth.
pub(crate) fn server<U>(panel: &AnyPanel<U>) -> laravel::Result<(&Mcp, &OAuth<U>)> {
    match (&panel.mcp, &panel.oauth) {
        (Some(mcp), Some(oauth)) if mcp.has_oauth => Ok((mcp, oauth)),
        _ => Err(laravel::abort(404)),
    }
}

/// The session key of the pending request `id`.
fn key(id: &str) -> String {
    format!(
        "{PENDING}.{}",
        id.chars().filter(char::is_ascii_alphanumeric).collect::<String>()
    )
}

/// The redirect URI with the answer: the code, or the error, then the client's `state` and the
/// server's `iss`.
fn answer_url(pending: &PendingAuthorization, issuer: &str, answer: Result<&str, &str>) -> String {
    let mut params = match answer {
        Ok(code) => vec![("code", code)],
        Err(error) => vec![("error", error)],
    };
    params.extend(pending.state.as_deref().map(|state| ("state", state)));
    params.push(("iss", issuer));
    redirect_with(&pending.redirect_uri, &params)
}

/// Sends the browser to the client's redirect URI: a full page load for an Inertia visit, which
/// can't follow a redirect to another site, and a `303` otherwise.
fn send_back(request: &Request, url: String) -> laravel::Result<Response> {
    match request.header("x-inertia") {
        Some(_) => Ok(inertia::location(url)?.into_response()),
        None => Ok(Redirect::to(url).status(StatusCode::SEE_OTHER).into_response()),
    }
}

/// What the user grants: the asked scopes whose kinds they left ticked, narrowed to the resources
/// they chose among `allowed`, and never more than the client asked for.
fn chosen(asked: &Grant, scopes: &[String], resources: &[String], allowed: &[String]) -> Grant {
    let ticked: Grant = asked
        .scopes()
        .filter(|scope| scopes.iter().any(|ticked| ticked == scope.scope.as_str()))
        .cloned()
        .collect();
    let resources: Vec<&String> = resources.iter().filter(|slug| allowed.contains(slug)).collect();
    match resources.is_empty() {
        true => ticked,
        false => ticked.only(resources.into_iter().cloned()),
    }
}

/// The client as the page names it.
fn client_info(client: &OAuthClient) -> OAuthClientInfo {
    let host = match client.is_registered {
        true => client.redirect_uris.first().map(|uri| host_of(uri)).unwrap_or_default(),
        false => host_of(&client.client_id),
    };
    OAuthClientInfo {
        name: client.name.clone(),
        host,
        logo_uri: client.logo_uri.clone(),
        client_uri: client.client_uri.clone(),
    }
}

/// The resources that the user may narrow the scopes to: those they may list, but the nested ones,
/// which they reach through their parents.
async fn resources<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<ConsentResource>> {
    let mut resources = Vec::new();
    for resource in panel
        .resources
        .iter()
        .filter(|resource| resource.parent_model().is_none())
    {
        if resource.can_view_any(Some(user)).await? {
            resources.push(ConsentResource {
                slug: resource.slug().to_owned(),
                label: resource.navigation_label().to_owned(),
            });
        }
    }
    Ok(resources)
}

/// The slugs of those resources.
async fn slugs<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<String>> {
    Ok(resources(panel, user)
        .await?
        .into_iter()
        .map(|resource| resource.slug)
        .collect())
}

/// The catalog key of what a scope lets a client do.
fn label(scope: Scope) -> &'static str {
    match scope {
        Scope::Read => "oauth.scopes.read",
        Scope::Write => "oauth.scopes.write",
        Scope::Delete => "oauth.scopes.delete",
        Scope::Actions => "oauth.scopes.actions",
    }
}

/// A scope's wire type.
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

    #[test]
    fn a_pending_request_s_key_holds_its_id_alone() {
        assert_eq!(key("abc.def"), "halogen.oauth_requests.abcdef");
    }
}
