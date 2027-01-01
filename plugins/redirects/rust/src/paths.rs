use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};

/// How many characters of an address the tables hold.
pub(crate) const LONGEST: usize = 512;

/// What a `Location` header can't hold, beside what isn't ASCII.
const UNSENDABLE: &AsciiSet = &CONTROLS.add(b' ');

/// What a decoded path can't hold once it is part of an address.
const UNSAFE_IN_PATH: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'\\')
    .add(b'`')
    .add(b'{')
    .add(b'}');

/// `link` from its path on, without its scheme and host: `https://example.com/about/?tab=team` is `/about/?tab=team`.
pub(crate) fn relative(link: &str) -> String {
    let link = link.trim();
    let after_host = match link.split_once("://") {
        Some((_, rest)) if !link.starts_with('/') => rest.find('/').map_or("/", |slash| &rest[slash..]),
        _ => link,
    };
    if after_host.starts_with('/') {
        after_host.to_owned()
    } else {
        format!("/{after_host}")
    }
}

/// The path of `link`, decoded, without its scheme and host, its query string and fragment, or a
/// trailing slash: `https://example.com/b%C3%A0i/?utm_source=x` is `/bài`.
pub fn path_of(link: &str) -> String {
    let link = relative(link);
    let path = link.split(['?', '#']).next().unwrap_or_default();
    let path = match path.trim_end_matches('/') {
        "" => "/",
        path => path,
    }
    .to_owned();
    // No database keeps a path that decodes to anything but text.
    match percent_decode_str(&path).decode_utf8() {
        Ok(decoded) if !decoded.contains(|c: char| c.is_ascii_control()) => decoded.into_owned(),
        _ => path,
    }
}

/// What comes before the `/*` that a pattern ends in: `/blog` of `/blog/*`.
pub(crate) fn section_of(address: &str) -> Option<&str> {
    address.strip_suffix("/*")
}

/// Whether the `*` of `address`, if it has one, is the whole of its last segment.
pub(crate) fn has_valid_wildcard(address: &str) -> bool {
    !section_of(address).unwrap_or(address).contains('*')
}

/// The addresses that a redirect of `path` may have, the nearest first: `/a/b`, `/a/b/*`, `/a/*` and `/*` for `/a/b`.
pub(crate) fn addresses_for(path: &str) -> Vec<String> {
    let mut addresses = vec![path.to_owned()];
    let mut section = path.trim_end_matches('/');
    loop {
        addresses.push(format!("{section}/*"));
        match section.rfind('/') {
            Some(slash) => section = &section[..slash],
            None => break,
        }
    }
    addresses.retain(|address| fits(address));
    addresses
}

/// Whether the tables hold the whole of `address`.
pub(crate) fn fits(address: &str) -> bool {
    address.chars().count() <= LONGEST
}

/// Where the redirect from `from` to `to` leads `path`: a `*` of `to` takes what `path` has past the section of `from`.
pub(crate) fn filled(from: &str, to: &str, path: &str) -> String {
    let (Some(from), Some(section)) = (section_of(from), section_of(to)) else {
        return to.to_owned();
    };
    let rest = path.strip_prefix(from).unwrap_or_default().trim_start_matches('/');
    match (section, rest) {
        ("", "") => "/".to_owned(),
        (section, "") => section.to_owned(),
        (section, rest) => format!("{section}/{}", utf8_percent_encode(rest, UNSAFE_IN_PATH)),
    }
}

/// Whether `address` is a path of the website, or an address of one of `origins`.
pub(crate) fn is_allowed<O: AsRef<str>>(address: &str, origins: &[O]) -> bool {
    if address.contains(|c: char| c.is_ascii_control()) {
        return false;
    }
    if address.starts_with('/') {
        // A browser reads these as another website's address.
        return !address.starts_with("//") && !address.starts_with("/\\");
    }
    origins.iter().any(|origin| {
        address
            .strip_prefix(origin.as_ref())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
    })
}

/// Whether `origin` is a scheme and a host with nothing after them, as in `https://shop.example`.
pub(crate) fn is_origin(origin: &str) -> bool {
    let host = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"));
    host.is_some_and(|host| {
        !host.is_empty()
            && host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte))
    })
}

/// `address` as a `Location` header holds it, with the query string that the visitor came with.
pub(crate) fn location(address: &str, query: Option<&str>) -> String {
    let (address, fragment) = address.split_at(address.find('#').unwrap_or(address.len()));
    let query = match query.filter(|query| !query.is_empty()) {
        Some(query) => format!("{}{query}", if address.contains('?') { '&' } else { '?' }),
        None => String::new(),
    };
    utf8_percent_encode(&format!("{address}{query}{fragment}"), UNSENDABLE).to_string()
}

/// Whether one of `patterns`, in which `*` stands for any characters, matches the whole of `path`.
pub(crate) fn is_ignored<P: AsRef<str>>(path: &str, patterns: &[P]) -> bool {
    patterns.iter().any(|pattern| matches(pattern.as_ref(), path))
}

