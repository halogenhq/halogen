// The table and its queries live in the host, so that `halogen` builds without a database driver.

pub(crate) mod store;

pub use self::store::{NewSavedView, SavedViewChanges};
