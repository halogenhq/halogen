// laravel-rust has no `database` channel, so Halogen adds one as a package channel.

mod channel;
pub(crate) mod store;

pub use self::channel::{Database, NotifiableKey};
pub use self::store::DatabaseNotificationPage;
