//! The test sample of docs/resources/drafts-and-publishing.md.

mod publish_a_draft {
    //#region resources/drafts-and-publishing/test
    use app::models::{Product, ProductStatus, User};
    use app::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::model::create;
    use laravel::testing::prelude::*;
    use resources_data::drafts_and_publishing::publish::ProductResource;

    /// The shop's panel with the page's catalog. A test of the app's own panel leaves out
    /// `app = ..`, and `#[laravel::test]` serves its app.
    fn with_drafts() -> Application {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>();
        app::testing::create_with(panel)
    }

    #[laravel::test(app = with_drafts)]
    async fn a_draft_needs_a_description_to_be_published(
        app: Application,
    ) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let draft = create!(Product::factory() { status: ProductStatus::Draft }).await?;
        let publish = async |description: &str| {
            app.halogen()
                .query([("_button", "publish")])
                .update::<ProductResource>(
                    &draft.slug,
                    FormData::new()
                        .set(Product::name, &draft.name)
                        .set(Product::description, Some(description.to_owned()))
                        .set(Product::status, ProductStatus::Draft),
                )
                .acting_as(&admin)
                .await
        };

        publish("")
            .await
            .assert_unprocessable()
            .assert_invalid(&["description"]);
        publish("Closed-back, 40 hours a charge.")
            .await
            .assert_redirect_contains("/edit");

        let product = Product::find_or_fail(draft.id).await?;
        assert_eq!(product.status, ProductStatus::Active);
        Ok(())
    }
    //#endregion resources/drafts-and-publishing/test
}
