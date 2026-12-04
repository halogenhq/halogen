//! The panel's Content Security Policy (D30): scripts run only with the request's nonce, and the
//! scripts those load, through `'strict-dynamic'`, with no `'unsafe-eval'`.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::http::header::{CONTENT_SECURITY_POLICY, HeaderValue};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

/// A directive of the panel's [`ContentSecurityPolicy`] that the host may add sources to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Directive {
    /// `script-src`. Browsers that know `'strict-dynamic'` ignore host sources here, and load only the
    /// scripts that the panel's own load, so an asset module needs no source.
    ScriptSrc,
    /// `style-src`: stylesheets, such as a [`theme_stylesheet`](crate::Panel::theme_stylesheet) on
    /// another origin.
    StyleSrc,
    /// `img-src`: images, such as avatars or uploads served from a CDN.
    ImgSrc,
    /// `font-src`: fonts that a theme stylesheet loads from another origin.
    FontSrc,
    /// `connect-src`: the origins that the page's scripts may fetch from, such as an API that a
    /// custom component calls.
    ConnectSrc,
    /// `media-src`: audio and video.
    MediaSrc,
    /// `frame-src`: the pages that the panel may embed, such as a video player.
    FrameSrc,
    /// `worker-src`: web workers.
    WorkerSrc,
    /// `frame-ancestors`: the pages that may embed the panel, only its own origin unless added.
    FrameAncestors,
}

impl Directive {
    fn name(self) -> &'static str {
        match self {
            Self::ScriptSrc => "script-src",
            Self::StyleSrc => "style-src",
            Self::ImgSrc => "img-src",
            Self::FontSrc => "font-src",
            Self::ConnectSrc => "connect-src",
            Self::MediaSrc => "media-src",
            Self::FrameSrc => "frame-src",
            Self::WorkerSrc => "worker-src",
            Self::FrameAncestors => "frame-ancestors",
        }
    }
}

/// The `Content-Security-Policy` header that the panel sends with each response. Its scripts run only
/// with the request's nonce, which the framework's view nonce (`laravel::view::csp_nonce`) gives
/// the page's tags, and the scripts that those load:
///
/// ```text
/// default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'unsafe-inline';
/// img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; object-src 'none';
/// base-uri 'none'; form-action 'self'; frame-ancestors 'self'
/// ```
///
/// No script is evaluated from a string, so the policy has no `'unsafe-eval'`. Add the origins that
/// the host's own content needs with [`Panel::content_security_policy`](crate::Panel::content_security_policy):
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))
/// ```
#[derive(Debug, Clone, Default)]
pub struct ContentSecurityPolicy {
    sources: BTreeMap<Directive, Vec<String>>,
}

impl ContentSecurityPolicy {
    /// Allows `sources`, such as `https://cdn.example.com` or `https:`, in `directive` besides the
    /// panel's own.
    ///
    /// # Panics
    ///
    /// When a source is empty, or holds whitespace, `;` or `,`, which would end the directive or the
    /// policy, and when it adds `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` to
    /// `script-src`, which the panel's strict script policy never allows.
    #[track_caller]
    pub fn add<S: Into<String>>(mut self, directive: Directive, sources: impl IntoIterator<Item = S>) -> Self {
        for source in sources {
            let source = source.into();
            assert!(
                !source.is_empty() && !source.contains(|c: char| c.is_whitespace() || c == ';' || c == ','),
                "`{source}` isn't a source of `{}`: give one origin, scheme or keyword at a time",
                directive.name(),
            );
            assert!(
                directive != Directive::ScriptSrc
                    || !["'unsafe-eval'", "'unsafe-inline'", "'unsafe-hashes'", "*"]
                        .iter()
                        .any(|unsafe_source| source.eq_ignore_ascii_case(unsafe_source)),
                "the panel's `script-src` runs only its own scripts, so it can't allow `{source}`",
            );
            self.sources.entry(directive).or_default().push(source);
        }
        self
    }

