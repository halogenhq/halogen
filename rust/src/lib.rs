//! The Backup plugin of Halogen panels, over [`spatie-laravel-backup`](spatie_backup): a card for
//! each destination that says what is wrong with it, the archives on all of them, and a button that
//! makes a backup on the queue and follows it to its end.
//!
//! The application's user says who sees the backups, who makes them and deletes an archive, and
//! who downloads one, through [`BackupUser`]:
//!
//! ```ignore
//! use halogen_backup::{Backup, BackupUser};
//!
//! impl BackupUser for User {
//!     fn can_view_backups(&self) -> bool {
//!         self.is_staff
//!     }
//!
//!     fn can_manage_backups(&self) -> bool {
//!         self.is_staff
//!     }
//!
//!     fn can_download_backups(&self) -> bool {
//!         self.is_owner
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin::<Backup>()
//! ```
//!
//! The plugin brings the crate's service provider, with its commands and its settings, so the
//! application doesn't list it. The panel and its workers share the default cache store, which keeps
//! the run and its lock.

mod archives;
mod backups;
mod destinations;
mod placement;
mod policy;
mod runs;
mod text;
mod widgets;

use halogen::cluster::ClusterInfo;
use halogen::i18n::Label;
use halogen::{Cluster, Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};
pub use spatie_backup;

pub use self::archives::{Archive, Archives};
pub use self::backups::{BackUpNow, BackupResource, DownloadArchive};
pub use self::placement::Placement;
pub use self::policy::{BackupPolicy, BackupUser};
pub use self::runs::{MakeBackup, Run, RunState};
pub(crate) use self::text::BackupText;
pub use self::widgets::{DestinationCards, LastRun};

/// The application's backups on a page of the panel.
#[derive(Clone, Default)]
pub struct Backup {
    cluster: Option<ClusterInfo>,
    navigation_group: Option<Label>,
    queue: Option<String>,
}

impl Backup {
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

    /// Makes the backups on `queue`, where a long one holds up no other job.
    pub fn queue(mut self, queue: impl Into<String>) -> Self {
        self.queue = Some(queue.into());
        self
    }

    fn placement(&self) -> Placement {
        Placement {
            cluster: self.cluster,
            group: self.cluster.is_none().then(|| self.navigation_group.clone()).flatten(),
        }
    }
}

impl<U: BackupUser, P: PanelId> Plugin<U, P> for Backup {
    const ID: &'static str = "backup";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Spatie(spatie_backup::service_provider()));
        providers.add(BackupServiceProvider {
            queue: self.queue.clone(),
        });
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel
            .catalog::<BackupText>()
            .configured_resource(BackupResource::<U>::with_configuration(self.placement()))
    }
}

pub(crate) struct Queue(pub(crate) Option<String>);

struct BackupServiceProvider {
    queue: Option<String>,
}

impl ServiceProvider for BackupServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(Archives);
        app.instance(Queue(self.queue.clone()));
        let events = app.events();
        events.listen(runs::on_success);
        events.listen(runs::on_failure);
        events.listen(runs::on_cleanup);
        events.listen(runs::on_healthy);
        events.listen(runs::on_unhealthy);
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once, until
// spatie/laravel-package-tools-rust#18.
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

impl BackupUser for CheckUser {
    fn can_view_backups(&self) -> bool {
        true
    }

    fn can_manage_backups(&self) -> bool {
        true
    }

    fn can_download_backups(&self) -> bool {
        true
    }
}
