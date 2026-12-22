//#region getting-started/tutorial-ship/tests-4
//! What each role sees of the orders, kept in `tests/snapshots/orders.<role>.json`: a
//! change to the form, the table or the actions that reaches a role shows in that role's
//! file.

//#region test-and-deploy/test-resources/authorization-2
use app::admin::resources::OrderResource;
use app::models::{Role, User};
use halogen::testing::assert_schema_snapshot;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_orders(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    assert_schema_snapshot::<OrderResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn staff_see_the_orders(_app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    assert_schema_snapshot::<OrderResource>(&staff, Role::Staff).await
}
//#endregion test-and-deploy/test-resources/authorization-2
//#endregion getting-started/tutorial-ship/tests-4
