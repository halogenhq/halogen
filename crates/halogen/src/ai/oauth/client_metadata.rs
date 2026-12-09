//! Client ID Metadata Documents, by which MCP's authorization spec registers a client without a
//! registration step (draft-ietf-oauth-client-id-metadata-document, revision 03): the client's ID is
//! an HTTPS URL, and the document at that URL describes it.
//!
//! The authorization server fetches the document from a URL that anyone may send it, so each fetch
//! goes through one dedicated `laravel::http::client` client hardened against server-side request
//! forgery (the draft's section 10.7): it reaches HTTPS URLs alone, refuses a host that is or
//! resolves to a special-use address (RFC 6890: private, loopback, link-local and the like), follows
//! no redirect and uses no proxy, reads 5 KB at most (section 10.11) within 5 seconds, and the cache
//! keeps what it read. An identity provider's JWK set, which enterprise-managed authorization
//! verifies ID-JAGs with, comes through the same client.

use std::error::Error as StdError;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::LazyLock;

use laravel::cache;
use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};
use laravel::http::client::reqwest::{Url, redirect};
use laravel::http::client::{self, Client};
use laravel::stream::TryStreamExt;
use laravel::time::ToSpan;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// The most a Client ID Metadata Document may weigh, as the draft's section 10.11 recommends.
pub const MAX_DOCUMENT_BYTES: usize = 5 * 1024;

/// How long a fetch may take, from the connection to the last byte.
const FETCH_SECONDS: i64 = 5;

/// The shortest and the longest time the cache keeps a fetched document fresh, whatever its
/// `Cache-Control` says, and how long without one (the draft's section 6.2).
const MIN_FRESH_SECONDS: i64 = 5 * 60;
const MAX_FRESH_SECONDS: i64 = 24 * 60 * 60;
const DEFAULT_FRESH_SECONDS: i64 = 60 * 60;

/// How long a document stays in the cache once it is stale, to stand in for it while its URL can't
/// be reached (the draft's section 6.1).
const STALE_SECONDS: i64 = 24 * 60 * 60;

/// The token endpoint's client authentication methods that rest on a shared secret, which a public
/// document can't hold (the draft's section 4.1).
const SECRET_METHODS: [&str; 3] = ["client_secret_post", "client_secret_basic", "client_secret_jwt"];

/// A client's metadata, as its Client ID Metadata Document holds it (RFC 7591's client metadata).
/// The authorization server checks a request's `redirect_uri`, grant type and client
/// authentication against it, and the consent screen shows its name, logo and host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientMetadata {
    /// The client's ID: the URL the document was fetched from.
    pub client_id: String,
    /// The client's name, as the client asserts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// The client's home page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_uri: Option<String>,
    /// The client's logo, which a consent screen fetches and serves itself rather than linking to
    /// (the draft's section 10.9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    /// The client's privacy policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_uri: Option<String>,
    /// The client's terms of service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tos_uri: Option<String>,
    /// The URIs that an authorization response may go to, each compared by simple string comparison.
    #[serde(default)]
    pub redirect_uris: Vec<String>,
    /// The grant types the client uses, `authorization_code` alone when the document names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_types: Option<Vec<String>>,
    /// The response types the client uses, `code` alone when the document names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_types: Option<Vec<String>>,
    /// The one client authentication method at the token endpoint, which RFC 7591 defines and the
    /// draft doesn't recommend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_method: Option<String>,
    /// The client authentication methods the client supports at the token endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_endpoint_auth_methods_supported: Option<Vec<String>>,
    /// The URL of the client's JWK set, for `private_key_jwt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jwks_uri: Option<String>,
    /// The client's JWK set, for `private_key_jwt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jwks: Option<Value>,
    /// The scopes the client may ask for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

impl ClientMetadata {
    /// The client's authentication methods at the token endpoint, by the draft's section 5:
    /// `token_endpoint_auth_methods_supported`, else `token_endpoint_auth_method`, else `none`, never
    /// RFC 7591's default of `client_secret_basic`.
    pub fn token_endpoint_auth_methods(&self) -> Vec<&str> {
        match (
            &self.token_endpoint_auth_methods_supported,
            &self.token_endpoint_auth_method,
        ) {
            (Some(methods), _) => methods.iter().map(String::as_str).collect(),
            (None, Some(method)) => vec![method.as_str()],
            (None, None) => vec!["none"],
        }
    }

