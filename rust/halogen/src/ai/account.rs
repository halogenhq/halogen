//! The AI access of a user's account: what the profile's [`AiAccess`](crate::form::AiAccess)
//! component shows its user, and a user's View page an admin whom the resource's policy's
//! `revoke_ai_access` lets see it. It lists the user's personal access tokens and connected AI
//! clients, and on the user's own page offers New token, with only the scopes and resources that the
//! user reaches, for one of the lifetimes that the panel's [`Mcp`](super::Mcp) settings allow.

use std::any::TypeId;
use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::inertia::{self, Props};
use laravel::time::{Timestamp, ToSpan, ZonedDateTime, ZonedDateTimeArithmetic};

use super::oauth::ConnectedClient;
use super::{AiAccess, Grant, Operation, PersonalAccessToken, Scope};
use crate::Resource;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::key_segment;
use crate::schema::props::{
    AccessTokenItem, AiAccessState, AiClientItem, AiGrantSummary, AiResourceOption, NewAccessTokenOptions,
};

/// The path of the user's tokens under the page's, and under a user's record.
pub(crate) const TOKENS: &str = "/access-tokens";

/// The path of the user's connected AI clients under the page's, and under a user's record.
pub(crate) const CLIENTS: &str = "/ai-clients";

/// The path of the panel's MCP server under the panel's own.
pub(crate) const MCP: &str = "/mcp";

/// The lifetimes that New token offers, in days, each within the panel's longest.
const LIFETIMES: [u16; 3] = [7, 30, 90];

/// The lifetime that New token starts on when the panel allows it.
const DEFAULT_LIFETIME: u16 = 30;

/// Why New token refuses what a request asks for, which the handler words for its field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// No scope at all.
    NoScope,
    /// A scope that no resource the user reaches allows, or that isn't one.
    Scope,
    /// A resource that the user doesn't reach.
    Resource,
    /// A lifetime that the panel doesn't offer.
    Lifetime,
}

/// Where the AI access shows: on the user's own page, or on a user's View page under the resource
/// whose slug and record's key these are.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Place<'a> {
    Own,
    Record { resource: &'a str, key: &'a str },
}

/// What a user may grant a new token: the scopes that some resource they reach allows, those
/// resources, and the lifetimes that the panel allows.
pub(crate) struct Offer {
    scopes: BTreeSet<Scope>,
    resources: Vec<AiResourceOption>,
    lifetimes: Vec<u16>,
}

impl Offer {
    /// What `user` may grant, within what each resource opens to the interfaces that the panel
    /// serves and that a token authenticates, its MCP server's ([`McpAccess`](crate::mcp::McpAccess))
    /// and its API's ([`ApiAccess`](crate::api::ApiAccess)): a resource that opens anything to one of
    /// them and whose policy's `view_any` lets the user list it is offered, with [`Scope::Read`] when
    /// one opens its reads, and the writes, relationships, deletes and actions that one opens when
    /// its `create` lets them write, so that a user who only reads, as a viewer does, is offered Read
    /// alone. A scope offered for one interface opens nothing on the other, which checks its own
    /// access on every call, and each call still runs under the user's policies, record by record,
    /// whatever the token grants.
    ///
    /// # Errors
    ///
    /// Fails when a policy fails.
    pub(crate) async fn of<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Self> {
        let mut scopes = BTreeSet::new();
        let mut resources = Vec::new();
        for resource in panel
            .resources
            .iter()
            .filter(|resource| resource.identity().parent_model().is_none())
        {
            let schema = resource.schema();
            let accesses: Vec<_> = [
                panel.ai.mcp.is_some().then(|| schema.mcp_access()),
                panel.ai.api.is_some().then(|| schema.api_access()),
            ]
            .into_iter()
            .flatten()
            .filter(|access| access.is_open())
            .collect();
            if accesses.is_empty() || !resource.authorization().can_view_any(Some(user)).await? {
                continue;
            }
            let opens = |operation: Operation<'_>| accesses.iter().any(|access| access.allows(&operation));
            if opens(Operation::List) {
                scopes.insert(Scope::Read);
            }
            let writes = [
                (
                    Scope::Write,
                    opens(Operation::Create)
                        || opens(Operation::Update)
                        || accesses.iter().any(|access| !access.relation_managers().is_empty()),
                ),
                (Scope::Delete, opens(Operation::Delete)),
                (Scope::Actions, accesses.iter().any(|access| access.has_actions())),
            ];
            if writes.iter().any(|(_, opens)| *opens) && resource.authorization().can_create(user).await? {
                scopes.extend(writes.into_iter().filter(|(_, opens)| *opens).map(|(scope, _)| scope));
            }
            resources.push(AiResourceOption {
                value: resource.identity().slug().to_owned(),
                label: resource.navigation().navigation_label(),
            });
        }
        Ok(Self {
            scopes,
            resources,
            lifetimes: lifetimes(&laravel::now(), panel.mcp_settings().max_token_lifetime)?,
        })
    }

