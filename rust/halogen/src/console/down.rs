use laravel::cache;
use laravel::config::cache::StoreConfig;
use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::http::middleware::{KEY, Maintenance};

/// Put every panel of the application in maintenance mode: each answers `503 Service Unavailable`
/// with its maintenance page until `halogen:up`, as Laravel's `down` does, and its readiness route
/// fails. The mode is a marker in the default cache store, which the web servers must share with the
/// command.
#[command("halogen:down")]
pub(super) async fn down(
    /// The secret whose URL under a panel's path, such as `/admin/{secret}`, lets the browser that
    /// opens it through for 12 hours: letters, digits, `-` and `_`.
    #[arg(long)]
    secret: Option<String>,
    /// Generates the secret, of 32 letters and digits, and prints its URL, as Laravel's `--with-secret` does.
    #[arg(long, conflicts_with = "secret")]
    with_secret: bool,
    /// The seconds that the `Retry-After` header tells clients to wait.
    #[arg(long)]
    retry: Option<u64>,
    /// The seconds after which a browser reloads the maintenance page, the `Refresh` header.
    #[arg(long)]
    refresh: Option<u64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let config = laravel::config();
    let store = &config.cache.default;
    if let Some(StoreConfig::Memory | StoreConfig::Discard) = config.cache.stores.get(store) {
        console.error(format!(
            "The default cache store, `{store}`, keeps nothing that the web servers read: set `CACHE_STORE` to a \
             store that they share, such as `database` or `redis`."
        ));
        return Ok(1);
    }
    let secret = match with_secret {
        true => Some(laravel::str::random(32)),
        false => secret,
    };
    if let Some(secret) = &secret
        && !is_url_segment(secret)
    {
        console.error("The secret goes in a URL: use letters, digits, `-` and `_` alone.");
        return Ok(1);
    }
    cache::put(KEY, Maintenance::new(secret.as_deref(), retry, refresh), 1.year()).await?;
    console.success("The panels are in maintenance mode.");
    if let Some(secret) = secret {
        console.line(format!(
            "Open `{{panel}}/{secret}`, such as `/admin/{secret}`, to work in a panel until `halogen:up`."
        ));
    }
    Ok(0)
}

fn is_url_segment(secret: &str) -> bool {
    !secret.is_empty()
        && secret
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_one_segment_of_a_url() {
        assert!(is_url_segment("deploy-4f1c_2"));
        assert!(!is_url_segment(""));
        assert!(!is_url_segment("a/b"));
        assert!(!is_url_segment("a b"));
        assert!(!is_url_segment("a?b"));
    }
}
