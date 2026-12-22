// The answer alone holds the token's plain text, with `Cache-Control: no-store`, so that no page's props, browser
// history or cache ever holds it.

use laravel::http::header;
use laravel::prelude::*;

use laravel::validation::{InvalidInput, Rule, Rules};

use crate::accounts::confirmation;
use crate::ai::account::{self, Offer, Refusal};
use crate::form::Wording;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::schema::props::CreatedAccessToken;
use crate::tenancy::Segments;
use crate::{Notification, Panel, PanelId, PanelUser};

pub(crate) const RESUME: &str = "new_token";

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.post(account::TOKENS, store::<U, I>);
    route.delete(&format!("{}/{{id}}", account::TOKENS), destroy::<U, I>);
}

pub(crate) fn record_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(
        &format!("/{{resource}}/{{key}}{}/{{id}}", account::TOKENS),
        records::destroy::<U, I>,
    );
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreAccessToken {
    name: String,
    #[serde(default)]
    scopes: Vec<String>,
    #[serde(default)]
    resources: Vec<String>,
    #[serde(default)]
    tenants: Vec<String>,
    expires_in_days: u16,
}

impl StoreAccessToken {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "name",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.max.string", Rule::max_length(255)),
            ],
        ))
    }
}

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
    let grant = offer
        .grant(&input.scopes, &input.resources, &input.tenants)
        .map_err(refuse)?;
    let lifetime = offer.lifetime(input.expires_in_days).map_err(refuse)?;
    if !confirmation::is_noted_recent() {
        return Err(confirmation::refuse_and_resume(&panel, RESUME));
    }
    let created = tokens
        .create(&panel, &user, input.name.trim())
        .grant(grant)
        .expires_in(lifetime)
        .await?;
    let body = CreatedAccessToken {
        plain_text: created.plain_text().to_owned(),
        token: account::item(&panel, offer.tenants(), created.token(), laravel::now().timestamp()),
        mcp_url: account::mcp_url(&panel),
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response())
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    let tokens = panel.ai.access_tokens.as_ref().ok_or_else(|| laravel::abort(404))?;
    tokens.revoke(&panel, &user, &user, &id).await?;
    revoked(&panel)
}

pub(crate) mod records {
    use laravel::prelude::*;

    use super::revoked;
    use crate::ai::account;
    use crate::tenancy::Segments;
    use crate::{Panel, PanelId, PanelUser};

    pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
    ) -> laravel::Result<Redirect> {
        let tokens = panel.ai.access_tokens.as_ref().ok_or_else(|| laravel::abort(404))?;
        let resource = &panel.resource_at(&user, &slug).await?;
        let member = account::member(&**resource, &user, &key).await?;
        tokens.revoke(&panel, &user, &member, &id).await?;
        revoked(&panel)
    }
}

fn refused<U: PanelUser>(panel: &AnyPanel<U>, refusal: Refusal) -> laravel::Error {
    let (field, message) = match refusal {
        Refusal::NoScope => ("scopes", panel.trans("ai.tokens.scopes_required", &[])),
        Refusal::Scope => ("scopes", panel.trans("ai.tokens.invalid_scopes", &[])),
        Refusal::Resource => ("resources", panel.trans("ai.tokens.invalid_resources", &[])),
        Refusal::Tenant => ("tenants", panel.trans("ai.tokens.invalid_tenants", &[])),
        Refusal::Lifetime => ("expiresInDays", panel.trans("ai.tokens.invalid_expiry", &[])),
    };
    InvalidInput::new().with(field, message).into()
}

fn revoked<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<Redirect> {
    Notification::new(panel.trans("ai.tokens.revoked", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
