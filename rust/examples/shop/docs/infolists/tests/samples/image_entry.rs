//! The test samples of docs/rust/infolists/image-entry.md.

mod testing {
    //#region infolists/image-entry/9
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_images(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            images: Some(Json(vec!["products/headphones.jpg".into()])),
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .has("record.images.0");
        Ok(())
    }
    //#endregion infolists/image-entry/9
}
