//! The magazine's side of the Feature flags plugin (`halogen-feature-flags`): what the editor-in-chief opens to the
//! writers one at a time.

use halogen_feature_flags::{FeatureFlags, FeatureFlagsUser};
use laravel::feature::flag;

use crate::admin::navigation::OperationsCluster;
use crate::models::User;

/// Who may make a link that shows a draft to anyone. The editors may, and the writers once the editor-in-chief trusts
/// them with it.
#[flag]
pub fn shared_previews(user: &User) -> bool {
    user.role.can_edit()
}

/// The flags in the Operations cluster, each turned on or off for a colleague by their email.
pub fn feature_flags() -> FeatureFlags<User> {
    FeatureFlags::default()
        .feature_scope(User::email)
        .cluster::<OperationsCluster>()
}

/// The editors see who has what, and the admins change it.
impl FeatureFlagsUser for User {
    fn can_view_feature_flags(&self) -> bool {
        self.role.can_edit()
    }

    fn can_manage_feature_flags(&self) -> bool {
        self.is_admin()
    }
}
