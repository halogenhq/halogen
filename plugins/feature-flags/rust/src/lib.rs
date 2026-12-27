//! The Feature flags plugin of Halogen panels: whom each flag that the application defines with Laravel's `feature`
//! module is on for, and who turns it on and off.
//!
//! The application's user says who sees the flags and who changes them, through [`FeatureFlagsUser`], and the panel
//! adds the plugin with the model that the flags are for:
//!
//! ```ignore
//! use halogen_feature_flags::{FeatureFlags, FeatureFlagsUser};
//!
//! impl FeatureFlagsUser for User {
//!     fn can_view_feature_flags(&self) -> bool {
//!         self.is_staff
//!     }
//!
//!     fn can_manage_feature_flags(&self) -> bool {
//!         self.is_admin
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(FeatureFlags::default().feature_scope(User::email))
//! ```
//!
//! It reads the framework's own table, changes values through the framework's own calls, and never checks a flag, which
//! would store a value.

mod actions;
mod flags;
mod policy;
mod scopes;
mod state;
mod store;
mod values;

use std::sync::Arc;

use halogen::i18n::Label;
use halogen::{AnyPanel, Cluster, Panel, PanelId, Placement, Plugin, Searchable};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::feature::HasFeatures;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::model::{Column, Model};
use serde::{Deserialize, Serialize};

pub use self::actions::{
    Forget, ForgetStored, ForgetValue, PickedInput, TurnOff, TurnOffFor, TurnOffStored, TurnOn, TurnOnFor,
    TurnOnStored, TurnValueOff, TurnValueOn,
};
pub use self::flags::{Flag, FlagResource, Flags};
pub use self::policy::{FeatureFlagsPolicy, FeatureFlagsUser};
use self::scopes::{Scope, ScopeOf, resource_of};
pub use self::state::State;
pub use self::values::{StoredValue, StoredValueResource, StoredValues, ValuesOfFlag};

/// The application's feature flags in the panel of the users `U`, under the sidebar group Operations. It changes the
/// flags of the whole application alone until [`feature_scope`](Self::feature_scope) names a model.
pub struct FeatureFlags<U> {
    placement: Placement,
    scopes: Vec<Arc<dyn Scope<U>>>,
}

impl<U> Default for FeatureFlags<U> {
    fn default() -> Self {
        Self {
            placement: Placement::default().navigation_group("Operations"),
            scopes: Vec::new(),
        }
    }
}

impl<U: FeatureFlagsUser> FeatureFlags<U> {
    /// Turns flags on and off for a record of the model `M`, which the user finds by `column`, such as `User::email`.
    /// Call it once for each model that the application checks flags for. The panel needs a resource of the model.
    pub fn feature_scope<M: Model + HasFeatures, T: Searchable + 'static>(mut self, column: Column<M, T>) -> Self {
        self.scopes.push(Arc::new(ScopeOf::new(column)));
        self
    }

    /// Files the page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the page under the application's sidebar `group` in place of the plugin's.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }
}

impl<U: FeatureFlagsUser, P: PanelId> Plugin<U, P> for FeatureFlags<U> {
    const ID: &'static str = "feature-flags";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(FeatureFlagsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel
            .configured_resource(FlagResource::<U>::with_configuration(self.placement.clone()))
            .resource::<StoredValueResource<U>>()
    }

    // The policy of the model's resource says whom the user may find.
    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        for scope in &self.scopes {
            if resource_of(panel, scope.model()).is_none() {
                return Err(laravel::Error::msg(format!(
                    "its `feature_scope` names `{}`, which no resource of the panel `{}` lists: add one, whose policy \
                     says whom the user may find",
                    scope.name(),
                    panel.id()
                )));
            }
        }
        Ok(())
    }
}

struct FeatureFlagsServiceProvider;

impl ServiceProvider for FeatureFlagsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(Flags);
        app.instance(StoredValues);
        app.translations(laravel::embed!("lang"));
    }
}

/// The user whom the plugin directory's check signs in, who may do everything.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl FeatureFlagsUser for CheckUser {
    fn can_view_feature_flags(&self) -> bool {
        true
    }

    fn can_manage_feature_flags(&self) -> bool {
        true
    }
}
