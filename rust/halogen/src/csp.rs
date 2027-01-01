//! The panel's Content Security Policy (D30): scripts and style elements run only with the request's
//! nonce, scripts also when those load them, through `'strict-dynamic'`, with no `'unsafe-eval'`, and
//! the browsers' reports of what it refused. Every response of the panel carries it:
//!
//! ```text
//! default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
//! style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
//! font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
//! frame-ancestors 'self'
//! ```
//!
//! No script is evaluated from a string, so the policy has no `'unsafe-eval'`. The `<style>` elements
//! that the renderer adds as it runs, UI SDK's among them, read the nonce from the page's
//! `<meta property="csp-nonce">`. Only `style` attributes, which the components set to place and
//! size what they show, keep `'unsafe-inline'`. A host or a plugin adds the origins that its own
//! content needs to a [`Directive`] with
//! [`Panel::content_security_policy`](crate::Panel::content_security_policy), and asks for the
//! browsers' reports with
//! [`content_security_policy_report_to_panel`](crate::Panel::content_security_policy_report_to_panel):
//!
//! ```ignore
//! Panel::new(AdminPolicy::view_panel)
//!     .content_security_policy(Directive::ImgSrc, ["https://cdn.example.com"])
//!     .content_security_policy_report_to_panel()
//! ```
//!
//! A disk whose files the panel shows from an address of their own is named with
//! [`content_security_policy_disk`](crate::Panel::content_security_policy_disk).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::http::header::{CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY_REPORT_ONLY, HeaderName, HeaderValue};
use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;
use serde_json::Value;
use tokio::sync::OnceCell;

pub(crate) const REPORTS_PATH: &str = "/csp-reports";

const REPORT_GROUP: &str = "halogen-csp";

const MAX_LOGGED: usize = 20;

/// A directive of the panel's Content Security Policy that the host may add sources to, with
/// [`Panel::content_security_policy`](crate::Panel::content_security_policy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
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

