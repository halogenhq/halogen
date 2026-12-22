use std::any::TypeId;
use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::inertia::{self, Props};
use laravel::time::{Timestamp, ToSpan, ZonedDateTime, ZonedDateTimeArithmetic};

use super::oauth::ConnectedClient;
use super::oauth::servers::Server;
use super::{Grant, Operation, PersonalAccessToken, Scope};
use crate::panel::AnyPanel;
use crate::resource::key_segment;
use crate::resource::{Exposure, PageReader, Seen};
use crate::schema::props::{
    AccessTokenItem, AiAccessState, AiClientItem, AiClientServer, AiGrantSummary, AiResourceOption, AiTenantOption,
    NewAccessTokenOptions,
};
use crate::tenancy::Membership;
use crate::workplace::Workplace;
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
    Tenant,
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
    // The user's, or none in a panel without tenants.
    tenants: Option<Vec<Membership>>,
    lifetimes: Vec<u16>,
}

impl Offer {
    // A token opens nothing by itself: each call still runs under its interface's access and the user's policies.
    pub(crate) async fn of<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Self> {
        let servers = (panel.ai.mcp.is_some(), panel.ai.api.is_some());
        Self::reaching(panel, user, servers, memberships(panel, user).await?).await
    }

    // A client's token is for one server alone (RFC 8707), so its consent offers what that server opens.
    pub(crate) async fn of_client<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        server: Server,
    ) -> laravel::Result<Self> {
        let servers = (server == Server::Mcp, server == Server::Api);
        Self::reaching(panel, user, servers, memberships(panel, user).await?).await
    }

    // `servers` says whether the offer reaches the MCP server's resources and the API's.
    async fn reaching<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        (with_mcp, with_api): (bool, bool),
        tenants: Option<Vec<Membership>>,
    ) -> laravel::Result<Self> {
        let mut scopes = BTreeSet::new();
        let mut resources = Vec::new();
        let mut undecided = Vec::new();
        for resource in panel
            .resources
            .iter()
            .filter(|resource| resource.identity().parent_model().is_none())
        {
            let schema = resource.schema();
            let accesses: Vec<_> = [
                (with_mcp && panel.ai.mcp.is_some()).then(|| schema.ai_access()),
                (with_api && panel.ai.api.is_some()).then(|| schema.api_access()),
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
            let on_records: BTreeSet<Scope> = [
                (
                    Scope::Write,
                    opens(Operation::Update) || accesses.iter().any(|access| !access.relation_managers().is_empty()),
                ),
                (Scope::Delete, opens(Operation::Delete)),
                (Scope::Actions, accesses.iter().any(|access| access.has_actions())),
            ]
            .into_iter()
            .filter_map(|(scope, opens)| opens.then_some(scope))
            .collect();
            if (opens(Operation::Create) || !on_records.is_empty()) && resource.authorization().can_create(user).await?
            {
                // The records that they have yet to create are theirs to work on.
                scopes.extend(&on_records);
                if opens(Operation::Create) {
                    scopes.insert(Scope::Write);
                }
            } else if !on_records.is_empty() {
                undecided.push((resource, accesses, on_records));
            }
            resources.push(AiResourceOption {
                value: resource.identity().slug().to_owned(),
                label: resource.navigation().navigation_label(),
            });
        }
        extend_by_records(panel, user, tenants.as_deref(), &undecided, &mut scopes).await?;
        Ok(Self {
            scopes,
            resources,
            tenants,
            lifetimes: lifetimes(&laravel::now(), panel.mcp_settings().max_token_lifetime)?,
        })
    }

    // A forged request may name what the offer doesn't.
    pub(crate) fn grant(&self, scopes: &[String], resources: &[String], tenants: &[String]) -> Result<Grant, Refusal> {
        if scopes.is_empty() {
            return Err(Refusal::NoScope);
        }
        let offered = |scope: &String| scope.parse().is_ok_and(|scope| self.scopes.contains(&scope));
        if !scopes.iter().all(offered) {
            return Err(Refusal::Scope);
        }
        let mut grant = Grant::new(scopes.iter().filter_map(|scope| scope.parse::<Scope>().ok()));
        if !tenants.is_empty() {
            let ids = self.tenant_ids(tenants);
            if ids.len() != tenants.iter().collect::<BTreeSet<_>>().len() {
                return Err(Refusal::Tenant);
            }
            grant = grant.within_tenants(ids);
        }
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

    pub(crate) fn tenants(&self) -> &[Membership] {
        self.tenants.as_deref().unwrap_or_default()
    }

    // The IDs of those of the user's tenants whose keys `keys` lists.
    pub(crate) fn tenant_ids(&self, keys: &[String]) -> BTreeSet<String> {
        self.tenants()
            .iter()
            .filter(|tenant| keys.contains(&tenant.key))
            .map(|tenant| tenant.id.clone())
            .collect()
    }

    pub(crate) fn tenant_options(&self) -> Option<Vec<AiTenantOption>> {
        let option = |tenant: &Membership| AiTenantOption {
            value: tenant.key.clone(),
            label: tenant.name.clone(),
        };
        self.tenants
            .as_ref()
            .map(|tenants| tenants.iter().map(option).collect())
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
            tenants: self.tenant_options(),
            scopes: self.scopes.iter().map(|scope| scope.as_str().to_owned()).collect(),
            resources: self.resources,
            expires_in_days: self.lifetimes,
            default_expires_in_days,
            confirm_url,
        }
    }
}

