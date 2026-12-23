// laravel-rust's domain parameters capture one label and name no binding field, so the tenant is found by its model's
// route key.

const PARAMETER: &str = "{tenant}";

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

pub(crate) fn host(domain: &str, segment: &str) -> Option<String> {
    is_label(segment).then(|| domain.replace(PARAMETER, &segment.to_ascii_lowercase()))
}

// Whether `host` is a tenant's on `domain`.
pub(crate) fn is_of(domain: &str, host: &str) -> bool {
    let domain = domain.to_ascii_lowercase();
    let Some((before, after)) = domain.split_once(PARAMETER) else {
        return false;
    };
    host.strip_prefix(before)
        .and_then(|rest| rest.strip_suffix(after))
        .is_some_and(is_label)
}

pub(crate) fn url(root: &str, host: &str, panel_path: &str, path: &str) -> String {
    let (scheme, rest) = root.split_once("://").unwrap_or(("http", root));
    let authority = rest.split('/').next().unwrap_or_default();
    let port = authority
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(String::new(), |(_, port)| format!(":{port}"));
    format!("{scheme}://{host}{port}{}{path}", panel_path.trim_end_matches('/'))
}

// As laravel-rust's domain routing reads one.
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
    fn a_tenants_host_has_one_label_in_place_of_the_parameter() {
        assert!(is_of("{tenant}.Example.com", "forge.example.com"));
        assert!(is_of("admin.{tenant}.example.com", "admin.forge.example.com"));
        for host in ["example.com", ".example.com", "a.b.example.com", "forge.example.org"] {
            assert!(!is_of("{tenant}.example.com", host), "{host}");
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