#[derive(Debug, Clone, PartialEq, Eq)]
enum Reports {
    Panel,
    Url(String),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ContentSecurityPolicy {
    sources: BTreeMap<Directive, Vec<String>>,
    disks: Vec<String>,
    reports: Option<Reports>,
    is_report_only: bool,
}

impl ContentSecurityPolicy {
    #[track_caller]
    pub(crate) fn add(mut self, directive: Directive, sources: impl IntoIterator<Item = impl Into<String>>) -> Self {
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

    pub(crate) fn add_disk(mut self, disk: impl Into<String>) -> Self {
        self.disks.push(disk.into());
        self
    }

    pub(crate) fn disks(&self) -> &[String] {
        &self.disks
    }

    async fn with_disks(&self, filesystems: &Filesystems) -> Self {
        let mut origins: Vec<String> = Vec::new();
        let mut stores = BTreeMap::new();
        for name in &self.disks {
            collect_stores(filesystems, name, &mut stores);
        }
        for (name, disk) in stores {
            let (public, bucket) = match disk {
                DiskConfig::S3(disk) => (
                    &disk.public_url,
                    DiskConfig::S3(disk.clone().credentials("halogen", "halogen")),
                ),
                DiskConfig::LaravelCloud(disk) => (&disk.public_url, DiskConfig::LaravelCloud(disk.clone())),
                // The application's own origin serves the files of a local disk.
                DiskConfig::Local(_) | DiskConfig::ReadThrough(_) => continue,
            };
            let signed = match signed_url(bucket).await {
                Ok(url) => Some(url),
                Err(error) => {
                    tracing::warn!(
                        disk = name,
                        %error,
                        "the panel's Content Security Policy can't tell the address of the disk's signed URLs"
                    );
                    None
                }
            };
            for origin in public.iter().chain(&signed).filter_map(|url| origin_of(url)) {
                if !origins.iter().any(|found| found == origin) {
                    origins.push(origin.to_owned());
                }
            }
        }
        let policy = self.clone();
        if origins.is_empty() {
            return policy;
        }
        policy
            .add(Directive::ImgSrc, origins.iter())
            .add(Directive::MediaSrc, origins.iter())
    }

    #[track_caller]
    pub(crate) fn report_to(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        assert_source(&url, "report-uri");
        self.reports = Some(Reports::Url(url));
        self
    }

    // The log never holds the page's query or a sample of the refused code.
    pub(crate) fn report_to_panel(mut self) -> Self {
        self.reports = Some(Reports::Panel);
        self
    }

    pub(crate) fn report_only(mut self) -> Self {
        self.is_report_only = true;
        self
    }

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

    pub(crate) fn reports_to_panel(&self) -> bool {
        self.reports == Some(Reports::Panel)
    }

    fn report_url(&self, path: &str) -> Option<String> {
        match self.reports.as_ref()? {
            Reports::Panel => Some(laravel::url::to(&format!("{path}{REPORTS_PATH}"))),
            Reports::Url(url) => Some(url.clone()),
        }
    }

    fn header_name(&self) -> HeaderName {
        if self.is_report_only {
            CONTENT_SECURITY_POLICY_REPORT_ONLY
        } else {
            CONTENT_SECURITY_POLICY
        }
    }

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

// The disks that hold the files of the disk `name`: itself, and both of one that reads through to another.
fn collect_stores<'a>(filesystems: &'a Filesystems, name: &'a str, found: &mut BTreeMap<&'a str, &'a DiskConfig>) {
    let Some(disk) = filesystems.disks.get(name) else {
        return;
    };
    if found.insert(name, disk).is_none()
        && let DiskConfig::ReadThrough(disk) = disk
    {
        collect_stores(filesystems, &disk.primary, found);
        collect_stores(filesystems, &disk.fallback, found);
    }
}

// Signed on the machine, without a request.
async fn signed_url(bucket: DiskConfig) -> laravel::Result<String> {
    laravel::storage::build(bucket)?.temporary_url("file", 1.minute()).await
}

fn origin_of(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    url.get(..scheme.len() + "://".len() + host.len())
}

/// The URL of the application's running Vite dev server, which serves no page outside of debug mode.
pub(crate) fn dev_server() -> Option<String> {
    let app = &laravel::config().app;
    if !app.debug {
        return None;
    }
    std::fs::read_to_string(app.public_path("hot")).ok()
}

#[track_caller]
fn assert_source(source: &str, name: &str) {
    assert!(
        !source.is_empty() && !source.contains(|c: char| c.is_whitespace() || c == ';' || c == ','),
        "`{source}` isn't a source of `{name}`: give one origin, scheme or keyword at a time",
    );
}

pub(crate) struct SendContentSecurityPolicy {
    policy: Arc<ContentSecurityPolicy>,
    with_disks: OnceCell<ContentSecurityPolicy>,
    path: Cow<'static, str>,
}

impl SendContentSecurityPolicy {
    pub(crate) fn new(policy: Arc<ContentSecurityPolicy>, path: impl Into<Cow<'static, str>>) -> Self {
        Self {
            policy,
            with_disks: OnceCell::new(),
            path: path.into(),
        }
    }
}

impl Middleware for SendContentSecurityPolicy {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let nonce = laravel::str::random(32);
            laravel::view::use_csp_nonce(&nonce);
            let mut response = next.run(request).await;
            let report_url = self.policy.report_url(&self.path);
            let mut policy = Cow::Borrowed(if self.policy.disks.is_empty() {
                self.policy.as_ref()
            } else {
                self.with_disks
                    .get_or_init(|| async { self.policy.with_disks(&laravel::config().filesystems).await })
                    .await
            });
            // The socket of Vite's client. A policy can't name `[::1]`, which Vite may listen on.
            if let Some(url) = dev_server() {
                let socket = if url.starts_with("https:") { "wss:" } else { "ws:" };
                policy = Cow::Owned(policy.into_owned().add(Directive::ConnectSrc, [socket]));
            }
            let policy = HeaderValue::from_str(&policy.header(&nonce, report_url.as_deref()))?;
            let headers = response.headers_mut();
            // Appended, so that a page that forbids more, as the consent page forbids every frame, keeps its own policy.
            headers.append(self.policy.header_name(), policy);
            if let Some(url) = report_url {
                let endpoints = HeaderValue::from_str(&format!("{REPORT_GROUP}=\"{url}\""))?;
                headers.insert(HeaderName::from_static("reporting-endpoints"), endpoints);
            }
            Ok(response)
        })
    }
}

