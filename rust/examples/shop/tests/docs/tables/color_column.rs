//! The test samples of docs/rust/tables/color-column.md.

mod testing {
    //#region tables/color-column/4
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_list_shows_the_colors_a_product_comes_in(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let colors = Json(vec!["#1f2937".to_owned(), "#f5f5f4".to_owned()]);
        let product = create!(Product::factory() { colors: Some(colors) }).await?;

        app.halogen()
            .search(&product.name)
            .index::<ProductResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("records.data.0.colors", json!(["#1f2937", "#f5f5f4"]));
        Ok(())
    }
    //#endregion tables/color-column/4
}
