//! The personal access tokens on a user's account: New token and Revoke on their own profile, at
//! `{panel}/access-tokens`, and an admin's Revoke on a user's View page, at
//! `{panel}/{resource}/{key}/access-tokens/{id}`, under the resource's policy's `revoke_ai_access`.
//! In a panel with tenants they answer under the page's tenant too, as the profile posts under its
//! path.
//!
//! New token answers JSON that alone holds the token's plain text, `Cache-Control: no-store`, so that
//! no page's props, the browser's history or a cache ever holds it, and it asks for a recent
//! confirmation first: without one it answers `423` and sends the confirm page back to the profile,
//! with New token open again.

use laravel::http::header;
use laravel::prelude::*;

use laravel::validation::InvalidInput;

use crate::ai::account::{self, Offer, Refusal};
use crate::auth::confirmation;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::schema::props::CreatedAccessToken;
use crate::tenancy::Segments;
use crate::{Notification, Panel, PanelId};

/// The query that opens New token on the page that the confirm page returns to.
pub(crate) const RESUME: &str = "new_token";

/// Adds the routes of the user's own tokens, among the routes of their account.
pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.post(account::TOKENS, store::<U, I>);
    route.delete(&format!("{}/{{id}}", account::TOKENS), destroy::<U, I>);
}

/// Adds the route of an admin's Revoke on a user's View page, among the resources' routes.
pub(crate) fn record_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(
        &format!("/{{resource}}/{{key}}{}/{{id}}", account::TOKENS),
        records::destroy::<U, I>,
    );
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreAccessToken {
    /// What the token is for, such as the client that uses it.
    #[validate(required, max_length(255))]
    name: String,
    /// The wire names of the scopes that the user ticked.
    #[serde(default)]
    scopes: Vec<String>,
    /// The slugs of the resources that the token covers, or none for every resource.
    #[serde(default)]
    resources: Vec<String>,
    /// How many days the token lives, one of those that New token offers.
    expires_in_days: u16,
}

/// Creates one of the user's tokens, `POST {panel}/access-tokens` with
/// `{ name, scopes, resources, expiresInDays }`, and answers its plain text once as JSON, with the
/// token as the list shows it and the panel's MCP URL. A scope, a resource or a lifetime that New
/// token doesn't offer the user is a `422`, and a user who hasn't confirmed it's them recently gets
/// a `423` (see the module).
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Response> {
    let tokens = panel.ai.access_tokens.clone().ok_or_else(|| laravel::abort(404))?;
    request.load_input().await?;
    let input: StoreAccessToken = request.validate().await?;
    let offer = Offer::of(&panel, &user).await?;
    let refuse = |refusal| refused(&panel, refusal);
    let grant = offer.grant(&input.scopes, &input.resources).map_err(refuse)?;
    let lifetime = offer.lifetime(input.expires_in_days).map_err(refuse)?;
    if !confirmation::is_noted_recent() {
        let referer = request.header("referer").map(str::to_owned);
        request
            .session()?
            .put("url.intended", resume(&panel, referer.as_deref()));
        return Err(laravel::abort_with(
            423,
            panel.trans("auth.password_confirmation.required", &[]),
        ));
    }
    let created = tokens
        .create(&panel.mcp_settings(), &user, input.name.trim())
        .grant(grant)
        .expires_in(lifetime)
        .await?;
    let body = CreatedAccessToken {
        plain_text: created.plain_text().to_owned(),
        token: account::item(&panel, created.token(), laravel::now().timestamp()),
        mcp_url: account::mcp_url(&panel),
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response())
}

/// Revokes one of the user's own tokens, `DELETE {panel}/access-tokens/{id}`, which stops it at its
/// next request, then goes back with a toast. Another user's token is a `404`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    let tokens = panel.ai.access_tokens.as_ref().ok_or_else(|| laravel::abort(404))?;
    tokens.revoke(&user, &user, &id).await?;
    revoked(&panel)
}

/// An admin's Revoke on a user's View page.
pub(crate) mod records {
    use laravel::prelude::*;

    use super::revoked;
    use crate::ai::account;
    use crate::http::PanelUser;
    use crate::tenancy::Segments;
    use crate::{Panel, PanelId};

    /// Revokes a token of the user whom the record is, `DELETE {panel}/{resource}/{key}/access-tokens/{id}`,
    /// on behalf of the logged-in admin, under the record's View page's policy and the policy's
    /// `revoke_ai_access`, then goes back with a toast.
    pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
    ) -> laravel::Result<Redirect> {
        let tokens = panel.ai.access_tokens.as_ref().ok_or_else(|| laravel::abort(404))?;
        let resource = &panel.resource_at(&user, &slug).await?;
        let member = account::member(&**resource, &user, &key).await?;
        tokens.revoke(&user, &member, &id).await?;
        revoked(&panel)
    }
}

/// The `422` of what New token refuses, on the field that asked for it.
fn refused<U: PanelUser>(panel: &AnyPanel<U>, refusal: Refusal) -> laravel::Error {
    let (field, message) = match refusal {
        Refusal::NoScope => ("scopes", panel.trans("ai.tokens.scopes_required", &[])),
        Refusal::Scope => ("scopes", panel.trans("ai.tokens.invalid_scopes", &[])),
        Refusal::Resource => ("resources", panel.trans("ai.tokens.invalid_resources", &[])),
        Refusal::Lifetime => ("expiresInDays", panel.trans("ai.tokens.invalid_expiry", &[])),
    };
    InvalidInput::new().with(field, message).into()
}

/// Goes back to the page that revoked a token, with a toast that says so.
fn revoked<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<Redirect> {
    Notification::new(panel.trans("ai.tokens.revoked", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// Where the confirm page returns to: the page that asked for a new token, with New token open
/// again, or else the panel's home.
fn resume<U: PanelUser>(panel: &AnyPanel<U>, referer: Option<&str>) -> String {
    let page = confirmation::return_to(panel, referer);
    let separator = if page.contains('?') { '&' } else { '?' };
    format!("{page}{separator}{RESUME}=1")
}
