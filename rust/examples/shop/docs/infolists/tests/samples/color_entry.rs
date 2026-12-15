//! The test samples of docs/rust/infolists/color-entry.md.

mod testing {
    //#region infolists/color-entry/4
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_colors(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            colors: Some(Json(vec!["#1f2937".into()])),
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(Product::colors, ["#1f2937"]);
        Ok(())
    }
    //#endregion infolists/color-entry/4
}
