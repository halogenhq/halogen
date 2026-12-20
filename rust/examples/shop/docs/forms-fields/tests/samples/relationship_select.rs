//! The test samples of docs/rust/forms/relationship-select.md.

mod testing {
    //#region forms/relationship-select/16
    use app::admin::resources::ProductResource;
    use app::models::{Product, Tag, User};
    use halogen::testing::FieldPath;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn only_admins_add_tags_from_a_product(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let wireless = || {
            FormData::new()
                .set(Tag::name, "Wireless")
                .set(Tag::slug, "wireless")
        };

        app.halogen()
            .create_option::<ProductResource, Tag>(
                FieldPath::relationship(Product::tags),
                wireless(),
            )
            .acting_as(&staff)
            .await
            .assert_forbidden();
        app.halogen()
            .create_option::<ProductResource, Tag>(
                FieldPath::relationship(Product::tags),
                wireless(),
            )
            .acting_as(&admin)
            .await
            .assert_redirect();
        app.assert_database_has("tags", json!({ "name": "Wireless" }))
            .await;

        let options = app
            .halogen()
            .search("wire")
            .options::<ProductResource>(FieldPath::relationship(Product::tags))
            .acting_as(&staff)
            .await
            .assert_ok()
            .json();
        assert_eq!(options[0]["label"], "Wireless");
        Ok(())
    }
    //#endregion forms/relationship-select/16
}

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
