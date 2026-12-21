//! The test samples of docs/forms/relationship-select.md.

mod join_rows {
    use app::admin::resources::ProductResource;
    use app::models::{Product, Tag, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_form_marks_the_tags_that_it_links_as_curated(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::query()
            .order_by(Product::id)
            .first_or_fail()
            .await?;
        let gift = Tag::factory().create().await?;
        let edit = app
            .halogen()
            .edit::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();
        let input = edit.submitted().set_relationship(Product::tags, [gift.id]);

        app.halogen()
            .update::<ProductResource>(&product.slug, input)
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        app.assert_database_has(
            "product_tag",
            json!({ "product_id": product.id, "tag_id": gift.id, "curated": true }),
        )
        .await;
        Ok(())
    }
}