type Undecided<'a, U> = (&'a Arc<dyn Resource<U>>, Vec<&'a Exposure>, BTreeSet<Scope>);

// Adds the scopes that the policies let `user` use on a record of one of their tenants, or of a panel without any.
async fn extend_by_records<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    tenants: Option<&[Membership]>,
    undecided: &[Undecided<'_, U>],
    scopes: &mut BTreeSet<Scope>,
) -> laravel::Result<()> {
    let (Some(members), Some(tenants)) = (panel.tenancy.members(), tenants) else {
        return extend_here(user, undecided, scopes).await;
    };
    for tenant in tenants {
        if undecided.iter().all(|(_, _, opened)| opened.is_subset(scopes)) {
            break;
        }
        if let Some(tenant) = members.membership(user, &tenant.key, panel.tenancy.attribute()).await? {
            let work = extend_here(user, undecided, scopes);
            Workplace::of(panel, Some(tenant)).scope(work).await?;
        }
    }
    Ok(())
}

async fn extend_here<U: PanelUser>(
    user: &U,
    undecided: &[Undecided<'_, U>],
    scopes: &mut BTreeSet<Scope>,
) -> laravel::Result<()> {
    for (resource, accesses, opened) in undecided {
        let left = opened - &*scopes;
        if !left.is_empty() {
            scopes.extend(resource.authorization().usable_scopes(user, accesses, left).await?);
        }
    }
    Ok(())
}

pub(crate) async fn memberships<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Option<Vec<Membership>>> {
    Ok(match panel.tenancy.members() {
        Some(members) => Some(members.memberships(user, panel.tenancy.attribute()).await?),
        None => None,
    })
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
    let memberships = memberships(panel, user).await?;
    let tenants = memberships.as_deref().unwrap_or_default();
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
        let tokens = store.tokens(panel, user).await?;
        state.tokens = tokens.iter().map(|token| item(panel, tenants, token, now)).collect();
        state.tokens_url = Some(panel.url(&format!("{base}{TOKENS}")));
    }
    if let Some(oauth) = oauth {
        let consents = oauth.connected_clients(user).await?;
        state.clients = client_items(panel, tenants, &consents);
        state.clients_url = Some(panel.url(&format!("{base}{CLIENTS}")));
    }
    if state.is_own && panel.ai.access_tokens.is_some() {
        let confirm_url = panel.root_url(crate::accounts::confirmation::PATH);
        let servers = (panel.ai.mcp.is_some(), panel.ai.api.is_some());
        let offer = Offer::reaching(panel, user, servers, memberships).await?;
        state.new_token = Some(offer.options(confirm_url));
    }
    Ok(Some(state))
}

fn oauth<U>(panel: &AnyPanel<U>) -> Option<&super::Oauth<U>> {
    let has_servers = panel.ai.mcp.is_some() || panel.ai.api.is_some();
    panel.ai.oauth.as_ref().filter(|_| has_servers)
}

// The current tenant's in a panel with tenants, where a call runs under one.
pub(crate) fn mcp_url<U: PanelUser>(panel: &AnyPanel<U>) -> Option<String> {
    panel.ai.mcp.as_ref()?;
    let tenant = crate::tenancy::current_segment()
        .filter(|_| panel.has_tenancy())
        .and_then(|segment| panel.tenant_url(&segment, MCP));
    Some(tenant.unwrap_or_else(|| panel.root_url(MCP)))
}

