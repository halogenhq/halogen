// The servers that the authorization server issues tokens for (RFC 8707): the panel's MCP server and its HTTP API, at
// the panel's URL and under each tenant of the user's. A token is bound to one of their URLs, and a consent is kept per
// server, whichever of its URLs a client asked for, so that a consent to the MCP server never opens the API.

use laravel::prelude::*;

use crate::PanelUser;
use crate::ai::account::memberships;
use crate::panel::AnyPanel;
use crate::tenancy::Membership;

/// A server of the panel that takes OAuth tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Server {
    Mcp,
    Api,
}

impl Server {
    /// The URL that a consent to the server is kept under, the server's at the panel's own URL.
    pub(crate) fn url<U: PanelUser>(self, panel: &AnyPanel<U>) -> String {
        panel.root_url(self.path())
    }

    /// That URL whichever host the request names, which an identity provider's assertion is for.
    pub(crate) fn canonical_url<U: PanelUser>(self, panel: &AnyPanel<U>) -> String {
        panel.canonical_url(self.path())
    }

    /// The URL of the server that `request` calls: at the panel's URL, or under the tenant that its route names. A
    /// token bound to it works there.
    pub(crate) fn called_url<U: PanelUser>(self, panel: &AnyPanel<U>, request: &Request) -> String {
        request
            .current_route()
            .and_then(|route| route.param("tenant"))
            .and_then(|segment| panel.tenant_url(segment, self.path()))
            .unwrap_or_else(|| self.url(panel))
    }

    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Mcp => "/mcp",
            Self::Api => "/api",
        }
    }

    /// The catalog's key of its name, at the panel's URL or under a tenant.
    pub(crate) fn label(self, under_tenant: bool) -> &'static str {
        match (self, under_tenant) {
            (Self::Mcp, false) => "oauth.consent.servers.mcp",
            (Self::Api, false) => "oauth.consent.servers.api",
            (Self::Mcp, true) => "oauth.consent.servers.tenant_mcp",
            (Self::Api, true) => "oauth.consent.servers.tenant_api",
        }
    }

    /// The server that a token bound to `resource`, one of its URLs, is for.
    pub(crate) fn of_resource(resource: &str) -> Option<Self> {
        [Self::Mcp, Self::Api]
            .into_iter()
            .find(|server| resource.ends_with(server.path()))
    }
}

/// The URLs that the consents to the panel's servers are kept under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerUrls {
    mcp: String,
    api: String,
}

impl ServerUrls {
    pub(crate) fn of<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        Self {
            mcp: Server::Mcp.url(panel),
            api: Server::Api.url(panel),
        }
    }

    /// The URL of the consent that a token bound to `resource` stands on.
    pub(crate) fn of_resource(&self, resource: &str) -> Option<&str> {
        Some(match Server::of_resource(resource)? {
            Server::Mcp => &self.mcp,
            Server::Api => &self.api,
        })
    }
}

/// A URL at which a user may ask for a token: a server, at the panel's URL or under one of the user's tenants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Door {
    /// The URL, the resource that the token is bound to.
    pub(crate) url: String,
    pub(crate) server: Server,
    /// The tenant whose URL it is.
    pub(crate) tenant: Option<Membership>,
}

/// The URLs at which `user` may ask for a token: each server that the panel serves at its own URL, but an API of a
/// panel with tenants, which answers under them alone, and each under each tenant of the user's.
pub(crate) async fn doors<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<Door>> {
    let servers = [
        (panel.ai.mcp.is_some(), Server::Mcp),
        (panel.ai.api.is_some(), Server::Api),
    ];
    let tenants = memberships(panel, user).await?;
    let mut doors = Vec::new();
    for server in servers
        .into_iter()
        .filter(|(serves, _)| *serves)
        .map(|(_, server)| server)
    {
        if tenants.is_none() || server == Server::Mcp {
            doors.push(Door {
                url: server.url(panel),
                server,
                tenant: None,
            });
        }
        for tenant in tenants.iter().flatten() {
            if let Some(url) = panel.tenant_url(&tenant.segment, server.path()) {
                doors.push(Door {
                    url,
                    server,
                    tenant: Some(tenant.clone()),
                });
            }
        }
    }
    Ok(doors)
}

/// The door of `user` at `url`, a resource that a request names, with or without its trailing slash.
pub(crate) async fn door<U: PanelUser>(panel: &AnyPanel<U>, user: &U, url: &str) -> laravel::Result<Option<Door>> {
    let url = url.trim_end_matches('/');
    Ok(doors(panel, user).await?.into_iter().find(|door| door.url == url))
}
