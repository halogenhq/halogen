use std::any::TypeId;
use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::inertia::{self, Props};
use laravel::time::{Timestamp, ToSpan, ZonedDateTime, ZonedDateTimeArithmetic};

use super::oauth::ConnectedClient;
use super::{AiAccess, Grant, Operation, PersonalAccessToken, Scope};
use crate::panel::AnyPanel;
use crate::resource::decisions::ReadRecord;
use crate::resource::key_segment;
use crate::schema::props::{
    AccessTokenItem, AiAccessState, AiClientItem, AiGrantSummary, AiResourceOption, NewAccessTokenOptions,
};
use crate::{PanelUser, Resource};

pub(crate) const TOKENS: &str = "/access-tokens";

pub(crate) const CLIENTS: &str = "/ai-clients";

pub(crate) const MCP: &str = "/mcp";

const LIFETIMES: [u16; 3] = [7, 30, 90];

const DEFAULT_LIFETIME: u16 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    NoScope,
    Scope,
    Resource,
    Lifetime,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Place<'a> {
    Own,
    Record { resource: &'a str, key: &'a str },
}

pub(crate) struct Offer {
    scopes: BTreeSet<Scope>,
    resources: Vec<AiResourceOption>,
    lifetimes: Vec<u16>,
}

impl Offer {
    // A token opens nothing by itself: each call still runs under its interface's access and the user's policies.
    pub(crate) async fn of<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Self> {
        Self::reaching(panel, user, panel.ai.api.is_some()).await
    }

    // A client's token is for the MCP server alone (RFC 8707), so its consent offers what the server opens.
    pub(crate) async fn of_client<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Self> {
        Self::reaching(panel, user, false).await
    }

    async fn reaching<U: PanelUser>(panel: &AnyPanel<U>, user: &U, with_api: bool) -> laravel::Result<Self> {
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
                with_api.then(|| schema.api_access()),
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

    // A forged request may name what the offer doesn't.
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
        if resources.iter().all(reached) {
            Ok(grant.only(resources.iter().cloned()))
        } else {
            Err(Refusal::Resource)
        }
    }

    // What a client's consent may grant as well: no client gets more than the user's own token.
    pub(crate) fn offers(&self, scope: Scope) -> bool {
        self.scopes.contains(&scope)
    }

    pub(crate) fn resources(&self) -> &[AiResourceOption] {
        &self.resources
    }

    pub(crate) fn lifetime(&self, days: u16) -> Result<laravel::time::Span, Refusal> {
        if self.lifetimes.contains(&days) {
            Ok(i64::from(days).days())
        } else {
            Err(Refusal::Lifetime)
        }
    }

    fn options(self, confirm_url: String) -> NewAccessTokenOptions {
        let default_expires_in_days = if self.lifetimes.contains(&DEFAULT_LIFETIME) {
            DEFAULT_LIFETIME
        } else {
            self.lifetimes.last().copied().unwrap_or_default()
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

fn oauth<U>(panel: &AnyPanel<U>) -> Option<&super::Oauth<U>> {
    let has_oauth = panel.ai.mcp.as_ref().is_some_and(|mcp| mcp.has_oauth);
    panel.ai.oauth.as_ref().filter(|_| has_oauth)
}

pub(crate) fn mcp_url<U: PanelUser>(panel: &AnyPanel<U>) -> Option<String> {
    panel.ai.mcp.is_some().then(|| panel.root_url(MCP))
}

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

pub(crate) fn own_prop<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> inertia::Prop {
    let (panel, user) = (Arc::new(panel.clone()), user.clone());
    inertia::lazy(async move || state(&panel, &user, Place::Own).await)
}

pub(crate) fn record_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &ReadRecord,
    key: &str,
    props: Props,
) -> Props {
    if resource.identity().model() != TypeId::of::<U>() || (panel.ai.access_tokens.is_none() && oauth(panel).is_none())
    {
        return props;
    }
    let (panel, user, resource) = (panel.clone(), user.clone(), Arc::clone(resource));
    let (owner, key) = (owner.clone(), key.to_owned());
    props.with(
        "aiAccess",
        inertia::lazy(async move || {
            let revoke = resource.authorization().revoke_ai_access(&user, owner.record());
            if !owner.reading(Some(&user), revoke).await?.allowed() {
                return Ok(None);
            }
            let member = owner.record().downcast_ref::<U>()?;
            let place = Place::Record {
                resource: resource.identity().slug(),
                key: &key,
            };
            state(&panel, member, place).await
        }),
    )
}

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
