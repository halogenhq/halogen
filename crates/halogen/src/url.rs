//! The URLs that the panel links to from the host's data: URL actions, record URLs, entries,
//! notifications' actions and the rich editor's links and images. `packages/react/src/lib/url.ts`
//! checks them again in the browser.

use ammonia::url::{ParseError, Url};

/// The schemes that the panel links to. Any other, such as `javascript:` or `data:`, could run
/// script in the panel.
pub(crate) const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

/// Whether `url` is relative, or has one of the [`SCHEMES`], as a browser parses it: one that
/// hides `javascript:` behind spaces, tabs or capitals is refused too.
pub(crate) fn is_safe_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(url) => SCHEMES.contains(&url.scheme()),
        Err(error) => error == ParseError::RelativeUrlWithoutBase,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
