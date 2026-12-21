//! Roles and permissions in a Halogen panel, over `spatie-laravel-permission`: a roles page whose form grants the
//! abilities that the panel checks, by their names, and roles given to the users of the application's users
//! resource.
//!
//! The panel adds the plugin, and a panel with tenants takes Spatie's `TeamRole`, whose roles belong to a tenant:
//!
//! ```ignore
//! use halogen_permissions::Permissions;
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(Permissions::new().super_admin("Editor-in-chief"));
//!
//! Panel::new(PortalPolicy::view_portal)
//!     .tenant::<Publication>()
//!     .plugin_with(Permissions::teams());
//! ```
//!
//! A hook of the panel answers each check that the panel names: a user whose roles don't hold it is denied it, and the
//! check's own policy decides the rest, for a super admin too, who holds every ability. So a granted `update` still
//! meets its owner rule, and a policy's state rules hold for a super admin. The plugin reads a user's grants once for
//! each request. It brings Spatie's tables, which `migrate` runs with the application's, and says every word from its
//! catalog, `lang/en.json`.

mod abilities;
mod grants;
mod roles;
mod scope;
mod text;
mod users;

use std::any::TypeId;
use std::marker::PhantomData;

use halogen::i18n::Label;
use halogen::{AnyPanel, Cluster, Panel, PanelColumn, PanelFilter, PanelId, PanelUser, Placement, Plugin};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::model::{Model, model};
pub use spatie_permission;
use spatie_permission::{PermissionConfig, Role, TeamRole};

pub use self::roles::{PanelRole, RolePolicy, RoleRegistration, RoleResource, TeamRoleResource};
pub use self::text::PermissionsText;
pub use self::users::{AssignRoles, AssignRolesInBulk, AssignRolesInput};

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the plugin asks of the panel's users: a model of the application, whose morph alias and key Spatie's
/// assignments name.
pub trait PermissionsUser: PanelUser + Model + Clone {
    /// The key that Spatie's assignments hold, as text.
    fn subject_key(&self) -> String;
}

impl<U> PermissionsUser for U
where
    U: PanelUser + Model + Clone,
    U::Id: ToString,
{
    fn subject_key(&self) -> String {
        self.auth_id().to_string()
    }
}

/// The Permissions plugin: the panel's roles under a guard named for the panel, a hook that answers the panel's checks
/// from them, and roles given to the users. `R` is Spatie's role model: `Role`, or `TeamRole` in a panel with tenants.
pub struct Permissions<R = Role> {
    super_admin: String,
    placement: Placement,
    role: PhantomData<fn() -> R>,
}

impl<R> Default for Permissions<R> {
    fn default() -> Self {
        Self {
            super_admin: "super-admin".to_owned(),
            placement: Placement::default(),
            role: PhantomData,
        }
    }
}

impl Permissions {
    /// The plugin of a panel without tenants, whose roles are Spatie's `Role`s.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Permissions<TeamRole> {
    /// The plugin of a panel with tenants, whose roles are Spatie's `TeamRole`s, each a tenant's or the application's.
    pub fn teams() -> Self {
        Self::default()
    }
}

impl<R> Permissions<R> {
    /// Names the role that holds every ability of the panel, `super-admin` by default, whose holders still meet the
    /// policies. Only its holders give it or change it, nobody renames or deletes it, and its last holder keeps it.
    pub fn super_admin(mut self, name: impl Into<String>) -> Self {
        self.super_admin = name.into();
        self
    }

    /// Files the roles page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the roles page under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }

    pub(crate) fn super_admin_name(&self) -> &str {
        &self.super_admin
    }
}

impl<U, P, R> Plugin<U, P> for Permissions<R>
where
    U: PermissionsUser,
    U::Id: ToString,
    P: PanelId,
    R: PanelRole,
{
    const ID: &'static str = "permissions";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Spatie(spatie_permission::service_provider::<U, R>()));
        providers.add(PermissionsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let registration = RoleRegistration::new(P::ID, self.placement.clone());
        R::register(panel.catalog::<PermissionsText>(), registration)
            .authorize_with(grants::granted::<U, R>)
            .resources_with(|resource, additions| {
                if resource.model() != TypeId::of::<U>() || resource.parent_model().is_some() {
                    return additions;
                }
                additions
                    .add_record_action::<AssignRoles<R>>()
                    .add_bulk_action::<AssignRolesInBulk<R>>()
                    .add_column(
                        PanelColumn::new("roles", users::roles_of::<U, R>).label(PermissionsText::UsersRolesColumn),
                    )
                    .add_filter(
                        PanelFilter::new("roles", users::holders::<U, R>(P::ID))
                            .label(PermissionsText::UsersRolesFilter)
                            .multiple()
                            .search_results_with(roles::matching::<U, R>)
                            .option_labels_with(roles::labelled::<U, R>),
                    )
            })
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        let config = laravel::config().section::<PermissionConfig>().clone();
        if config.enable_wildcard_permission {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` grants the abilities that it checks by their names, which hold `::` and may hold a dot, \
                 a comma or a star, so Spatie's wildcards stay off: unset PERMISSION_WILDCARD",
                panel.id()
            )));
        }
        if panel.has_tenancy() != R::TEAM.is_some() {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` takes `Permissions::teams()` when it has tenants, and `Permissions::new()` when it has \
                 none",
                panel.id()
            )));
        }
        match (panel.has_tenancy(), config.teams) {
            (true, false) => Err(laravel::Error::msg(format!(
                "the panel `{}` has tenants, whose roles are Spatie's teams: set PERMISSION_TEAMS=true",
                panel.id()
            ))),
            (false, true) => Err(laravel::Error::msg(format!(
                "the panel `{}` has no tenants, and Spatie's teams give a role to a user only under a team: give the \
                 panel tenants, or unset PERMISSION_TEAMS",
                panel.id()
            ))),
            _ => Ok(()),
        }
    }
}

/// What the plugin registers in the application beyond its panels: Spatie's tables' migration.
pub struct PermissionsServiceProvider;

impl ServiceProvider for PermissionsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once
// (spatie/laravel-package-tools-rust#17).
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

/// The user whom the plugin directory's check signs in: its `Default`, who holds no role.
#[model(table = "users")]
#[derive(Default)]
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
