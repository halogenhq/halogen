use halogen::PanelUser;
use laravel::auth::Access;
use laravel::lang;

/// What the plugin asks of the application's user, as `impl FeatureFlagsUser for User`. The flags serve every tenant of
/// the application, so answer for its own staff, never for a tenant's administrators.
pub trait FeatureFlagsUser: PanelUser {
    /// Whether the user sees the flags and whom each is on for.
    fn can_view_feature_flags(&self) -> bool;

    /// Whether the user turns a flag on and off and forgets its values. One who doesn't see the flags changes none.
    fn can_manage_feature_flags(&self) -> bool;
}

/// Who sees the flags and who changes them, as [`FeatureFlagsUser`] answers.
pub struct FeatureFlagsPolicy;

impl FeatureFlagsPolicy {
    /// Opens the page of the flags.
    pub fn view_any<U: FeatureFlagsUser>(user: &U) -> Access {
        if user.can_view_feature_flags() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't see the application's feature flags."))
        }
    }

    /// Opens the page of a flag, with its stored values.
    pub fn view<U: FeatureFlagsUser, R>(user: &U, _record: &R) -> Access {
        Self::view_any(user)
    }

    /// A flag comes from the application's code, and a value from a check of it.
    pub fn create<U: FeatureFlagsUser>(_user: &U) -> bool {
        false
    }

    /// The actions change a flag, not a form.
    pub fn update<U: FeatureFlagsUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// A flag goes with the application's code.
    pub fn delete<U: FeatureFlagsUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// Turns a flag on and off, and forgets its values.
    pub fn manage<U: FeatureFlagsUser>(user: &U) -> Access {
        if !user.can_view_feature_flags() {
            Self::view_any(user)
        } else if user.can_manage_feature_flags() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't change the application's feature flags."))
        }
    }
}
