use std::fmt::Display;
use std::future::Future;

use halogen::Input;

use crate::stored::{self, Scope};

/// A group of settings: a struct of the application's, which a schema page edits through
/// [`Store`](crate::Store) and its own code reads with [`load`](Self::load).
///
/// ```ignore
/// use halogen::form::Secret;
///
/// #[derive(Default, Input, Serialize, Deserialize)]
/// pub struct PaymentSettings {
///     pub provider: String,
///     pub api_key: Secret,
/// }
///
/// impl halogen_settings::Settings for PaymentSettings {
///     const GROUP: &'static str = "payments";
/// }
/// ```
///
/// The group is one row of the `halogen_settings` table, whose values are the struct's JSON. A field that
/// the row doesn't hold takes its value from the struct's `Default`, so a field that a release adds needs
/// no migration, and a value that the struct no longer declares stays in the row. A
/// [`Secret`](halogen::form::Secret) is stored encrypted with the application's key.
///
/// A request reads a group from the application's cache, through the framework's memo store, and the
/// database only when the cache lacks it.
pub trait Settings: Input + Default + Sync {
    /// The group's name, which its row keeps, such as `payments`.
    const GROUP: &'static str;

    /// The application's group.
    fn load() -> impl Future<Output = laravel::Result<Self>> + Send {
        stored::load(Self::GROUP, Scope::application())
    }

    /// The group of the tenant whose key is `tenant`, such as a publication's ID.
    fn load_tenant(tenant: impl Display) -> impl Future<Output = laravel::Result<Self>> + Send {
        stored::load(Self::GROUP, Scope::tenant(tenant))
    }

    /// Saves the application's group.
    fn save(&self) -> impl Future<Output = laravel::Result<()>> + Send {
        stored::save(Self::GROUP, Scope::application(), self)
    }

    /// Saves the group of the tenant whose key is `tenant`.
    fn save_tenant(&self, tenant: impl Display) -> impl Future<Output = laravel::Result<()>> + Send {
        stored::save(Self::GROUP, Scope::tenant(tenant), self)
    }
}
