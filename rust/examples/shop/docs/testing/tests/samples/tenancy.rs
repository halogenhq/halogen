//! The test samples of docs/rust/testing/tenancy.md.

mod check_reads_writes_across {
    //#region testing/tenancy/1
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::tenancy::Tenant;
    use halogen::testing::assert_tenant_isolation;
    use halogen::testing::prelude::*;
    use laravel::Application;

    pub async fn assert_orders_stay_in_their_store<T: Tenant>(
        app: &Application,
        user: &User,
        own: &T,
        foreign_order: &Order,
    ) -> laravel::Result<()> {
        assert_tenant_isolation::<OrderResource, T>(app, user, own, foreign_order).await
    }
    //#endregion testing/tenancy/1
}