    /// The grant of `scopes`, the wire names of the scopes that the user ticked, over `resources`,
    /// the slugs of those they chose, or every resource when they chose none, or why the offer
    /// refuses it, as a forged request is refused.
    pub(crate) fn grant(&self, scopes: &[String], resources: &[String]) -> Result<Grant, Refusal> {
        if scopes.is_empty() {
            return Err(Refusal::NoScope);
        }
        let offered = |scope: &String| scope.parse().is_ok_and(|scope| self.scopes.contains(&scope));
        if !scopes.iter().all(offered) {
            return Err(Refusal::Scope);
        }
        let grant = Grant::new(scopes.iter().filter_map(|scope| scope.parse::<Scope>().ok()));
        if resources.is_empty() {
            return Ok(grant);
        }
        let reached = |slug: &String| self.resources.iter().any(|resource| &resource.value == slug);
        match resources.iter().all(reached) {
            true => Ok(grant.only(resources.iter().cloned())),
            false => Err(Refusal::Resource),
        }
    }

    /// The lifetime of `days` days, when the panel offers it, or else [`Refusal::Lifetime`].
    pub(crate) fn lifetime(&self, days: u16) -> Result<laravel::time::Span, Refusal> {
        match self.lifetimes.contains(&days) {
            true => Ok(i64::from(days).days()),
            false => Err(Refusal::Lifetime),
        }
    }

    fn options(self, confirm_url: String) -> NewAccessTokenOptions {
        let default_expires_in_days = match self.lifetimes.contains(&DEFAULT_LIFETIME) {
            true => DEFAULT_LIFETIME,
            false => self.lifetimes.last().copied().unwrap_or_default(),
        };
        NewAccessTokenOptions {
            scopes: self.scopes.iter().map(|scope| scope.as_str().to_owned()).collect(),
            resources: self.resources,
            expires_in_days: self.lifetimes,
            default_expires_in_days,
            confirm_url,
        }
    }
}

/// The lifetimes of [`LIFETIMES`] within `longest` from `now`, or the whole days of `longest` alone
/// when it is shorter than a week.
fn lifetimes(now: &ZonedDateTime, longest: impl Into<ZonedDateTimeArithmetic>) -> laravel::Result<Vec<u16>> {
    let out_of_range =
        |error| laravel::Error::msg(format!("the panel's longest token lifetime is out of range: {error}"));
    let latest = now.checked_add(longest).map_err(out_of_range)?;
    let mut offered = Vec::new();
    for days in LIFETIMES {
        if now.checked_add(i64::from(days).days()).map_err(out_of_range)? <= latest {
            offered.push(days);
        }
    }
    if offered.is_empty() {
        let whole = latest.timestamp().duration_since(now.timestamp()).as_hours() / 24;
        if let Ok(days @ 1..) = u16::try_from(whole) {
            offered.push(days);
        }
    }
    Ok(offered)
}

/// The AI access of `user` as the page at `place` shows it: their tokens in a panel that keeps
/// personal access tokens, and their connected clients in a panel with an OAuth server, or none in
/// a panel with neither.
///
/// # Errors
///
/// Fails when the tokens or the connected clients can't be read, or a policy fails.
pub(crate) async fn state<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    place: Place<'_>,
) -> laravel::Result<Option<AiAccessState>> {
    let oauth = oauth(panel);
    if panel.ai.access_tokens.is_none() && oauth.is_none() {
        return Ok(None);
    }
    let now = laravel::now().timestamp();
    let base = match place {
        Place::Own => String::new(),
        Place::Record { resource, key } => format!("/{resource}/{}", key_segment(key)),
    };
    let mut state = AiAccessState {
        is_own: matches!(place, Place::Own),
        mcp_url: mcp_url(panel),
        ..AiAccessState::default()
    };
    if let Some(store) = &panel.ai.access_tokens {
        let tokens = store.tokens(user).await?;
        state.tokens = tokens.iter().map(|token| item(panel, token, now)).collect();
        state.tokens_url = Some(panel.url(&format!("{base}{TOKENS}")));
        if let Place::Own = place {
            let confirm_url = panel.root_url(crate::auth::confirmation::PATH);
            state.new_token = Some(Offer::of(panel, user).await?.options(confirm_url));
        }
    }
    if let Some(oauth) = oauth {
        let clients = oauth.connected_clients(user).await?;
        state.clients = clients.iter().map(|client| client_item(panel, client)).collect();
        state.clients_url = Some(panel.url(&format!("{base}{CLIENTS}")));
    }
    Ok(Some(state))
}

/// The panel's OAuth server, when its MCP server takes OAuth's tokens.
fn oauth<U>(panel: &AnyPanel<U>) -> Option<&super::Oauth<U>> {
    let has_oauth = panel.ai.mcp.as_ref().is_some_and(|mcp| mcp.has_oauth);
    panel.ai.oauth.as_ref().filter(|_| has_oauth)
}

/// The URL of the panel's MCP server, which every client connects to.
pub(crate) fn mcp_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.root_url(MCP)
}

