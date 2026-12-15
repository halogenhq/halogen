//! The panel's resources and pages fit together, as its boot checks with the application's
//! configuration: their slugs, their labels, the resources of their relationships' models, what each
//! resource's builders found wrong, the components that the asset modules list, and the plugins'
//! config sections.

use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
