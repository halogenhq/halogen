//! The test samples of docs/rust/forms/translatable-fields.md.

mod test_summary {
    //#region forms/translatable-fields/test
    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::testing::prelude::*;
    use serde_json::json;

    #[laravel::test]
    async fn a_blank_locale_leaves_the_summary(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        let edit = app
            .halogen()
            .edit::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>();
        app.halogen()
            .update::<ProductResource>(
                &product.slug,
                edit.submitted().set(
                    Product::summary,
                    Some(Json(
                        json!({ "en": "Closed-back, 40 hours a charge", "vi": " " }),
                    )),
                ),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
        let product = Product::find(product.id).await?.expect("the product");
        assert_eq!(
            product.summary.map(|summary| summary.0),
            Some(json!({ "en": "Closed-back, 40 hours a charge" }))
        );
        Ok(())
    }
    //#endregion forms/translatable-fields/test
}
