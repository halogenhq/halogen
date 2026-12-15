use laravel::cache;
use laravel::console::{Console, command};

use crate::http::middleware::KEY;

/// Bring the application's panels out of the maintenance mode that `halogen:down` started.
#[command("halogen:up")]
pub(super) async fn up(console: &mut Console) -> laravel::Result<u8> {
    if cache::forget(KEY).await? {
        console.success("The panels are live.");
    } else {
        console.info("The panels weren't in maintenance mode.");
    }
    Ok(0)
}
