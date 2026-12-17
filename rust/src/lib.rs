//! Typed groups of settings for Halogen panels, in one table, behind the application's cache, with their
//! secrets encrypted.
//!
//! A group is a struct of the application's that implements [`Settings`]. A schema page edits it through
//! [`Store`], and the application's code reads it with [`Settings::load`]:
//!
//! ```ignore
//! use halogen::form::{Form, Secret, TextInput};
//! use halogen_settings::{Settings, SettingsPlugin, Store};
//!
//! #[derive(Default, Input, Serialize, Deserialize)]
//! pub struct PaymentSettings {
//!     pub provider: String,
//!     pub api_key: Secret,
//! }
//!
//! impl Settings for PaymentSettings {
//!     const GROUP: &'static str = "payments";
//! }
//!
//! #[halogen::page(policy = SettingsPolicy::view, store = Store<PaymentSettings>)]
//! impl halogen::Page for PaymentsPage {
//!     fn components(form: Form<PaymentSettings>) -> Form<PaymentSettings> {
//!         form.components((TextInput::new(PaymentSettings::provider), TextInput::new(PaymentSettings::api_key)))
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin::<SettingsPlugin>().page::<PaymentsPage>()
//! ```
//!
//! The plugin brings the table's migration, which `migrate` runs with the application's.

mod settings;
mod store;
mod stored;

use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};

pub use self::settings::Settings;
pub use self::store::{Store, TenantStore};

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the Settings plugin registers in the application, the `halogen_settings` table's migration, which
/// the panel that adds the plugin brings.
pub struct SettingsServiceProvider;

impl ServiceProvider for SettingsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

/// The Settings plugin, which brings the table of the groups. A panel's schema pages name their groups'
/// [`Store`].
#[derive(Default)]
pub struct SettingsPlugin;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for SettingsPlugin {
    const ID: &'static str = "settings";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(SettingsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel
    }
}
