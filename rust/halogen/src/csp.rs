//! The panel's Content Security Policy (D30): scripts and style elements run only with the request's
//! nonce, scripts also when those load them, through `'strict-dynamic'`, with no `'unsafe-eval'`, and
//! the browsers' reports of what it refused.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::http::header::{CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY_REPORT_ONLY, HeaderName, HeaderValue};
use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;
use serde_json::Value;

/// The path under the panel that [`ContentSecurityPolicy::report_to_panel`] sends reports to.
pub(crate) const REPORTS_PATH: &str = "/csp-reports";

/// The Reporting API's name of the endpoint that receives the reports.
const REPORT_GROUP: &str = "halogen-csp";

/// The most violations of one report request that the panel logs.
const MAX_LOGGED: usize = 20;

/// A directive of the panel's [`ContentSecurityPolicy`] that the host may add sources to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Directive {
    /// `script-src`. Browsers that know `'strict-dynamic'` ignore host sources here, and load only the
    /// scripts that the panel's own load, so an asset module needs no source.
    ScriptSrc,
    /// `style-src` and `style-src-elem`: stylesheets on another origin, such as a map's that a host's
    /// component loads.
    StyleSrc,
    /// `img-src`: images, such as avatars or uploads served from a CDN.
    ImgSrc,
    /// `font-src`: fonts that a stylesheet loads from another origin.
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
    pub(crate) fn name(self) -> &'static str {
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

/// Where the browsers send the reports of what the policy refused.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reports {
    /// `POST {panel}/csp-reports`, which logs them.
    Panel,
    /// A URL of the host's, such as a reporting service's.
    Url(String),
}

/// The `Content-Security-Policy` header that the panel sends with each response. Its scripts and
/// `<style>` elements run only with the request's nonce, which the framework's view nonce
/// (`laravel::view::csp_nonce`) gives the page's tags, and its scripts also when those load them:
///
/// ```text
/// default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
/// style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
/// font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
/// frame-ancestors 'self'
/// ```
///
/// No script is evaluated from a string, so the policy has no `'unsafe-eval'`. The `<style>` elements
/// that the renderer adds as it runs, UI SDK's among them, read the nonce from the page's
/// `<meta property="csp-nonce">`. Only `style` attributes, which the components set to place and
/// size what they show, keep `'unsafe-inline'`.
/// Add the origins that the host's own content needs, and a plugin's, with
/// [`Panel::content_security_policy`](crate::Panel::content_security_policy):
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]).report_to_panel())
/// ```
#[derive(Debug, Clone, Default)]
pub struct ContentSecurityPolicy {
    sources: BTreeMap<Directive, Vec<String>>,
    reports: Option<Reports>,
    is_report_only: bool,
}

impl ContentSecurityPolicy {
    /// Allows `sources`, such as `https://cdn.example.com` or `https:`, in `directive` besides the
    /// panel's own.
    ///
    /// # Panics
    ///
    /// When a source is empty, or holds whitespace, `;` or `,`, which would end the directive or the
    /// policy, and when it adds `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` to
    /// `script-src`, which the panel's strict script policy never allows, or `'unsafe-inline'` to
    /// `style-src`, whose elements need the nonce.
    #[track_caller]
    pub fn add<S: Into<String>>(mut self, directive: Directive, sources: impl IntoIterator<Item = S>) -> Self {
        for source in sources {
            let source = source.into();
            assert_source(&source, directive.name());
            assert!(
                directive != Directive::ScriptSrc
                    || !["'unsafe-eval'", "'unsafe-inline'", "'unsafe-hashes'", "*"]
                        .iter()
                        .any(|unsafe_source| source.eq_ignore_ascii_case(unsafe_source)),
                "the panel's `script-src` runs only its own scripts, so it can't allow `{source}`",
            );
            assert!(
                directive != Directive::StyleSrc || !source.eq_ignore_ascii_case("'unsafe-inline'"),
                "the panel's `style-src-elem` takes only nonced style elements, so it can't allow `{source}`",
            );
            self.sources.entry(directive).or_default().push(source);
        }
        self
    }

    /// Asks browsers to report each violation to `url`, such as a reporting service's endpoint, with
    /// the policy's `report-to`, which the `Reporting-Endpoints` header names, and the older
    /// `report-uri`, which the browsers without the Reporting API read.
    ///
    /// # Panics
    ///
    /// When `url` is empty, or holds whitespace, `;` or `,`.
    #[track_caller]
    pub fn report_to(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        assert_source(&url, "report-uri");
        self.reports = Some(Reports::Url(url));
        self
    }

