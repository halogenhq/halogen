//#region tutorial/tests/1
//! The panel's resources, pages and widgets fit together, as its boot checks with the
//! application's configuration: their slugs, their labels, the resources of their
//! relationships' models and what each resource's builders found wrong.

//#region concepts/type-safety/8
//#region panels/colors/8
//#region reference/boot-errors/2
//#region testing/smoke-tests/3
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
//#endregion concepts/type-safety/8
//#endregion panels/colors/8
//#endregion reference/boot-errors/2
//#endregion testing/smoke-tests/3
//#endregion tutorial/tests/1