    /// Whether the client uses the grant type `grant_type`, such as `authorization_code`.
    pub fn has_grant_type(&self, grant_type: &str) -> bool {
        match &self.grant_types {
            Some(grant_types) => grant_types.iter().any(|own| own == grant_type),
            None => grant_type == "authorization_code",
        }
    }

    /// Whether the client uses the response type `response_type`, such as `code`.
    pub fn has_response_type(&self, response_type: &str) -> bool {
        match &self.response_types {
            Some(response_types) => response_types.iter().any(|own| own == response_type),
            None => response_type == "code",
        }
    }

    /// Whether `redirect_uri` is one of the client's, by simple string comparison.
    pub fn has_redirect_uri(&self, redirect_uri: &str) -> bool {
        self.redirect_uris.iter().any(|own| own == redirect_uri)
    }

    /// The host of the client's ID, which a consent screen shows beside the name the client gives
    /// itself (the draft's section 10.6).
    pub fn host(&self) -> Option<String> {
        Url::parse(&self.client_id).ok()?.host_str().map(str::to_owned)
    }

    /// Why a document fetched for `client_id` can't describe it, if it can't: its `client_id`
    /// differs, it holds a shared secret or a method that rests on one, or both `jwks` and
    /// `jwks_uri` (the draft's sections 4 and 4.1).
    fn problem(&self, client_id: &str, document: &Value) -> Option<&'static str> {
        if self.client_id != client_id {
            return Some("the document's client_id isn't the URL it came from");
        }
        if document.get("client_secret").is_some() || document.get("client_secret_expires_at").is_some() {
            return Some("the document holds a client secret");
        }
        let methods = self.token_endpoint_auth_methods_supported.iter().flatten();
        if methods
            .chain(&self.token_endpoint_auth_method)
            .any(|method| SECRET_METHODS.contains(&method.as_str()))
        {
            return Some("the document names a client authentication method that rests on a shared secret");
        }
        if self.jwks.is_some() && self.jwks_uri.is_some() {
            return Some("the document holds both jwks and jwks_uri");
        }
        None
    }
}

/// Why a client's metadata couldn't be read, which the authorization server answers by the draft's
/// section 6.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientMetadataError {
    /// The client's ID isn't a Client ID Metadata Document's URL, or the document at it is invalid,
    /// too large, or not served with a `200`: `invalid_client`, which neither redirects the user to
    /// the client nor is cached.
    Invalid(String),
    /// The document's URL couldn't be reached, or its server failed: a `503` at the token endpoint,
    /// which a later try may get past.
    Unavailable(String),
}

impl fmt::Display for ClientMetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) | Self::Unavailable(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for ClientMetadataError {}

/// What the cache keeps of a client's document: its metadata and when it goes stale.
#[derive(Serialize, Deserialize)]
struct Cached {
    metadata: ClientMetadata,
    fresh_until: i64,
}

/// Whether `client_id` is a Client ID Metadata Document's URL, by the draft's section 3: HTTPS, a
/// host, no user info, a path other than `/` without `.` or `..` segments, and no fragment.
///
/// ```
/// use halogen::ai::oauth::client_metadata::is_client_id_url;
///
/// assert!(is_client_id_url("https://claude.ai/oauth/mcp-oauth-client-metadata"));
/// assert!(!is_client_id_url("https://claude.ai/"));
/// assert!(!is_client_id_url("http://claude.ai/client.json"));
/// assert!(!is_client_id_url("forge-cli"));
/// ```
pub fn is_client_id_url(client_id: &str) -> bool {
    let Ok(url) = Url::parse(client_id) else {
        return false;
    };
    let path = client_id
        .split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|start| &rest[start..]))
        .unwrap_or_default();
    let path = path.split(['?', '#']).next().unwrap_or_default();
    url.scheme() == "https"
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && !client_id.contains('#')
        && path.len() > 1
        && !path.split('/').any(|segment| segment == "." || segment == "..")
}

