use laravel::http::{Middleware, Next};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::macro_support::boxed;

// The limits per user narrow it once the credential is read (D49).
const PER_NETWORK: Limit = Limit::per_minute(600);

/// The calls that one network sends to a server of programs before anyone reads its token: the larger of
/// [`PER_NETWORK`] and the panel's `rate_limit`. A `Limit` keeps its number to itself, so both count a call, which needs
/// room in one of them.
#[derive(Debug, Clone)]
pub(crate) struct ThrottleNetwork {
    server: &'static str,
    panel: String,
    limit: Limit,
}

impl ThrottleNetwork {
    pub(crate) fn new(server: &'static str, panel: &str, limit: Limit) -> Self {
        Self {
            server,
            panel: panel.to_owned(),
            limit,
        }
    }
}

impl Middleware for ThrottleNetwork {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        boxed(move || async move {
            let network = request.ip_network();
            let key = format!("{}|{}|network|{network}", self.server, self.panel);
            let own = rate_limit::attempt(&key, self.limit).await?;
            let shared = rate_limit::attempt(&format!("{}|network|{network}", self.server), PER_NETWORK).await?;
            if own.is_err() && shared.is_ok() {
                // Counted all the same, or the two would add up.
                rate_limit::hit(&key, self.limit).await?;
            }
            let quota = match (own, shared) {
                (Ok(own), Ok(shared)) if own.remaining() > shared.remaining() => own,
                (_, Ok(shared)) => shared,
                (Ok(own), Err(_)) => own,
                (Err(own), Err(shared)) if own.retry_after() < shared.retry_after() => return Err(own.into()),
                (Err(_), Err(shared)) => return Err(shared.into()),
            };

            let mut response = next.run(request).await;
            let headers = response.headers_mut();
            headers.entry("x-ratelimit-limit").or_insert(quota.limit().into());
            headers
                .entry("x-ratelimit-remaining")
                .or_insert(quota.remaining().into());
            Ok(response)
        })
    }
}
