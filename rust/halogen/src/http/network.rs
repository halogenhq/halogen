// laravel-rust 0.4 has neither `Request::ip_network` nor a `Throttle` that counts a guest by it.

use std::net::{IpAddr, Ipv6Addr};

use laravel::http::middleware::Throttle;
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

pub(crate) fn ip_network(request: &Request) -> String {
    network(request.ip())
}

fn network(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("{}/64", Ipv6Addr::from_bits(address.to_bits() & !u128::from(u64::MAX))),
    }
}

pub(crate) struct ThrottleByNetwork(Throttle);

impl ThrottleByNetwork {
    pub(crate) fn per_minute(max: u32, bucket: &str) -> Self {
        Self(Throttle::per_minute(max).bucket(bucket))
    }
}

impl Middleware for ThrottleByNetwork {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.authenticated().await? {
            return self.0.handle(request, next).await;
        }
        let throttle = self.0.clone().by(format!("ip:{}", ip_network(&request)));
        throttle.handle(request, next).await
    }
}

#[cfg(test)]
mod tests {
    use super::network;

    #[test]
    fn an_ipv6_address_counts_in_its_slash_64_and_an_ipv4_address_alone() {
        for (ip, counted) in [
            ("203.0.113.7", "203.0.113.7"),
            ("2001:db8:1:2:3:4:5:6", "2001:db8:1:2::/64"),
            ("2001:DB8:1:2::1", "2001:db8:1:2::/64"),
            ("2001:db8:1:3::1", "2001:db8:1:3::/64"),
            ("::1", "::/64"),
            ("::ffff:203.0.113.7", "203.0.113.7"),
        ] {
            assert_eq!(network(ip.parse().unwrap()), counted, "{ip}");
        }
    }
}