/// The metadata of the client whose ID is the URL `client_id`, from its Client ID Metadata
/// Document: fetched through the hardened client, checked, and kept in the cache as long as its
/// `Cache-Control` says, between 5 minutes and a day, an hour without one. A stale copy stands in
/// for a day while the URL can't be reached, and nothing that fails is cached.
///
/// # Errors
///
/// [`ClientMetadataError::Invalid`] when `client_id` isn't a document's URL or the document is
/// invalid, and [`ClientMetadataError::Unavailable`] when it can't be reached.
pub async fn client_metadata(client_id: &str) -> Result<ClientMetadata, ClientMetadataError> {
    if !is_client_id_url(client_id) {
        return Err(ClientMetadataError::Invalid(
            "the client's ID isn't a client metadata document's URL".to_owned(),
        ));
    }
    let key = format!(
        "halogen.oauth.client_metadata:{}",
        hex::encode(Sha256::digest(client_id))
    );
    let cached = match cache::get::<Cached>(&key).await {
        Ok(cached) => cached,
        Err(error) => {
            laravel::report(error);
            None
        }
    };
    let now = laravel::now().timestamp().as_second();
    if let Some(cached) = &cached
        && cached.fresh_until > now
    {
        return Ok(cached.metadata.clone());
    }
    let fetched = match fetch::<Value>(client_id, MAX_DOCUMENT_BYTES).await {
        Ok(fetched) => fetched,
        Err(FetchError::Unavailable(reason)) => {
            return match cached {
                Some(cached) => Ok(cached.metadata),
                None => Err(ClientMetadataError::Unavailable(reason)),
            };
        }
        Err(FetchError::Refused(reason)) => return Err(ClientMetadataError::Invalid(reason)),
    };
    let metadata = serde_json::from_value::<ClientMetadata>(fetched.body.clone())
        .map_err(|error| ClientMetadataError::Invalid(format!("the client metadata document is malformed: {error}")))?;
    if let Some(problem) = metadata.problem(client_id, &fetched.body) {
        return Err(ClientMetadataError::Invalid(problem.to_owned()));
    }
    let fresh = fetched.fresh_seconds();
    let entry = Cached {
        metadata,
        fresh_until: now + fresh,
    };
    if let Err(error) = cache::put(&key, &entry, (fresh + STALE_SECONDS).seconds()).await {
        laravel::report(error);
    }
    Ok(entry.metadata)
}

/// A JSON document that [`fetch`] read, with what its `Cache-Control` says.
pub(crate) struct Fetched<T> {
    pub(crate) body: T,
    max_age: Option<i64>,
    no_store: bool,
}

impl<T> Fetched<T> {
    /// How long the cache keeps the document fresh: its `max-age` between 5 minutes and a day, the
    /// least for `no-store` or `no-cache`, and an hour without either.
    pub(crate) fn fresh_seconds(&self) -> i64 {
        match (self.no_store, self.max_age) {
            (true, _) => MIN_FRESH_SECONDS,
            (false, Some(max_age)) => max_age.clamp(MIN_FRESH_SECONDS, MAX_FRESH_SECONDS),
            (false, None) => DEFAULT_FRESH_SECONDS,
        }
    }
}

/// Why [`fetch`] read nothing.
#[derive(Debug)]
pub(crate) enum FetchError {
    /// The URL or its address isn't one the client may reach, or what it served isn't a document:
    /// not a `200`, too large, or not JSON.
    Refused(String),
    /// The URL couldn't be reached in time, or its server failed.
    Unavailable(String),
}

/// The hardened client: no redirects, no proxy, HTTPS alone, and a resolver that refuses
/// special-use addresses. One client keeps one connection pool, as laravel-rust's dedicated clients
/// do, and the application's HTTP fakes answer it in tests.
static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::new()
        .timeout(FETCH_SECONDS.seconds())
        .connect_timeout(FETCH_SECONDS.seconds())
        .configure_transport(|transport| {
            transport
                .redirect(redirect::Policy::none())
                .no_proxy()
                .https_only(true)
                .dns_resolver(PublicResolver)
        })
});

