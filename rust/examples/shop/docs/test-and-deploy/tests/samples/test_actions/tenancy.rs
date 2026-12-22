//! Samples for docs/testing/actions-and-accounts.md.

mod check_reads_writes_across {
    //#region test-and-deploy/test-actions/tenancy-1
    use app::admin::resources::OrderResource;
    use app::models::{Order, User};
    use halogen::tenancy::Tenant;
    use halogen::testing::assert_tenant_isolation;
    use laravel::Application;

    pub async fn assert_orders_stay_in_their_store<T: Tenant>(
        app: &Application,
        user: &User,
        own: &T,
        foreign_order: &Order,
    ) -> laravel::Result<()> {
        assert_tenant_isolation::<OrderResource, T>(app, user, own, foreign_order).await
    }
    //#endregion test-and-deploy/test-actions/tenancy-1
}
