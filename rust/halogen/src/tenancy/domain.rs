//! Tenant domains, as Filament's `tenantDomain`: a panel whose tenants each answer on a host of
//! their own, such as `forge.example.com`, rather than under `{panel}/{tenant}`.
//!
//! The tenant's routes form a domain group, `route.domain("{tenant}.example.com")`
//! (laravel-rust's routing guide, "Domain routing"), at the panel's path, where the host's
//! `{tenant}` label is the tenant's route key: laravel-rust's domain parameters capture a single
//! label and name no binding field, so the tenant is found by its model's route key, which
//! `#[model(route_key = "slug")]` sets.

/// The parameter that a tenant domain holds once, as one label of its host.
const PARAMETER: &str = "{tenant}";

/// What keeps `domain` from being a tenant domain: anything but host labels and one `{tenant}`
/// label, such as a scheme, a port, a path or another parameter.
pub(crate) fn problem(domain: &str) -> Option<String> {
    let labels: Vec<&str> = domain.split('.').collect();
    let parameters = labels.iter().filter(|label| **label == PARAMETER).count();
    let is_host = labels.iter().all(|label| *label == PARAMETER || is_label(label));
    (parameters != 1 || !is_host || labels.len() < 2).then(|| {
        format!(
            "its tenant domain `{domain}` isn't a host with one `{{tenant}}` label, such as `{{tenant}}.example.com`"
        )
    })
}

/// The host of the tenant whose route key is `segment` on the tenant `domain`, or none when the
/// segment can't be one label of a host.
pub(crate) fn host(domain: &str, segment: &str) -> Option<String> {
    is_label(segment).then(|| domain.replace(PARAMETER, &segment.to_ascii_lowercase()))
}

/// The absolute URL of `path` on the tenant's `host`, with the scheme and the port of `root`, the
/// panel's own URL, and the panel's `panel_path`.
pub(crate) fn url(root: &str, host: &str, panel_path: &str, path: &str) -> String {
    let (scheme, rest) = root.split_once("://").unwrap_or(("http", root));
    let authority = rest.split('/').next().unwrap_or_default();
    let port = authority
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(String::new(), |(_, port)| format!(":{port}"));
    format!("{scheme}://{host}{port}{}{path}", panel_path.trim_end_matches('/'))
}

/// Whether `label` is one label of a host, as laravel-rust's domain routing reads one.
fn is_label(label: &str) -> bool {
    !label.is_empty()
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tenant_domain_is_a_host_with_one_tenant_label() {
        assert_eq!(problem("{tenant}.example.com"), None);
        assert_eq!(problem("{tenant}.example"), None);
        assert_eq!(problem("admin.{tenant}.example.com"), None);
        for domain in [
            "example.com",
            "{tenant}",
            "{tenant}.{tenant}.com",
            "https://{tenant}.example.com",
            "{tenant}.example.com:8080",
            "{tenant}.example.com/admin",
            "{account}.example.com",
            "{tenant:slug}.example.com",
        ] {
            assert!(problem(domain).is_some(), "{domain}");
        }
    }

    #[test]
    fn a_tenants_url_keeps_the_panels_scheme_and_port() {
        let forge = host("{tenant}.example.com", "Forge").unwrap();
        assert_eq!(forge, "forge.example.com");
        assert_eq!(
            url("https://example.com/admin", &forge, "/admin", "/posts"),
            "https://forge.example.com/admin/posts"
        );
        assert_eq!(
            url("http://localhost:8001/admin", "anvil.localhost", "/admin", ""),
            "http://anvil.localhost:8001/admin"
        );
        assert_eq!(
            url("http://example.com", &forge, "", "/posts"),
            "http://forge.example.com/posts"
        );
        assert_eq!(host("{tenant}.example.com", "the anvil"), None);
    }
}
