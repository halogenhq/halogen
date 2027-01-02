use ammonia::url::{ParseError, Url};

// Any other, such as `javascript:` or `data:`, could run script in the panel.
pub(crate) const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

// As a browser parses it: one that hides `javascript:` behind spaces, tabs or capitals is refused too.
pub(crate) fn is_safe_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(url) => SCHEMES.contains(&url.scheme()),
        Err(error) => error == ParseError::RelativeUrlWithoutBase,
    }
}

// One that a client requests in the background: a relative URL, or one over HTTP.
pub(crate) fn is_web_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(url) => matches!(url.scheme(), "http" | "https"),
        Err(error) => error == ParseError::RelativeUrlWithoutBase,
    }
}

// `APP_URL`'s origin, on `domain` in place of its host if one is given, as a client sends one: without a path, in lower
// case and without its scheme's default port.
pub(crate) fn app_origin(domain: Option<&str>) -> String {
    origin_of(&laravel::config().app.url, domain)
}

fn origin_of(url: &str, domain: Option<&str>) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.trim_end_matches('/').to_owned();
    };
    if domain.is_some_and(|domain| parsed.set_host(Some(domain)).is_err()) {
        return url.trim_end_matches('/').to_owned();
    }
    parsed.origin().ascii_serialization()
}

// Where a person opens `path`: below `APP_URL` with its base path, on `domain` in place of its host if one is given, and
// without the user, the query and the fragment that it may hold. Without a host in `APP_URL`, it is `path` alone.
pub(crate) fn app_address(domain: Option<&str>, path: &str) -> String {
    address_of(&laravel::config().app.url, domain, path)
}

fn address_of(url: &str, domain: Option<&str>, path: &str) -> String {
    let Some(mut parsed) = Url::parse(url).ok().filter(Url::has_host) else {
        return path.to_owned();
    };
    // Only a URL without a host refuses these.
    let _ = parsed.set_username("");
    let _ = parsed.set_password(None);
    let _ = domain.map(|domain| parsed.set_host(Some(domain)));
    parsed.set_query(None);
    parsed.set_fragment(None);
    parsed.set_path(&format!("{}{path}", parsed.path().trim_end_matches('/')));
    parsed.as_str().trim_end_matches('/').to_owned()
}

// The pages' own paths carry no host, while a link that the host's code builds may name the application's.
pub(crate) fn path_of(url: &str) -> &str {
    let root = laravel::url::to("/");
    match url.strip_prefix(root.trim_end_matches('/')) {
        Some(path) if path.starts_with('/') => path,
        _ => url,
    }
}

// Without the request's own address, which behind a proxy that the application doesn't trust is the one that the proxy
// asked for.
pub(crate) fn vendor_asset(namespace: &str, path: &str) -> String {
    path_of(&laravel::url::vendor_asset(namespace, path)).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_keeps_the_base_path_and_drops_what_isnt_an_address() {
        for (url, domain, path, address) in [
            ("http://localhost:8000/", None, "/admin", "http://localhost:8000/admin"),
            (
                "https://ann:secret@example.com/shop/?theme=dark#top",
                None,
                "/admin",
                "https://example.com/shop/admin",
            ),
            (
                "https://example.com:8443/shop",
                Some("desk.example.com"),
                "",
                "https://desk.example.com:8443/shop",
            ),
            ("https://ann:secret@example.com:port", None, "/admin", "/admin"),
            ("", None, "/admin", "/admin"),
        ] {
            assert_eq!(address_of(url, domain, path), address, "{url}");
        }
    }

    #[test]
    fn an_origin_is_written_one_way_without_a_path() {
        for url in [
            "https://shop.example.com",
            "HTTPS://Shop.example.com/",
            "https://shop.example.com:443/app",
        ] {
            assert_eq!(origin_of(url, None), "https://shop.example.com", "{url}");
            assert_eq!(
                origin_of(url, Some("Desk.example.com")),
                "https://desk.example.com",
                "{url}"
            );
        }
        assert_eq!(
            origin_of("http://localhost:8001/app", Some("desk.example.com")),
            "http://desk.example.com:8001"
        );
    }

    #[test]
    fn relative_urls_and_web_mail_and_phone_schemes_are_safe() {
        for url in [
            "/blog/1",
            "blog/1",
            "/a:b",
            "?page=2",
            "#top",
            "//cdn.example.com/a.png",
            "https://example.com",
            "HTTP://example.com/a:b",
            "mailto:ann@example.com",
            "tel:+15550100",
        ] {
            assert!(is_safe_url(url), "{url}");
        }
    }

    #[test]
    fn a_web_url_is_relative_or_over_http() {
        for url in ["/actions/1", "?page=2", "https://example.com", "HTTP://example.com"] {
            assert!(is_web_url(url), "{url}");
        }
        for url in [
            "mailto:ann@example.com",
            "tel:+15550100",
            "javascript:x",
            "data:text/html,x",
        ] {
            assert!(!is_web_url(url), "{url}");
        }
    }

    #[test]
    fn script_and_other_schemes_are_refused_however_they_are_written() {
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            " javascript:x",
            "\u{1}javascript:x",
            "java\tscript:x",
            "java\nscript:x",
            "vbscript:x",
            "data:text/html,x",
            "file:///etc/passwd",
            "blob:https://example.com/1",
        ] {
            assert!(!is_safe_url(url), "{url:?}");
        }
    }
}