    /// Asks browsers to report each violation to the panel's own `POST {panel}/csp-reports`, which
    /// logs it at the `warn` level, with the page's path, the directive, the refused source's origin
    /// and where in which script it happened, and never the page's query or a sample of the refused
    /// code. Each address sends at most 60 reports a minute, of at most 64 KB.
    pub fn report_to_panel(mut self) -> Self {
        self.reports = Some(Reports::Panel);
        self
    }

    /// Sends the policy as `Content-Security-Policy-Report-Only`: browsers report what it would refuse,
    /// and refuse nothing. Roll a stricter policy out with it, with [`report_to`](Self::report_to) or
    /// [`report_to_panel`](Self::report_to_panel), then enforce it once the reports are quiet.
    pub fn report_only(mut self) -> Self {
        self.is_report_only = true;
        self
    }

    /// Whether `directive` lets the page load `url`: a path of the panel's own origin, or a URL
    /// whose origin, scheme or the whole of it a source that the host added names.
    pub(crate) fn allows(&self, directive: Directive, url: &str) -> bool {
        if url.starts_with('/') && !url.starts_with("//") {
            return true;
        }
        let scheme = url.split_once(':').map(|(scheme, _)| scheme).unwrap_or_default();
        self.sources.get(&directive).into_iter().flatten().any(|source| {
            let source = source.trim_end_matches('/');
            source == "*"
                || source.eq_ignore_ascii_case(&format!("{scheme}:"))
                || url == source
                || url
                    .strip_prefix(source)
                    .is_some_and(|rest| rest.starts_with(['/', '?', '#']))
        })
    }

    /// Whether the policy allows every source that `earlier` allows.
    pub(crate) fn keeps_sources_of(&self, earlier: &Self) -> bool {
        earlier.sources.iter().all(|(directive, sources)| {
            let kept = self.sources.get(directive);
            sources
                .iter()
                .all(|source| kept.is_some_and(|kept| kept.contains(source)))
        })
    }

