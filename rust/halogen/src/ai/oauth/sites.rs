use std::sync::{Arc, PoisonError, RwLock};

use ammonia::url::Url;

use super::servers::Server;
use crate::tenancy::domain;

/// Where a panel serves its MCP server and its HTTP API.
#[derive(Debug)]
pub(crate) struct Site {
    pub(crate) domain: Option<String>,
    /// The panel's path without a trailing slash.
    pub(crate) path: String,
    pub(crate) tenants: Option<TenantSites>,
}

#[derive(Debug)]
pub(crate) struct TenantSites {
    pub(crate) domain: Option<String>,
    pub(crate) prefix: Option<String>,
}

impl Site {
    fn is_on(&self, host: &str) -> bool {
        self.domain
            .as_deref()
            .is_some_and(|domain| domain.eq_ignore_ascii_case(host))
    }

    fn is_on_a_tenants(&self, host: &str) -> bool {
        self.tenants
            .as_ref()
            .and_then(|tenants| tenants.domain.as_deref())
            .is_some_and(|domain| domain::is_of(domain, host))
    }

    fn is_at_a_tenants(&self, base: &str) -> bool {
        let Some(TenantSites { domain: None, prefix }) = &self.tenants else {
            return false;
        };
        let under = match prefix {
            Some(prefix) => format!("{}/{prefix}/", self.path),
            None => format!("{}/", self.path),
        };
        base.strip_prefix(&under)
            .is_some_and(|segment| !segment.is_empty() && !segment.contains('/'))
    }
}

/// The sites of the application's panels, in the order that they registered.
#[derive(Debug, Default)]
pub(crate) struct Sites(RwLock<Vec<Site>>);

impl Sites {
    pub(crate) fn add(&self, site: Site) -> usize {
        let mut sites = self.0.write().unwrap_or_else(PoisonError::into_inner);
        sites.push(site);
        sites.len() - 1
    }

    // The panel that serves `resource`, or none for a URL that no panel has any more. The panels on the host that
    // `resource` names come first, since one without a domain answers on any.
    fn owner(&self, resource: &str) -> Option<usize> {
        let url = Url::parse(resource).ok()?;
        let host = url.host_str()?;
        let base = url.path().strip_suffix(Server::of_resource(resource)?.path())?;
        let sites = self.0.read().unwrap_or_else(PoisonError::into_inner);
        let serves: [&dyn Fn(&Site) -> bool; 5] = [
            &|site| site.is_on(host) && site.path == base,
            &|site| site.is_on_a_tenants(host) && site.path == base,
            &|site| site.domain.is_none() && site.path == base,
            &|site| site.is_on(host) && site.is_at_a_tenants(base),
            &|site| site.domain.is_none() && site.is_at_a_tenants(base),
        ];
        serves.iter().find_map(|serves| sites.iter().position(serves))
    }
}

/// A panel's place among the sites, which tells its rows from another panel's in the same tables.
#[derive(Debug)]
pub(crate) struct Place {
    pub(crate) sites: Arc<Sites>,
    pub(crate) index: usize,
}

impl Place {
    pub(crate) fn is_elsewhere(&self, resource: &str) -> bool {
        self.sites.owner(resource).is_some_and(|owner| owner != self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(domain: Option<&str>, path: &str, tenant_domain: Option<&str>, prefix: Option<&str>) -> Site {
        Site {
            domain: domain.map(str::to_owned),
            path: path.to_owned(),
            tenants: Some(TenantSites {
                domain: tenant_domain.map(str::to_owned),
                prefix: prefix.map(str::to_owned),
            }),
        }
    }

    #[test]
    fn a_server_s_url_belongs_to_one_panel() {
        let sites = Arc::new(Sites::default());
        let root = sites.add(site(None, "", None, None));
        let write = sites.add(site(None, "/write", None, Some("t")));
        let press = sites.add(site(
            Some("Press.example.com"),
            "/write",
            Some("{tenant}.press.example.com"),
            None,
        ));
        for (resource, owner) in [
            ("https://example.com/mcp", Some(root)),
            ("https://example.com/forge/api", Some(root)),
            ("https://example.com/forge/posts/mcp", None),
            ("http://staging.example.com:8080/write/mcp", Some(write)),
            ("https://example.com/write/t/forge/mcp", Some(write)),
            ("https://example.com/write/t/forge/x/mcp", None),
            ("https://press.example.com/write/api", Some(press)),
            ("https://forge.press.example.com/write/mcp", Some(press)),
            ("https://press.example.com/write/t/forge/mcp", Some(write)),
            ("https://example.com/gone/for/good/mcp", None),
            ("https://example.com/write", None),
        ] {
            assert_eq!(sites.owner(resource), owner, "{resource}");
            let place = Place {
                sites: Arc::clone(&sites),
                index: root,
            };
            assert_eq!(
                place.is_elsewhere(resource),
                owner.is_some_and(|owner| owner != root),
                "{resource}"
            );
        }
    }
}