/// `token` as the list shows it at `now`.
pub(crate) fn item<U: PanelUser>(panel: &AnyPanel<U>, token: &PersonalAccessToken, now: Timestamp) -> AccessTokenItem {
    AccessTokenItem {
        id: token.id.clone(),
        name: token.name.clone(),
        grant: summary(panel, &token.grant),
        created_at: token.created_at.to_string(),
        last_used_at: token.last_used_at.map(|used| used.to_string()),
        expires_at: token.expires_at.to_string(),
        is_expired: !token.is_active(now),
    }
}

/// `connected` as the list shows it: the client's name, the host that vouches for it and its logo.
fn client_item<U: PanelUser>(panel: &AnyPanel<U>, connected: &ConnectedClient) -> AiClientItem {
    let client = &connected.client;
    let host = client.host();
    AiClientItem {
        id: client.id.clone(),
        name: client.name.clone(),
        host: (!host.is_empty()).then_some(host),
        logo_url: client.logo_uri.clone(),
        grant: summary(panel, &connected.grant),
        issuer: connected.issuer.clone(),
        connected_at: connected.connected_at.to_string(),
        last_used_at: None,
    }
}

/// What `grant` lets a client do, as a list shows it: its scopes, and the labels of the resources
/// that they cover in the panel's order, a slug that no resource has any longer after them, or none
/// when a scope covers every resource.
fn summary<U: PanelUser>(panel: &AnyPanel<U>, grant: &Grant) -> AiGrantSummary {
    let scopes: BTreeSet<Scope> = grant.scopes().map(|granted| granted.scope).collect();
    let narrowed: Option<BTreeSet<&str>> = grant.scopes().map(|granted| granted.resource.as_deref()).collect();
    let resources = narrowed.map(|mut slugs| {
        let mut labels: Vec<String> = panel
            .resources
            .iter()
            .filter(|resource| slugs.remove(resource.identity().slug()))
            .map(|resource| resource.navigation().navigation_label())
            .collect();
        labels.extend(slugs.into_iter().map(str::to_owned));
        labels
    });
    AiGrantSummary {
        scopes: scopes.iter().map(|scope| scope.as_str().to_owned()).collect(),
        resources,
    }
}

/// The page's `aiAccess` prop, the user's own AI access, which a partial reload asks for alone
/// once a token is created or revoked.
pub(crate) fn own_prop<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> inertia::Prop {
    let (panel, user) = (Arc::new(panel.clone()), user.clone());
    inertia::lazy(async move || state(&panel, &user, Place::Own).await)
}

/// The View page's props with `aiAccess`, the AI access of the user whom the record is, for an
/// admin whom the policy's `revoke_ai_access` allows, and null for anyone else. A resource whose
/// records aren't the panel's users, or a panel that keeps no tokens and has no OAuth server, adds
/// nothing.
pub(crate) fn record_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
    props: Props,
) -> Props {
    if resource.identity().model() != TypeId::of::<U>() || (panel.ai.access_tokens.is_none() && oauth(panel).is_none())
    {
        return props;
    }
    let (panel, user, resource, key) = (panel.clone(), user.clone(), Arc::clone(resource), key.to_owned());
    props.with(
        "aiAccess",
        inertia::lazy(async move || {
            let owner = resource
                .authorization()
                .owner(&user, crate::ResourcePage::View(&key))
                .await?;
            if !resource
                .authorization()
                .revoke_ai_access(&user, &owner)
                .await?
                .allowed()
            {
                return Ok(None);
            }
            let member = owner.downcast::<U>()?;
            let place = Place::Record {
                resource: resource.identity().slug(),
                key: &key,
            };
            state(&panel, &member, place).await
        }),
    )
}

/// The user whom the record of `resource` whose route key is `key` is, when the resource's policy
/// lets `user` see and revoke their AI access: a `404` for a resource whose records aren't the
/// panel's users, and the policy's `403` otherwise.
///
/// # Errors
///
/// Fails as the record's View page does, or when the policy denies it.
pub(crate) async fn member<U: PanelUser>(resource: &dyn Resource<U>, user: &U, key: &str) -> laravel::Result<U> {
    if resource.identity().model() != TypeId::of::<U>() {
        return Err(laravel::abort(404));
    }
    let owner = resource
        .authorization()
        .owner(user, crate::ResourcePage::View(key))
        .await?;
    resource
        .authorization()
        .revoke_ai_access(user, &owner)
        .await?
        .authorize()?;
    owner.downcast()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_token_offers_a_week_a_month_and_a_quarter_within_the_longest_lifetime() {
        let now: ZonedDateTime = "2026-12-09T09:00:00+07:00[Asia/Ho_Chi_Minh]".parse().unwrap();
        assert_eq!(lifetimes(&now, 90.days()).unwrap(), [7, 30, 90]);
        assert_eq!(lifetimes(&now, 30.days()).unwrap(), [7, 30]);
        assert_eq!(lifetimes(&now, 1.year()).unwrap(), [7, 30, 90]);
        assert_eq!(
            lifetimes(&now, 3.days()).unwrap(),
            [3],
            "a panel's shorter longest lifetime is offered alone"
        );
    }
}