fn matches(pattern: &str, path: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return pattern == path;
    };
    let Some(mut left) = path.strip_prefix(start) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let end = parts.pop().unwrap_or_default();
    for part in parts {
        match left.find(part) {
            Some(at) => left = &left[at + part.len()..],
            None => return false,
        }
    }
    left.ends_with(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_read_by_its_path() {
        for (link, path) in [
            (
                " https://theforge.example/posts/a-headline/?utm_source=mail#comments ",
                "/posts/a-headline",
            ),
            ("/posts/a-headline", "/posts/a-headline"),
            ("posts/a-headline", "/posts/a-headline"),
            ("https://theforge.example", "/"),
            ("/", "/"),
            ("https://theforge.example/b%C3%A0i-c%C5%A9", "/bài-cũ"),
            ("/share?url=https://example.com/a", "/share"),
            ("/%00", "/%00"),
            ("/blog/*", "/blog/*"),
        ] {
            assert_eq!(path_of(link), path, "{link:?}");
        }
    }

    #[test]
    fn a_link_of_the_website_loses_its_scheme_and_host() {
        for (link, address) in [
            (
                "https://theforge.example/b%C3%A0i/?tab=team#top",
                "/b%C3%A0i/?tab=team#top",
            ),
            ("https://theforge.example", "/"),
            ("/posts/a-headline/", "/posts/a-headline/"),
            ("posts/a-headline", "/posts/a-headline"),
        ] {
            assert_eq!(relative(link), address, "{link:?}");
        }
    }

    #[test]
    fn the_nearest_address_of_a_path_comes_first() {
        assert_eq!(addresses_for("/a/b"), ["/a/b", "/a/b/*", "/a/*", "/*"]);
        assert_eq!(addresses_for("/"), ["/", "/*"]);
        assert_eq!(addresses_for(&format!("/a/{}", "b".repeat(LONGEST))), ["/a/*", "/*"]);
    }

    #[test]
    fn a_wildcard_takes_the_rest_of_the_path() {
        for (from, to, path, address) in [
            ("/blog/*", "/news/*", "/blog/2026/rust", "/news/2026/rust"),
            ("/blog/*", "/news/*", "/blog", "/news"),
            ("/blog/*", "/*", "/blog", "/"),
            ("/blog/*", "/*", "/blog//evil.example", "/evil.example"),
            ("/blog/*", "/news", "/blog/2026", "/news"),
            ("/blog/*", "/news/*", "/blog/50%?#", "/news/50%25%3F%23"),
            (
                "/blog/*",
                "https://blog.example/*",
                "/blog/rust",
                "https://blog.example/rust",
            ),
            ("/blog", "/news", "/blog", "/news"),
        ] {
            assert_eq!(filled(from, to, path), address, "{from} to {to} for {path}");
        }
    }

    #[test]
    fn a_wildcard_is_a_whole_last_segment() {
        for address in ["/blog", "/blog/*", "/*"] {
            assert!(has_valid_wildcard(address), "{address}");
        }
        for address in ["/blog*", "/*/blog", "/*/*", "/blog/*.html"] {
            assert!(!has_valid_wildcard(address), "{address}");
        }
    }

    #[test]
    fn only_the_website_and_the_named_origins_are_allowed() {
        let origins = ["https://shop.example"];
        for address in ["/about", "https://shop.example", "https://shop.example/sale?a=1#top"] {
            assert!(is_allowed(address, &origins), "{address}");
        }
        for address in [
            "about",
            "//evil.example",
            "/\\evil.example",
            "/\t/evil.example",
            "https://evil.example",
            "https://shop.example.evil.example",
            "https://shop.example@evil.example",
            "https://shop.example\\@evil.example",
            "javascript:alert(1)",
        ] {
            assert!(!is_allowed(address, &origins), "{address}");
        }
    }

    #[test]
    fn an_origin_is_a_scheme_and_a_host() {
        for origin in ["https://shop.example", "http://localhost:3000", "http://[::1]:3000"] {
            assert!(is_origin(origin), "{origin}");
        }
        for origin in [
            "shop.example",
            "https://",
            "https://shop.example/",
            "https://a@b",
            "ftp://a",
        ] {
            assert!(!is_origin(origin), "{origin}");
        }
    }

    #[test]
    fn the_ignored_paths_match_as_a_whole() {
        for path in [
            "/wp-login.php",
            "/wp-admin/setup",
            "/old/index.php",
            "/.env",
            "/a/.git/config",
        ] {
            assert!(is_ignored(path, crate::IGNORED_PATHS), "{path}");
        }
        for path in ["/", "/about", "/php", "/a.php/b", "/blog/wp-notes"] {
            assert!(!is_ignored(path, crate::IGNORED_PATHS), "{path}");
        }
    }

    #[test]
    fn a_visitor_keeps_their_query_string() {
        for (address, query, location_header) in [
            ("/about", None, "/about"),
            ("/about", Some("a=1&b=2"), "/about?a=1&b=2"),
            ("/search?q=rust#top", Some("a=1"), "/search?q=rust&a=1#top"),
            ("/bài mới", None, "/b%C3%A0i%20m%E1%BB%9Bi"),
            ("/b%C3%A0i", None, "/b%C3%A0i"),
        ] {
            assert_eq!(location(address, query), location_header, "{address:?}");
        }
    }
}
