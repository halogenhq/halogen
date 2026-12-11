use laravel::cache;
use laravel::console::{Console, command};

use crate::http::middleware::KEY;

/// Bring the application's panels out of the maintenance mode that `halogen:down` started.
#[command("halogen:up")]
pub(super) async fn up(console: &mut Console) -> laravel::Result<u8> {
    match cache::forget(KEY).await? {
        true => console.success("The panels are live."),
        false => console.info("The panels weren't in maintenance mode."),
    }
    Ok(0)
}
