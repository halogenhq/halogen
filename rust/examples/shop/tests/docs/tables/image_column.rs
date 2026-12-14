//! The test samples of docs/rust/tables/image-column.md.

mod testing {
    //#region tables/image-column/10
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_shows_a_products_photos(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let photos = Json(vec!["products/aria-front.jpg".to_owned()]);
        let product = create!(Product::factory() { images: Some(photos) }).await?;

        let page = app
            .halogen()
            .search(&product.name)
            .index::<ProductResource>()
            .acting_as(&admin)
            .await;
        let url = page
            .assert_halogen()
            .prop("records.data.0.images.0")
            .cloned();
        assert!(url.is_some_and(|url| {
            url.as_str()
                .is_some_and(|url| url.ends_with("/products/aria-front.jpg"))
        }));
        Ok(())
    }
    //#endregion tables/image-column/10
}