pub(crate) fn item<U: PanelUser>(
    panel: &AnyPanel<U>,
    tenants: &[Membership],
    token: &PersonalAccessToken,
    now: Timestamp,
) -> AccessTokenItem {
    AccessTokenItem {
        id: token.id.clone(),
        name: token.name.clone(),
        grant: summary(panel, tenants, &token.grant),
        created_at: token.created_at.to_string(),
        last_used_at: token.last_used_at.map(|used| used.to_string()),
        expires_at: token.expires_at.to_string(),
        is_expired: !token.is_active(now),
    }
}

type ServerConsents = Vec<(Option<Server>, AiClientServer)>;

// One item for each client, the newest first, with its consents at each server, the MCP server before the API.
fn client_items<U: PanelUser>(
    panel: &AnyPanel<U>,
    tenants: &[Membership],
    consents: &[ConnectedClient],
) -> Vec<AiClientItem> {
    let mut items: Vec<(AiClientItem, ServerConsents)> = Vec::new();
    for connected in consents {
        let client = &connected.client;
        let server = Server::of_resource(&connected.resource);
        let label = server.map_or_else(
            || connected.resource.clone(),
            |server| panel.trans(server.label(false), &[]),
        );
        let consent = AiClientServer {
            label,
            grant: summary(panel, tenants, &connected.grant),
            issuer: connected.issuer.clone(),
        };
        let connected_at = connected.connected_at.to_string();
        match items.iter_mut().find(|(item, _)| item.id == client.id) {
            Some((item, servers)) => {
                servers.push((server, consent));
                if connected_at < item.connected_at {
                    item.connected_at = connected_at;
                }
            }
            None => {
                let host = client.host();
                let item = AiClientItem {
                    id: client.id.clone(),
                    name: client.name.clone(),
                    host: (!host.is_empty()).then_some(host),
                    logo_url: client.logo_uri.clone(),
                    servers: Vec::new(),
                    connected_at,
                    last_used_at: None,
                };
                items.push((item, vec![(server, consent)]));
            }
        }
    }
    items
        .into_iter()
        .map(|(mut item, mut servers)| {
            servers.sort_by_key(|(server, _)| *server != Some(Server::Mcp));
            item.servers = servers.into_iter().map(|(_, consent)| consent).collect();
            item
        })
        .collect()
}

fn summary<U: PanelUser>(panel: &AnyPanel<U>, tenants: &[Membership], grant: &Grant) -> AiGrantSummary {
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
        tenants: grant.tenants().map(|ids| tenant_names(tenants, ids)),
    }
}

// In the order of the user's tenants. One that they left has its key alone.
fn tenant_names<'a>(tenants: &[Membership], ids: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut ids: BTreeSet<&str> = ids.collect();
    let mut names: Vec<String> = tenants
        .iter()
        .filter(|tenant| ids.remove(tenant.id.as_str()))
        .map(|tenant| tenant.name.clone())
        .collect();
    names.extend(
        ids.into_iter()
            .map(|id| id.split_once(':').map_or(id, |(_, key)| key).to_owned()),
    );
    names
}

pub(crate) fn own_prop<U: PanelUser>(panel: &Arc<AnyPanel<U>>, user: &U) -> inertia::Prop {
    let (panel, user) = (Arc::clone(panel), user.clone());
    inertia::lazy(async move || state(&panel, &user, Place::Own).await)
}

pub(crate) fn record_props<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    owner: &Seen<PageReader>,
    key: &str,
    props: Props,
) -> Props {
    if resource.identity().model() != TypeId::of::<U>() || (panel.ai.access_tokens.is_none() && oauth(panel).is_none())
    {
        return props;
    }
    let (panel, user, resource) = (Arc::clone(panel), user.clone(), Arc::clone(resource));
    let (owner, key) = (owner.read().clone(), key.to_owned());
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
    fn a_limit_shows_the_user_s_tenants_by_name_and_one_that_they_left_by_its_key() {
        let title = |key: &str, name: &str| Membership {
            id: format!("Publication:{key}"),
            key: key.to_owned(),
            segment: name.to_lowercase(),
            name: name.to_owned(),
            avatar_url: None,
        };
        let tenants = [title("2", "Anvil"), title("1", "Forge")];
        let ids = ["Publication:1", "Publication:2", "Publication:7"];
        assert_eq!(tenant_names(&tenants, ids.into_iter()), ["Anvil", "Forge", "7"]);
    }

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