/// Reads the JSON document at `url` through the hardened client, `max_bytes` at most.
pub(crate) async fn fetch<T: DeserializeOwned>(url: &str, max_bytes: usize) -> Result<Fetched<T>, FetchError> {
    let parsed = Url::parse(url).map_err(|_| FetchError::Refused(format!("`{url}` isn't a URL")))?;
    if parsed.scheme() != "https" {
        return Err(FetchError::Refused(format!("`{url}` isn't an HTTPS URL")));
    }
    // An address in the URL never reaches the resolver, so it is checked here.
    let Some(host) = parsed.host_str() else {
        return Err(FetchError::Refused(format!("`{url}` has no host")));
    };
    if host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse()
        .is_ok_and(is_special_use)
    {
        return Err(FetchError::Refused(format!("`{url}` is a special-use address")));
    }
    let read = async {
        let response = CLIENT
            .get(url)
            .accept_json()
            .total_timeout(FETCH_SECONDS.seconds())
            .stream()
            .await
            .map_err(|error| classify(url, &error))?;
        if response.status() != 200 {
            return Err(match response.server_error() {
                true => FetchError::Unavailable(format!("`{url}` answered {}", response.status())),
                false => FetchError::Refused(format!("`{url}` answered {}, not 200", response.status())),
            });
        }
        let too_large = || FetchError::Refused(format!("`{url}` served more than {max_bytes} bytes"));
        if response
            .header("content-length")
            .and_then(|length| length.parse::<usize>().ok())
            .is_some_and(|length| length > max_bytes)
        {
            return Err(too_large());
        }
        let (max_age, no_store) = cache_control(response.header("cache-control").unwrap_or_default());
        let mut chunks = response.chunks();
        let mut body = Vec::new();
        while let Some(chunk) = chunks.try_next().await.map_err(|error| classify(url, &error))? {
            if body.len() + chunk.len() > max_bytes {
                return Err(too_large());
            }
            body.extend_from_slice(&chunk);
        }
        let body = serde_json::from_slice(&body)
            .map_err(|error| FetchError::Refused(format!("`{url}` didn't serve the expected JSON: {error}")))?;
        Ok(Fetched {
            body,
            max_age,
            no_store,
        })
    };
    laravel::task::timeout(FETCH_SECONDS.seconds(), read)
        .await
        .unwrap_or_else(|_| {
            Err(FetchError::Unavailable(format!(
                "`{url}` took longer than {FETCH_SECONDS} seconds"
            )))
        })
}

