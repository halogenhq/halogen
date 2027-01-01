//! Calls an address that a user typed, such as a webhook's, at public addresses alone. A host that the
//! application allows may be private and use `http`:
//!
//! ```ignore
//! use halogen::public_network;
//!
//! public_network::check(&url, &allowed_hosts)?;
//! laravel::http::client::post(&url)
//!     .configure_transport(public_network::transport(&allowed_hosts))
//!     .json(&body)
//!     .await?;
//! ```
//!
//! Check the address as the user saves it, and before each request too: the transport looks up a host's
//! name, and an IP address in the URL is never looked up.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};
use laravel::http::client::reqwest::{ClientBuilder, Url, redirect};

/// Why an address is refused. A request that the [`transport`] refuses fails with it among the error's
/// sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddressError {
    /// It isn't a URL with a host.
    NotUrl,
    /// It is a URL of another scheme than `https`.
    NotHttps,
    /// It holds a user name or a password.
    UserInfo,
    /// The host is a private, local or reserved address, resolves to one, or is written as a number.
    NotPublic,
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotUrl => "the address isn't a URL with a host",
            Self::NotHttps => "the address isn't an HTTPS URL",
            Self::UserInfo => "the address holds a user name or a password",
            Self::NotPublic => "the address isn't a public one",
        })
    }
}

impl std::error::Error for AddressError {}

/// Checks the address as it is typed, without a lookup of its host, which the [`transport`] does as it
/// connects.
///
/// # Errors
///
/// Answers what is wrong with the address.
pub fn check(url: &str, allowed_hosts: &[String]) -> Result<(), AddressError> {
    let parsed = Url::parse(url).map_err(|_| AddressError::NotUrl)?;
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or(AddressError::NotUrl)?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let allowed = is_allowed(host, allowed_hosts);
    if parsed.scheme() != "https" && !(parsed.scheme() == "http" && allowed) {
        return Err(AddressError::NotHttps);
    }
    // The URL's own rules read a number such as `2130706433` as an IPv4 address.
    let is_private = |ip: IpAddr| is_special_use(ip) || (ip.is_ipv4() && !url.contains(host));
    if !allowed && host.parse().is_ok_and(is_private) {
        return Err(AddressError::NotPublic);
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AddressError::UserInfo);
    }
    Ok(())
}

/// What `configure_transport` of Laravel's HTTP client takes, on one request or on a client that keeps
/// its connections. A name that resolves to a private address is refused, and the connection goes to
/// the address that was checked. It follows no redirect and uses no proxy.
pub fn transport(allowed_hosts: &[String]) -> impl Fn(ClientBuilder) -> ClientBuilder + Send + Sync + 'static + use<> {
    let allowed_hosts: Arc<[String]> = allowed_hosts.into();
    move |transport| {
        transport
            .redirect(redirect::Policy::none())
            .no_proxy()
            .https_only(allowed_hosts.is_empty())
            .dns_resolver(PublicResolver(Arc::clone(&allowed_hosts)))
    }
}

fn is_allowed(host: &str, allowed_hosts: &[String]) -> bool {
    allowed_hosts.iter().any(|allowed| allowed.eq_ignore_ascii_case(host))
}

// A host is refused when any of its addresses is special-use, so that an answer that mixes a public and a private one
// can't reach the private one.
struct PublicResolver(Arc<[String]>);

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        let allowed = is_allowed(&host, &self.0);
        Box::pin(async move {
            let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            if !allowed && (addresses.is_empty() || addresses.iter().any(|address| is_special_use(address.ip()))) {
                return Err(Box::new(AddressError::NotPublic) as Box<dyn std::error::Error + Send + Sync>);
            }
            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

// RFC 6890's, and the IPv6 ranges that embed an IPv4 address or translate to one.
fn is_special_use(ip: IpAddr) -> bool {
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
    use laravel::http::client::Client;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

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
    fn an_address_that_a_user_typed_is_checked() {
        let allowed = ["erp.internal", "10.0.0.5", "erp_api"].map(str::to_owned);
        for (url, checked) in [
            ("https://shop.example/hooks", Ok(())),
            ("https://1.1.1.1:8443/hooks", Ok(())),
            ("http://ERP.internal:8080/hooks", Ok(())),
            ("http://10.0.0.5/hooks", Ok(())),
            ("http://erp_api/hooks", Ok(())),
            ("https://münchen.example/hooks", Ok(())),
            ("https://shop.example./hooks", Ok(())),
            ("shop.example", Err(AddressError::NotUrl)),
            ("http://shop.example/hooks", Err(AddressError::NotHttps)),
            ("ftp://erp.internal/hooks", Err(AddressError::NotHttps)),
            ("https://user@shop.example/hooks", Err(AddressError::UserInfo)),
            ("https://10.0.0.6/hooks", Err(AddressError::NotPublic)),
            ("https://[::1]/hooks", Err(AddressError::NotPublic)),
            ("https://2130706433/hooks", Err(AddressError::NotPublic)),
            ("https://0x7f.1/hooks", Err(AddressError::NotPublic)),
        ] {
            assert_eq!(check(url, &allowed), checked, "{url}");
        }
    }

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_request_reaches_a_private_host_only_when_it_is_allowed(_app: Application) {
        let server = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let url = format!("http://localhost:{}", server.local_addr().unwrap().port());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = server.accept().await {
                let _ = socket.read(&mut [0; 1024]).await;
                let answer =
                    b"HTTP/1.1 302 Found\r\nlocation: /elsewhere\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
                let _ = socket.write_all(answer).await;
            }
        });
        let client = |allowed: &str| Client::new().configure_transport(transport(&[allowed.to_owned()]));

        let error = client("erp.internal").get(&url).await.unwrap_err();
        let mut sources = std::iter::successors(Some(&error as &(dyn std::error::Error + 'static)), |error| {
            error.source()
        });
        assert!(sources.any(|error| error.downcast_ref() == Some(&AddressError::NotPublic)));
        assert_eq!(client("localhost").get(&url).await.unwrap().status(), 302);
    }
}
