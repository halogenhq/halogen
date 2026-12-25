use halogen::PanelUser;
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::lang;
use serde::{Deserialize, Serialize};

/// What the plugin asks of the application's user, as `impl HealthUser for User`.
///
/// The checks are the whole application's, whatever the panel's tenant, so answer for the application's
/// own staff, never for a tenant's admin.
pub trait HealthUser: PanelUser {
    /// Whether the user sees the checks' results, which name the application's services and may quote
    /// their errors.
    fn can_view_health(&self) -> bool;

    /// Whether the user runs the checks, which calls every check and sends their notifications as a
    /// scheduled run does.
    fn can_run_health_checks(&self) -> bool;
}

/// Who opens the Health page and who runs the checks, as [`HealthUser`] answers.
pub struct HealthPolicy;

impl HealthPolicy {
    pub fn view<U: HealthUser>(user: &U) -> Access {
        if user.can_view_health() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't see the application's health."))
        }
    }

    pub fn run<U: HealthUser>(user: &U) -> Access {
        if user.can_run_health_checks() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't run the health checks."))
        }
    }
}

/// The user whom the plugin directory's check signs in: its `Default`, who sees the results and runs the
/// checks.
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

impl HealthUser for CheckUser {
    fn can_view_health(&self) -> bool {
        true
    }

    fn can_run_health_checks(&self) -> bool {
        true
    }
}
