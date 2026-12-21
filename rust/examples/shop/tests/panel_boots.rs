//#region getting-started/tutorial-ship/tests-1
//! The panel's resources, pages and widgets fit together, as its boot checks with the
//! application's configuration: their slugs, their labels, the resources of their
//! relationships' models and what each resource's builders found wrong.

//#region getting-started/how-it-works/type-safety-8
//#region reference/boot-errors/2
//#region test-and-deploy/set-up-tests/smoke-tests-3
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
//#endregion getting-started/how-it-works/type-safety-8
//#endregion reference/boot-errors/2
//#endregion test-and-deploy/set-up-tests/smoke-tests-3
//#endregion getting-started/tutorial-ship/tests-1
