use halogen::PanelUser;
use laravel::auth::Access;

/// What the plugin asks of the application's user, as `impl HealthUser for User`.
pub trait HealthUser: PanelUser {
    /// Whether the user sees the checks' results, which name the application's services and may quote
    /// their errors.
    fn can_view_health(&self) -> bool;

    /// Whether the user runs the checks, which sends their notifications as a scheduled run does.
    /// Whoever sees the results does by default.
    fn can_run_health_checks(&self) -> bool {
        self.can_view_health()
    }
}

/// Who opens the Health page and who runs the checks, as [`HealthUser`] answers.
pub struct HealthPolicy;

impl HealthPolicy {
    pub fn view<U: HealthUser>(user: &U) -> Access {
        if user.can_view_health() {
            Access::allow()
        } else {
            Access::deny("You can't see the application's health.")
        }
    }

    pub fn run<U: HealthUser>(user: &U) -> Access {
        if user.can_run_health_checks() {
            Access::allow()
        } else {
            Access::deny("You can't run the health checks.")
        }
    }
}
