//! The test samples of docs/rust/getting-started/quickstart.md.

mod request_checks_schema_snapshots {
    //#region getting-started/quickstart/7
    //! `ProductResource` lists, creates, edits and deletes products, and keeps what a
    //! user sees of its form and table in `tests/snapshots/products.user.json`.

    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use halogen::testing::{assert_resource_smoke, assert_schema_snapshot};
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn products_pass_the_smoke_test(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        // The users whom the policy denies, such as `[&viewer]`, once it denies anyone.
        assert_resource_smoke::<ProductResource>(&app, &user, [], async || {
            Product::factory().create().await
        })
        .await
    }

    #[laravel::test]
    async fn products_keep_their_schema(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        assert_schema_snapshot::<ProductResource>(&user, "user").await
    }
    //#endregion getting-started/quickstart/7
}