/// A failed request as a refusal when the resolver refused the host's address, and as an
/// unavailable URL otherwise.
fn classify(url: &str, error: &client::Error) -> FetchError {
    let mut source: Option<&(dyn StdError + 'static)> = Some(error);
    while let Some(cause) = source {
        if cause.is::<SpecialUseAddress>() {
            return FetchError::Refused(format!("`{url}` resolves to a special-use address"));
        }
        source = cause.source();
    }
    FetchError::Unavailable(format!("`{url}` couldn't be reached: {error}"))
}

/// The `max-age` of a `Cache-Control` header, and whether it says `no-store` or `no-cache`.
fn cache_control(header: &str) -> (Option<i64>, bool) {
    let mut max_age = None;
    let mut no_store = false;
    for directive in header.split(',').map(str::trim) {
        let (name, value) = directive.split_once('=').unwrap_or((directive, ""));
        match name.to_ascii_lowercase().as_str() {
            "max-age" => max_age = value.trim_matches('"').parse().ok(),
            "no-store" | "no-cache" => no_store = true,
            _ => {}
        }
    }
    (max_age, no_store)
}

/// A host that resolved to a special-use address, which the hardened client never connects to.
#[derive(Debug)]
struct SpecialUseAddress(String);

impl fmt::Display for SpecialUseAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` resolves to a special-use address", self.0)
    }
}

impl StdError for SpecialUseAddress {}

/// The runtime's resolver, which refuses a host when any of its addresses is special-use, so that a
/// DNS answer that mixes a public address with a private one can't reach the private one.
struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            if addresses.is_empty() || addresses.iter().any(|address| is_special_use(address.ip())) {
                return Err(Box::new(SpecialUseAddress(host)) as Box<dyn StdError + Send + Sync>);
            }
            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

/// Whether `ip` is one of RFC 6890's special-use addresses, or another that no public server has:
/// private, shared, loopback, link-local, documentation, benchmarking, multicast, reserved, and
/// the IPv6 ranges that embed an IPv4 address or translate to one.
pub(crate) fn is_special_use(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_special_use_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => is_special_use_v4(mapped),
            None => is_special_use_v6(ip),
        },
    }
}

fn is_special_use_v4(ip: Ipv4Addr) -> bool {
    let [first, second, third, _] = ip.octets();
    first == 0
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast()
        || ip.is_broadcast()
        // Shared address space, 100.64.0.0/10.
        || (first == 100 && (64..128).contains(&second))
        // IETF protocol assignments, 192.0.0.0/24, and the 6to4 relay, 192.88.99.0/24.
        || (first == 192 && second == 0 && third == 0)
        || (first == 192 && second == 88 && third == 99)
        // Benchmarking, 198.18.0.0/15.
        || (first == 198 && (second == 18 || second == 19))
        // Reserved, 240.0.0.0/4.
        || first >= 240
}

fn is_special_use_v6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || ip.is_unique_local()
        || ip.is_unicast_link_local()
        // IPv4-compatible addresses, ::/96.
        || segments[..6] == [0; 6]
        // NAT64, 64:ff9b::/96 and 64:ff9b:1::/48.
        || (segments[0] == 0x64 && segments[1] == 0xff9b)
        // Discard-only, 100::/64.
        || (segments[0] == 0x100 && segments[1..4] == [0; 3])
        // IETF protocol assignments with Teredo, 2001::/23, and documentation, 2001:db8::/32.
        || (segments[0] == 0x2001 && (segments[1] < 0x200 || segments[1] == 0xdb8))
        // 6to4, 2002::/16.
        || segments[0] == 0x2002
        // Site-local, fec0::/10, which RFC 3879 deprecated.
        || (segments[0] & 0xffc0) == 0xfec0
}

#[cfg(test)]
mod tests {
    use laravel::Application;
    use serde_json::json;

    use super::*;

    const CLAUDE: &str = "https://claude.ai/oauth/mcp-oauth-client-metadata";

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    fn document() -> Value {
        json!({
            "client_id": CLAUDE,
            "client_name": "Claude",
            "redirect_uris": ["https://claude.ai/api/mcp/auth_callback"],
            "token_endpoint_auth_method": "none",
        })
    }

    #[test]
    fn a_client_id_url_is_https_with_a_path_and_without_user_info_dot_segments_or_a_fragment() {
        assert!(is_client_id_url(CLAUDE));
        assert!(is_client_id_url("https://example.com:8443/client?v=1"));
        assert!(!is_client_id_url("https://example.com"));
        assert!(!is_client_id_url("https://example.com/"));
        assert!(!is_client_id_url("http://example.com/client"));
        assert!(!is_client_id_url("https://user@example.com/client"));
        assert!(!is_client_id_url("https://example.com/a/../client"));
        assert!(!is_client_id_url("https://example.com/./client"));
        assert!(!is_client_id_url("https://example.com/client#top"));
        assert!(!is_client_id_url("forge-cli"));
    }

    #[test]
    fn special_use_addresses_are_refused_and_public_ones_allowed() {
        for special in [
            "0.0.0.0",
            "10.1.2.3",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.0.0.8",
            "192.0.2.1",
            "192.168.1.1",
            "198.18.0.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::127.0.0.1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::a00:1",
            "100::1",
            "2001::1",
            "2001:db8::1",
            "2002:a00:1::1",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "fec0::1",
            "ff02::1",
        ] {
            assert!(is_special_use(special.parse().unwrap()), "{special}");
        }
        for public in [
            "1.1.1.1",
            "8.8.8.8",
            "160.79.104.10",
            "2606:4700:4700::1111",
            "::ffff:1.1.1.1",
        ] {
            assert!(!is_special_use(public.parse().unwrap()), "{public}");
        }
    }

    #[test]
    fn the_cache_keeps_a_document_between_5_minutes_and_a_day() {
        let fresh = |header: &str| {
            let (max_age, no_store) = cache_control(header);
            Fetched {
                body: (),
                max_age,
                no_store,
            }
            .fresh_seconds()
        };
        assert_eq!(fresh(""), 3600);
        assert_eq!(fresh("public, max-age=600"), 600);
        assert_eq!(fresh("max-age=10"), 300);
        assert_eq!(fresh("max-age=604800"), 86400);
        assert_eq!(fresh("no-store"), 300);
    }

    #[test]
    fn a_document_without_a_method_authenticates_with_none_and_uses_the_code_grant() {
        let metadata: ClientMetadata = serde_json::from_value(json!({ "client_id": CLAUDE })).unwrap();
        assert_eq!(metadata.token_endpoint_auth_methods(), ["none"]);
        assert!(metadata.has_grant_type("authorization_code"));
        assert!(!metadata.has_grant_type("urn:ietf:params:oauth:grant-type:jwt-bearer"));
        assert!(metadata.has_response_type("code"));
        assert_eq!(metadata.host().as_deref(), Some("claude.ai"));
    }

    #[laravel::test(app = application)]
    async fn a_document_is_fetched_checked_and_cached(_app: Application) {
        let http = client::fake().with(CLAUDE, document()).prevent_stray_requests();

        let metadata = client_metadata(CLAUDE).await.unwrap();
        assert_eq!(metadata.client_name.as_deref(), Some("Claude"));
        assert!(metadata.has_redirect_uri("https://claude.ai/api/mcp/auth_callback"));
        assert!(!metadata.has_redirect_uri("https://claude.ai/api/mcp/auth_callback/"));
        assert_eq!(client_metadata(CLAUDE).await.unwrap(), metadata);

        http.assert_sent_count(1);
        http.assert_sent(|request| request.url() == CLAUDE && request.has_header("accept", "application/json"));
    }

    #[laravel::test(app = application)]
    async fn an_invalid_document_is_refused_and_never_cached(_app: Application) {
        let invalid = |problem: Value| async move {
            let mut document = document();
            document
                .as_object_mut()
                .unwrap()
                .extend(problem.as_object().unwrap().clone());
            let _http = client::fake().with(CLAUDE, document);
            client_metadata(CLAUDE).await.unwrap_err()
        };
        for problem in [
            json!({ "client_id": "https://evil.example/client" }),
            json!({ "client_secret": "shh" }),
            json!({ "token_endpoint_auth_method": "client_secret_basic" }),
            json!({ "token_endpoint_auth_methods_supported": ["none", "client_secret_post"] }),
            json!({ "jwks": { "keys": [] }, "jwks_uri": "https://claude.ai/jwks.json" }),
            json!({ "redirect_uris": "https://claude.ai/callback" }),
        ] {
            assert!(
                matches!(invalid(problem.clone()).await, ClientMetadataError::Invalid(_)),
                "{problem}"
            );
        }

        let _http = client::fake().with(CLAUDE, document());
        assert!(client_metadata(CLAUDE).await.is_ok());
    }

    #[laravel::test(app = application)]
    async fn a_document_must_be_a_small_200(_app: Application) {
        let _http = client::fake().with(CLAUDE, 302);
        assert!(matches!(
            client_metadata(CLAUDE).await,
            Err(ClientMetadataError::Invalid(_))
        ));
        drop(_http);

        let _http = client::fake().with(CLAUDE, 503);
        assert!(matches!(
            client_metadata(CLAUDE).await,
            Err(ClientMetadataError::Unavailable(_))
        ));
        drop(_http);

        let _http = client::fake().with(CLAUDE, client::failed_connection());
        assert!(matches!(
            client_metadata(CLAUDE).await,
            Err(ClientMetadataError::Unavailable(_))
        ));
        drop(_http);

        let mut large = document();
        large["client_name"] = Value::String("C".repeat(MAX_DOCUMENT_BYTES));
        let _http = client::fake().with(CLAUDE, large);
        assert!(matches!(
            client_metadata(CLAUDE).await,
            Err(ClientMetadataError::Invalid(_))
        ));
    }

    #[laravel::test(app = application)]
    async fn a_special_use_address_is_never_fetched(_app: Application) {
        let http = client::fake();
        for url in [
            "https://127.0.0.1/client",
            "https://[::1]/client",
            "https://169.254.169.254/latest/meta-data",
            "https://10.0.0.8/client",
        ] {
            assert!(
                matches!(
                    fetch::<Value>(url, MAX_DOCUMENT_BYTES).await,
                    Err(FetchError::Refused(_))
                ),
                "{url}"
            );
        }
        assert!(matches!(
            fetch::<Value>("http://example.com/client", MAX_DOCUMENT_BYTES).await,
            Err(FetchError::Refused(_))
        ));
        http.assert_nothing_sent();
    }

    #[laravel::test]
    async fn the_resolver_refuses_a_host_with_a_special_use_address() {
        let refused = PublicResolver.resolve("localhost".parse().unwrap()).await;
        let error = refused.err().expect("localhost resolves to a loopback address");
        assert!(error.is::<SpecialUseAddress>());
    }
}
