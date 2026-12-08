//! The requests of a panel with tenants, under one of its tenants.

use laravel::Application;
use laravel::auth::Authenticatable;
use serde::Serialize;
use serde_json::Value;

use super::TestPanel;
use crate::tenancy::{self, Tenant};

impl<U: Authenticatable + Serialize, T> TestPanel<'_, U, T> {
    /// Sends the requests under `tenant`, at `{panel}/{tenant}`, where a panel with
    /// [`tenant`](crate::Panel::tenant)s answers its pages and resources, or on the tenant's host with
    /// a [tenant domain](crate::Panel::tenant_domain), as in
    /// `app.halogen().tenant(&forge).index::<PostResource>()`, or after [`panel`](Self::panel) for
    /// another panel. The tenant's segment is its route key, or the value of the panel's
    /// [`tenant_slug_attribute`](crate::Panel::tenant_slug_attribute), after its
    /// [`tenant_route_prefix`](crate::Panel::tenant_route_prefix).
    ///
    /// # Panics
    ///
    /// When the panel has no tenants, and when the tenant's slug attribute isn't a string or a number,
    /// or its route key isn't one label of a host on its tenant domain.
    pub fn tenant<M: Tenant>(self, tenant: &M) -> Self {
        self.rebase(|app, path| tenant_base(app, path, tenant))
    }
}

/// Where the requests under `tenant` go in the panel at `path`, a path that may start with its
/// domain's origin, as the route of the tenant's home in `app` writes it: `{path}/{tenant}`,
/// `{path}/{tenant:slug}` or `{path}/{prefix}/{tenant}`, or the panel's path on the tenant's host.
fn tenant_base<M: Tenant>(app: &Application, path: &str, tenant: &M) -> String {
    let panel = match path.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |slash| &rest[slash..]),
        None => path,
    };
    let domain = app.routes().iter().find_map(|route| {
        let domain = route.domain.as_deref()?;
        (domain.contains("{tenant}") && route.uri.trim_end_matches('/') == panel.trim_end_matches('/'))
            .then(|| domain.to_owned())
    });
    if let Some(domain) = domain {
        let host = tenancy::domain::host(&domain, &tenant.to_route_param())
            .unwrap_or_else(|| panic!("the tenant's route key isn't one label of a host of `{domain}`"));
        return format!("http://{host}{panel}");
    }
    let (prefix, attribute) = app
        .routes()
        .iter()
        .find_map(|route| tenant_route(route.uri.strip_prefix(panel)?))
        .unwrap_or_else(|| panic!("the panel at `{path}` has no tenants: give it some with `.tenant::<T>()`"));
    let segment = match attribute {
        None => tenant.to_route_param(),
        Some(attribute) => match serde_json::to_value(tenant)
            .ok()
            .and_then(|value| value.get(attribute).cloned())
        {
            Some(Value::String(slug)) => slug,
            Some(Value::Number(slug)) => slug.to_string(),
            _ => panic!("the tenant's slug attribute `{attribute}` isn't a string or a number"),
        },
    };
    format!("{path}{}", tenancy::tenant_path(prefix, &segment))
}

/// The route prefix and the slug attribute of the route of a tenant's home whose path under the panel's
/// is `rest`, as `/publication/{tenant:slug}`, or none for another route.
fn tenant_route(rest: &str) -> Option<(Option<&str>, Option<&str>)> {
    let rest = rest.trim_end_matches('/');
    let (prefix, parameter) = match rest.strip_prefix('/')?.split_once('/') {
        Some((prefix, parameter)) => (Some(prefix), parameter),
        None => (None, rest.strip_prefix('/')?),
    };
    let inner = parameter.strip_prefix("{tenant")?.strip_suffix('}')?;
    if prefix.is_some_and(|prefix| prefix.contains(['{', '/'])) {
        return None;
    }
    match inner.strip_prefix(':') {
        Some(attribute) => Some((prefix, Some(attribute))),
        None if inner.is_empty() => Some((prefix, None)),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_route_names_the_prefix_and_the_attribute() {
        assert_eq!(tenant_route("/{tenant}"), Some((None, None)));
        assert_eq!(tenant_route("/{tenant:slug}/"), Some((None, Some("slug"))));
        assert_eq!(tenant_route("/publication/{tenant}"), Some((Some("publication"), None)));
        assert_eq!(tenant_route("/{tenant}/posts"), None);
        assert_eq!(tenant_route("/{resource}"), None);
        assert_eq!(tenant_route(""), None);
    }
}
