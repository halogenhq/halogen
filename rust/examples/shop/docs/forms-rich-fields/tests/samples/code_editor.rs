//! The test samples of docs/rust/forms/code-editor.md.

mod testing {
    //#region forms/code-editor/4
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn structured_data_is_json(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let edit = app
            .halogen()
            .edit::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();
        let input = edit
            .submitted()
            .set(Product::structured_data, Some("{ unclosed".to_owned()));

        app.halogen()
            .update::<ProductResource>(&product.slug, input)
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["structured_data"]);
        Ok(())
    }
    //#endregion forms/code-editor/4
}
