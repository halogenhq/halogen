//! The requests of a panel with tenants, under one of its tenants.

use laravel::Application;
use laravel::auth::Authenticatable;
use serde::Serialize;
use serde_json::Value;

use super::TestPanel;
use crate::tenancy::{self, Tenant};

impl<U: Authenticatable + Serialize, T> TestPanel<'_, U, T> {
    /// Sends the requests under `tenant`, at `{panel}/{tenant}`, where a panel with
    /// [`tenant`](crate::Panel::tenant)s answers its pages and resources, as in
    /// `app.halogen().tenant(&forge).index::<PostResource>()`, or after
    /// [`panel`](Self::panel) for another panel. The tenant's segment is its route key, or the value
    /// of the panel's [`tenant_slug_attribute`](crate::Panel::tenant_slug_attribute), after its
    /// [`tenant_route_prefix`](crate::Panel::tenant_route_prefix).
    ///
    /// # Panics
    ///
    /// When the panel has no tenants, and when the tenant's slug attribute isn't a string or a number.
    pub fn tenant<M: Tenant>(self, tenant: &M) -> Self {
        self.rebase(|app, path| format!("{path}{}", tenant_path(app, path, tenant)))
    }
}

/// The path of `tenant` under the panel at `path`, a path that may start with its domain's origin,
/// as the route of the tenant's home in `app` writes it: `/{tenant}`, `/{tenant:slug}` or
/// `/{prefix}/{tenant}`.
fn tenant_path<M: Tenant>(app: &Application, path: &str, tenant: &M) -> String {
    let panel = match path.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |slash| &rest[slash..]),
        None => path,
    };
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
    tenancy::tenant_path(prefix, &segment)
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