    /// The header's value, with the request's `nonce`.
    pub(crate) fn header(&self, nonce: &str) -> String {
        let nonce = format!("'nonce-{nonce}'");
        let directives: [(&str, Option<Directive>, &[&str]); 12] = [
            ("default-src", None, &["'self'"]),
            ("script-src", Some(Directive::ScriptSrc), &[&nonce, "'strict-dynamic'"]),
            ("style-src", Some(Directive::StyleSrc), &["'self'", "'unsafe-inline'"]),
            ("img-src", Some(Directive::ImgSrc), &["'self'", "data:", "blob:"]),
            ("font-src", Some(Directive::FontSrc), &["'self'"]),
            ("connect-src", Some(Directive::ConnectSrc), &["'self'"]),
            ("media-src", Some(Directive::MediaSrc), &[]),
            ("frame-src", Some(Directive::FrameSrc), &[]),
            ("worker-src", Some(Directive::WorkerSrc), &[]),
            ("object-src", None, &["'none'"]),
            ("base-uri", None, &["'none'"]),
            ("form-action", None, &["'self'"]),
        ];
        let mut policy: Vec<String> = directives
            .into_iter()
            .filter_map(|(name, directive, own)| {
                let added = directive.and_then(|directive| self.sources.get(&directive));
                // A directive that the panel leaves to `default-src` appears once the host adds to it.
                if own.is_empty() && added.is_none() {
                    return None;
                }
                let own = if own.is_empty() { &["'self'"][..] } else { own };
                let sources = own
                    .iter()
                    .copied()
                    .chain(added.into_iter().flatten().map(String::as_str));
                Some(format!("{name} {}", sources.collect::<Vec<_>>().join(" ")))
            })
            .collect();
        let ancestors = self.sources.get(&Directive::FrameAncestors).into_iter().flatten();
        policy.push(
            std::iter::once("frame-ancestors 'self'")
                .chain(ancestors.map(String::as_str))
                .collect::<Vec<_>>()
                .join(" "),
        );
        policy.join("; ")
    }
}

/// Gives each request a nonce, which the panel's page puts on its tags through the framework's view
/// nonce, and sends the panel's [`ContentSecurityPolicy`] with it.
pub(crate) struct SendContentSecurityPolicy(pub(crate) Arc<ContentSecurityPolicy>);

impl Middleware for SendContentSecurityPolicy {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let nonce = laravel::str::random(32);
        laravel::view::use_csp_nonce(&nonce);
        let mut response = next.run(request).await;
        let policy = HeaderValue::from_str(&self.0.header(&nonce))?;
        response.headers_mut().insert(CONTENT_SECURITY_POLICY, policy);
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_policy_runs_only_the_nonced_scripts() {
        assert_eq!(
            ContentSecurityPolicy::default().header("abc"),
            "default-src 'self'; script-src 'nonce-abc' 'strict-dynamic'; style-src 'self' 'unsafe-inline'; \
             img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; \
             form-action 'self'; frame-ancestors 'self'"
        );
    }

    #[test]
    fn the_host_adds_sources_after_the_panels_own() {
        let policy = ContentSecurityPolicy::default()
            .add(Directive::ImgSrc, ["https://cdn.example.com"])
            .add(Directive::ImgSrc, ["https://avatars.example.com"])
            .add(Directive::FrameSrc, ["https://www.youtube-nocookie.com"])
            .add(Directive::FrameAncestors, ["https://intranet.example.com"])
            .header("abc");
        assert!(
            policy.contains("; img-src 'self' data: blob: https://cdn.example.com https://avatars.example.com;"),
            "{policy}"
        );
        assert!(
            policy.contains("; frame-src 'self' https://www.youtube-nocookie.com;"),
            "{policy}"
        );
        assert!(
            policy.ends_with("; frame-ancestors 'self' https://intranet.example.com"),
            "{policy}"
        );
        assert!(!policy.contains("worker-src"), "{policy}");
    }

    #[test]
    #[should_panic(expected = "can't allow `'unsafe-eval'`")]
    fn scripts_are_never_evaluated_from_strings() {
        let _ = ContentSecurityPolicy::default().add(Directive::ScriptSrc, ["'unsafe-eval'"]);
    }

    #[test]
    #[should_panic(expected = "isn't a source of `img-src`")]
    fn a_source_cannot_end_the_directive() {
        let _ = ContentSecurityPolicy::default().add(Directive::ImgSrc, ["https://a.example; script-src *"]);
    }
}
