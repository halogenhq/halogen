//! The panel's resources, pages and widgets fit together, as its boot checks with the application's
//! configuration: their slugs, their labels, the resources of their relationships' models, what each
//! resource's builders found wrong, and the files that the brand names in the public directory.

use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
