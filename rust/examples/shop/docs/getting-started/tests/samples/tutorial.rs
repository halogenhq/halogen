//! The samples of docs/tutorial/catalog.md.

mod products_resource {
    //#region getting-started/tutorial/quickstart-7
    //! `ProductResource` lists, creates, edits and deletes products.

    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::assert_resource_smoke;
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
    //#endregion getting-started/tutorial/quickstart-7
}

mod database_has_two_team_2 {
    use app::seeders::team;
    //#region getting-started/tutorial/set-up-10
    use laravel::db::seeder;

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;

        Ok(())
    }
    //#endregion getting-started/tutorial/set-up-10
}

mod store_has_catalog_data {
    use app::seeders::{catalog, team};
    //#region getting-started/tutorial/products-7
    use laravel::db::seeder;

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;
        catalog().await?; // [!code ++]

        Ok(())
    }
    //#endregion getting-started/tutorial/products-7
}