    /// The settings of one value that differ from `earlier`'s: where the reports go, and whether the
    /// policy only reports.
    pub(crate) fn changed_settings(&self, earlier: &Self) -> Vec<&'static str> {
        [
            (self.reports != earlier.reports).then_some("ContentSecurityPolicy::report_to"),
            (self.is_report_only != earlier.is_report_only).then_some("ContentSecurityPolicy::report_only"),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Whether the policy reports to the panel's own route, which the panel then registers.
    pub(crate) fn reports_to_panel(&self) -> bool {
        self.reports == Some(Reports::Panel)
    }

    /// The URL that the reports go to, for the panel at `path`.
    fn report_url(&self, path: &str) -> Option<String> {
        match self.reports.as_ref()? {
            Reports::Panel => Some(laravel::url::to(&format!("{path}{REPORTS_PATH}"))),
            Reports::Url(url) => Some(url.clone()),
        }
    }

    /// The name of the policy's header.
    fn header_name(&self) -> HeaderName {
        match self.is_report_only {
            true => CONTENT_SECURITY_POLICY_REPORT_ONLY,
            false => CONTENT_SECURITY_POLICY,
        }
    }

    /// The header's value, with the request's `nonce` and the URL that the reports go to, if any.
    pub(crate) fn header(&self, nonce: &str, report_url: Option<&str>) -> String {
        let nonce = format!("'nonce-{nonce}'");
        let styles = ["'self'", nonce.as_str()];
        let directives: [(&str, Option<Directive>, &[&str]); 14] = [
            ("default-src", None, &["'self'"]),
            ("script-src", Some(Directive::ScriptSrc), &[&nonce, "'strict-dynamic'"]),
            // Browsers that know `style-src-elem` and `style-src-attr` read those instead.
            ("style-src", Some(Directive::StyleSrc), &styles),
            ("style-src-elem", Some(Directive::StyleSrc), &styles),
            ("style-src-attr", None, &["'unsafe-inline'"]),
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
        if let Some(url) = report_url {
            policy.push(format!("report-uri {url}"));
            policy.push(format!("report-to {REPORT_GROUP}"));
        }
        policy.join("; ")
    }
}

/// Panics unless `source` is one source of the directive `name`.
#[track_caller]
fn assert_source(source: &str, name: &str) {
    assert!(
        !source.is_empty() && !source.contains(|c: char| c.is_whitespace() || c == ';' || c == ','),
        "`{source}` isn't a source of `{name}`: give one origin, scheme or keyword at a time",
    );
}

/// Gives each request a nonce, which the panel's page puts on its tags through the framework's view
/// nonce, and sends the [`ContentSecurityPolicy`] of the panel at its path with it.
pub(crate) struct SendContentSecurityPolicy(pub(crate) Arc<ContentSecurityPolicy>, pub(crate) Cow<'static, str>);

impl Middleware for SendContentSecurityPolicy {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let nonce = laravel::str::random(32);
        laravel::view::use_csp_nonce(&nonce);
        let mut response = next.run(request).await;
        let report_url = self.0.report_url(&self.1);
        let policy = HeaderValue::from_str(&self.0.header(&nonce, report_url.as_deref()))?;
        let headers = response.headers_mut();
        // Appended, so that a page that forbids more, as the consent page forbids every frame, keeps its own policy.
        headers.append(self.0.header_name(), policy);
        if let Some(url) = report_url {
            let endpoints = HeaderValue::from_str(&format!("{REPORT_GROUP}=\"{url}\""))?;
            headers.insert(HeaderName::from_static("reporting-endpoints"), endpoints);
        }
        Ok(response)
    }
}

/// Logs the browsers' reports of what the panel's policy refused: `POST {panel}/csp-reports`, which
/// [`ContentSecurityPolicy::report_to_panel`] adds, outside the session, since browsers send the
/// reports without the page's cookies and CSRF token. It takes both the Reporting API's
/// `application/reports+json` list and `report-uri`'s `application/csp-report` object, logs up to 20
/// violations of each, and answers `204`, or `400` to a body that is neither.
pub(crate) async fn store_report(request: Request) -> laravel::Result<StatusCode> {
    let body: Value = request
        .content()
        .and_then(|content| serde_json::from_slice(content).ok())
        .ok_or_else(|| laravel::abort(400))?;
    let violations = violations(&body).ok_or_else(|| laravel::abort(400))?;
    for violation in violations.into_iter().take(MAX_LOGGED) {
        tracing::warn!(
            page = %violation.page,
            directive = %violation.directive,
            blocked = %violation.blocked,
            source = %violation.source,
            disposition = %violation.disposition,
            "Panel Content Security Policy violation"
        );
    }
    Ok(StatusCode::NO_CONTENT)
}

/// What the panel logs of one violation: never a query string, which may hold what a user searched
/// for, nor the sample of the refused code.
#[derive(Debug, PartialEq, Eq)]
struct Violation {
    page: String,
    directive: String,
    blocked: String,
    source: String,
    disposition: String,
}

/// The violations of a report `body`: a Reporting API list of `csp-violation` reports, or a
/// `report-uri` object. None for anything else.
fn violations(body: &Value) -> Option<Vec<Violation>> {
    let text = |report: &Value, keys: &[&str]| {
        keys.iter()
            .find_map(|key| report.get(key))
            .map(|value| match value {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .unwrap_or_default()
    };
    let violation = |report: &Value| {
        let file = without_query(&text(report, &["sourceFile", "source-file"]));
        let line = text(report, &["lineNumber", "line-number"]);
        Violation {
            page: without_query(&text(report, &["documentURL", "document-uri"])),
            directive: text(report, &["effectiveDirective", "effective-directive"]),
            blocked: without_query(&text(report, &["blockedURL", "blocked-uri"])),
            source: match line.is_empty() {
                true => file,
                false => format!("{file}:{line}"),
            },
            disposition: text(report, &["disposition"]),
        }
    };
    match body {
        Value::Array(reports) => Some(
            reports
                .iter()
                .filter(|report| report["type"] == "csp-violation")
                .map(|report| violation(&report["body"]))
                .collect(),
        ),
        Value::Object(object) => object.get("csp-report").map(|report| vec![violation(report)]),
        _ => None,
    }
}

/// `url` without its query and fragment.
fn without_query(url: &str) -> String {
    url.split(['?', '#']).next().unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_source_allows_the_urls_of_its_origin_or_its_scheme() {
        let csp = ContentSecurityPolicy::default().add(Directive::StyleSrc, ["https://fonts.example.com"]);
        assert!(csp.allows(Directive::StyleSrc, "/build/extensions.css"));
        assert!(csp.allows(Directive::StyleSrc, "https://fonts.example.com/css/map.css"));
        assert!(!csp.allows(Directive::StyleSrc, "https://fonts.example.com.evil.test/map.css"));
        assert!(!csp.allows(Directive::StyleSrc, "https://cdn.example.com/map.css"));
        assert!(!csp.allows(Directive::StyleSrc, "//cdn.example.com/map.css"));
        let https = ContentSecurityPolicy::default().add(Directive::StyleSrc, ["https:"]);
        assert!(https.allows(Directive::StyleSrc, "https://cdn.example.com/map.css"));
        assert!(!https.allows(Directive::ImgSrc, "https://cdn.example.com/a.png"));
    }

    #[test]
    fn the_default_policy_runs_only_the_nonced_scripts_and_style_elements() {
        assert_eq!(
            ContentSecurityPolicy::default().header("abc", None),
            "default-src 'self'; script-src 'nonce-abc' 'strict-dynamic'; style-src 'self' 'nonce-abc'; \
             style-src-elem 'self' 'nonce-abc'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:; \
             font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
             frame-ancestors 'self'"
        );
        assert_eq!(ContentSecurityPolicy::default().header_name(), CONTENT_SECURITY_POLICY);
    }

    #[test]
    fn the_host_adds_sources_after_the_panels_own() {
        let policy = ContentSecurityPolicy::default()
            .add(Directive::ImgSrc, ["https://cdn.example.com"])
            .add(Directive::ImgSrc, ["https://avatars.example.com"])
            .add(Directive::StyleSrc, ["https://fonts.example.com"])
            .add(Directive::FrameSrc, ["https://www.youtube-nocookie.com"])
            .add(Directive::FrameAncestors, ["https://intranet.example.com"])
            .header("abc", None);
        assert!(
            policy.contains("; img-src 'self' data: blob: https://cdn.example.com https://avatars.example.com;"),
            "{policy}"
        );
        assert!(
            policy.contains("; style-src-elem 'self' 'nonce-abc' https://fonts.example.com;"),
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
    fn the_reports_go_where_the_policy_asks() {
        let policy = ContentSecurityPolicy::default().report_to("https://reports.example.com/csp");
        assert_eq!(
            policy.report_url("/admin").as_deref(),
            Some("https://reports.example.com/csp")
        );
        assert!(!policy.reports_to_panel());
        let header = policy.header("abc", Some("https://reports.example.com/csp"));
        assert!(
            header.ends_with("; report-uri https://reports.example.com/csp; report-to halogen-csp"),
            "{header}"
        );
        assert!(ContentSecurityPolicy::default().report_to_panel().reports_to_panel());
        let report_only = ContentSecurityPolicy::default().report_only();
        assert_eq!(report_only.header_name(), CONTENT_SECURITY_POLICY_REPORT_ONLY);
    }

    #[test]
    fn both_report_formats_log_without_queries_or_samples() {
        let reporting_api = json!([
            {
                "type": "csp-violation",
                "body": {
                    "documentURL": "https://forge.example/admin/posts?search=secret",
                    "effectiveDirective": "style-src-elem",
                    "blockedURL": "inline",
                    "sourceFile": "https://forge.example/vendor/halogen/assets/chart.js?id=1",
                    "lineNumber": 12,
                    "disposition": "enforce",
                    "sample": "secret",
                },
            },
            { "type": "deprecation", "body": {} },
        ]);
        assert_eq!(
            violations(&reporting_api),
            Some(vec![Violation {
                page: "https://forge.example/admin/posts".into(),
                directive: "style-src-elem".into(),
                blocked: "inline".into(),
                source: "https://forge.example/vendor/halogen/assets/chart.js:12".into(),
                disposition: "enforce".into(),
            }])
        );
        let report_uri = json!({
            "csp-report": {
                "document-uri": "https://forge.example/admin#top",
                "effective-directive": "script-src-elem",
                "blocked-uri": "https://evil.example/x.js?q=1",
                "disposition": "report",
            },
        });
        let logged = &violations(&report_uri).expect("a report")[0];
        assert_eq!(
            (logged.page.as_str(), logged.blocked.as_str(), logged.source.as_str()),
            ("https://forge.example/admin", "https://evil.example/x.js", "")
        );
        assert_eq!(violations(&json!("nonsense")), None);
        assert_eq!(violations(&json!({ "other": 1 })), None);
    }

    #[test]
    #[should_panic(expected = "can't allow `'unsafe-eval'`")]
    fn scripts_are_never_evaluated_from_strings() {
        let _ = ContentSecurityPolicy::default().add(Directive::ScriptSrc, ["'unsafe-eval'"]);
    }

    #[test]
    #[should_panic(expected = "takes only nonced style elements")]
    fn style_elements_always_need_the_nonce() {
        let _ = ContentSecurityPolicy::default().add(Directive::StyleSrc, ["'unsafe-inline'"]);
    }

    #[test]
    #[should_panic(expected = "isn't a source of `img-src`")]
    fn a_source_cannot_end_the_directive() {
        let _ = ContentSecurityPolicy::default().add(Directive::ImgSrc, ["https://a.example; script-src *"]);
    }
}
