use laravel::auth::Authenticatable;
use serde::Serialize;

use crate::Panel;

/// Asserts that `panel` boots, with the checks that its boot runs: its resources' and pages' slugs,
/// their labels, the related models of their relationships, which need resources of their own, what
/// each resource's `new` found wrong, such as a form field it can't save, and its plugins, which
/// register with their default config sections. `halogen:install` writes a test that runs it on the
/// application's panel:
///
/// ```ignore
/// #[test]
/// fn panel_boots() {
///     halogen::testing::assert_panel_boots(&app::admin::panel());
/// }
/// ```
///
/// # Panics
///
/// With the report of every problem, as the boot fails with.
#[track_caller]
pub fn assert_panel_boots<U: Authenticatable + Serialize>(panel: &Panel<U>) {
    if let Err(error) = panel.with_plugins(None).check() {
        panic!("{error}");
    }
}
