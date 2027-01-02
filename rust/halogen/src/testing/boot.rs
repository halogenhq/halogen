use laravel::context::Context;

use crate::plugin::PluginProviders;
use crate::{Panel, PanelId, PanelUser};

/// Asserts that `panel` boots, with the checks that its boot runs: its resources' and pages' slugs,
/// their labels, the related models of their relationships, which need resources of their own, what
/// each resource's `new` found wrong, such as a form field it can't save, the components that its
/// asset modules list, and its plugins. In a `#[laravel::test]`, it reads the application's
/// configuration as the boot does: a plugin's section that isn't set fails, a plugin whose service
/// provider the panel doesn't add, and the files of the panel's asset modules and theme that the
/// public directory doesn't have. Outside an
/// application, the plugins register with their default sections. `halogen:install` writes a test
/// that runs it on the application's panel:
///
/// ```ignore
/// #[laravel::test]
/// async fn panel_boots(_app: Application) {
///     halogen::testing::assert_panel_boots(&app::admin::panel());
/// }
/// ```
///
/// # Panics
///
/// With the report of every problem, as the boot fails with.
#[track_caller]
pub fn assert_panel_boots<U: PanelUser, P: PanelId>(panel: &Panel<U, P>) {
    let checked = match Context::current() {
        Some(_) => {
            let config = laravel::config();
            panel
                .with_plugins(Some(&config))
                .check_with_plugins(&config, &PluginProviders::of(panel), None)
        }
        None => panel.with_plugins(None).check(),
    };
    if let Err(error) = checked {
        panic!("{error}");
    }
}