// Outside the session, since browsers send the reports without the page's cookies and CSRF token.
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

// Never a query string, which may hold what a user searched for, nor a sample of the refused code.
#[derive(Debug, PartialEq, Eq)]
struct Violation {
    page: String,
    directive: String,
    blocked: String,
    source: String,
    disposition: String,
}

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
            source: if line.is_empty() {
                file
            } else {
                format!("{file}:{line}")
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
        Value::Object(object) => match object.get("csp-report") {
            Some(report) => Some(vec![violation(report)]),
            // Safari sends one report of the Reporting API's shape, rather than a list of them.
            None if body["type"] == "csp-violation" => Some(vec![violation(&body["body"])]),
            None => None,
        },
        _ => None,
    }
}

fn without_query(url: &str) -> String {
    url.split(['?', '#']).next().unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use laravel::config::filesystems::{LaravelCloudDisk, LocalDisk, ReadThroughDisk};
    use laravel::testing::prelude::*;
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

    fn app() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let bucket =
                    |name: &str| LaravelCloudDisk::new(name, format!("https://{name}.r2.example.com"), "key", "secret");
                config
                    .filesystems
                    .add_disk("uploads", LocalDisk::new("storage/app/uploads"))
                    .add_disk("drafts", bucket("drafts"))
                    .add_disk("media", bucket("media").public_url("https://media.example.com/files"))
                    .add_disk("moving", ReadThroughDisk::new("media", "uploads"));
            })
            .create()
    }

    async fn header_with(disks: &[&str]) -> String {
        disks
            .iter()
            .fold(ContentSecurityPolicy::default(), |policy, disk| policy.add_disk(*disk))
            .with_disks(&laravel::config().filesystems)
            .await
            .header("abc", None)
    }

    #[laravel::test(app = app)]
    async fn a_disk_allows_its_public_and_its_signed_address_to_images_and_media(_app: Application) {
        let private = header_with(&["drafts"]).await;
        assert!(
            private.contains("; img-src 'self' data: blob: https://drafts.r2.example.com;"),
            "{private}"
        );
        assert!(
            private.contains("; media-src 'self' https://drafts.r2.example.com;"),
            "{private}"
        );

        let public = header_with(&["moving", "media"]).await;
        assert!(
            public.contains("; img-src 'self' data: blob: https://media.example.com https://media.r2.example.com;"),
            "{public}"
        );

        assert_eq!(
            header_with(&["uploads"]).await,
            ContentSecurityPolicy::default().header("abc", None),
            "the application serves a local disk's files"
        );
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
    fn each_report_format_logs_without_queries_or_samples() {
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
        let safari = json!({
            "type": "csp-violation",
            "url": "https://forge.example/admin/meetups",
            "body": {
                "documentURL": "https://forge.example/admin/meetups?page=2",
                "effectiveDirective": "style-src-elem",
                "blockedURL": "inline",
                "disposition": "enforce",
            },
        });
        let logged = &violations(&safari).expect("Safari's report")[0];
        assert_eq!(
            (logged.page.as_str(), logged.directive.as_str()),
            ("https://forge.example/admin/meetups", "style-src-elem")
        );
        assert_eq!(violations(&json!("nonsense")), None);
        assert_eq!(violations(&json!({ "other": 1 })), None);
        assert_eq!(violations(&json!({ "type": "deprecation", "body": {} })), None);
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
