//! The Health plugin of Halogen panels: the application's health checks, which
//! [`spatie-laravel-health`](spatie_health) runs, on a page of the panel. The page shows each check's
//! last result and the runs before it, runs the checks again, and carries the number of failing
//! checks in the sidebar. The home dashboard gets a summary that leads there.
//!
//! The application's user says who sees the checks and who runs them, through [`HealthUser`], and the
//! panel takes the checks:
//!
//! ```ignore
//! use halogen_health::Health;
//! use halogen_health::spatie_health::Check;
//! use halogen_health::spatie_health::checks::{DebugModeCheck, UsedDiskSpaceCheck};
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(Health::new(|health| {
//!     health.checks([DebugModeCheck::new().registered(), UsedDiskSpaceCheck::new().registered()])?;
//!     Ok(())
//! }))
//! ```
//!
//! The plugin brings the crate's service provider, with its commands, its settings and its history
//! table, so the application doesn't list it.

mod page;
mod policy;
mod runs;
mod widgets;

use std::sync::Arc;

use halogen::cluster::ClusterInfo;
use halogen::i18n::Label;
use halogen::testing::FixtureUser;
use halogen::{Cluster, Panel, PanelId, Plugin};
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
pub use spatie_health;
use spatie_health::integration::{HealthFactory, service_provider};

pub use self::page::{HealthPage, RunHealthChecks};
pub use self::policy::{HealthPolicy, HealthUser};
pub use self::runs::{HealthRun, HealthRuns, RunStatus};
pub use self::widgets::{HealthChecks, HealthSummary};

type Configure = Arc<dyn Fn(&mut spatie_health::Health) -> spatie_health::Result<()> + Send + Sync>;

/// The application's health checks on a page of the panel, with a summary on its home dashboard.
/// [`new`](Self::new) takes the checks, and the default value registers none.
#[derive(Clone, Default)]
pub struct Health {
    configure: Option<Configure>,
    cluster: Option<ClusterInfo>,
    navigation_group: Option<Label>,
}

impl Health {
    /// The plugin with the checks that `configure` registers on `spatie_health`'s runner, which has the
    /// stores and the notification channels of the application's
    /// [`HealthConfig`](spatie_health::config::HealthConfig). It runs each time the runner is built.
    pub fn new(
        configure: impl Fn(&mut spatie_health::Health) -> spatie_health::Result<()> + Send + Sync + 'static,
    ) -> Self {
        Self {
            configure: Some(Arc::new(configure)),
            ..Self::default()
        }
    }

    /// Files the page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.cluster = Some(ClusterInfo::of::<C>());
        self
    }

    /// Files the page under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.navigation_group = Some(group.into());
        self
    }

    fn factory(&self) -> HealthFactory {
        let configure = self.configure.clone();
        HealthFactory(Arc::new(move || {
            let mut health = spatie_health::Health::configured()?;
            if let Some(configure) = &configure {
                configure(&mut health)?;
            }
            Ok(health)
        }))
    }
}

impl<U: HealthUser, P: PanelId> Plugin<U, P> for Health {
    const ID: &'static str = "health";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Spatie(service_provider(self.factory())));
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let (cluster, group) = (self.cluster, self.navigation_group.clone());
        panel
            .page_with::<HealthPage<U>>(move |page| match (cluster, group) {
                (Some(cluster), _) => page.cluster(cluster),
                (None, Some(group)) => page.navigation_group(group),
                (None, None) => page,
            })
            .widget_with::<HealthSummary<U, P>>(|widget| widget.visible_for(HealthPolicy::view::<U>))
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once.
struct Spatie<P>(P);

impl<P: ServiceProvider> ServiceProvider for Spatie<P> {
    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        self.0.register(app);
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        self.0.boot(app)
    }
}

/// The plugin directory's check signs in Halogen's fixture user, and so do the crate's own tests.
impl HealthUser for FixtureUser {
    fn can_view_health(&self) -> bool {
        true
    }
}
