//! The test sample of docs/resources/custom-data-sources.md.

mod check_store_contract {
    //#region resources/record-stores/4
    use app::models::User;
    use halogen::testing::{StoreFixtures, assert_store_conforms};
    use laravel::storage;
    use laravel::testing::prelude::*;

    use crate::stores::{ProductPhoto, ProductPhotos};

    #[laravel::test]
    async fn the_photo_store_conforms(app: Application) -> laravel::Result<()> {
        let public = storage::fake("public")?;
        public.put("products/aria-front.jpg", "the front").await?;
        public.put("products/aria-side.jpg", "the right").await?;
        public.put("products/nova-front.jpg", "the speaker").await?;
        public.put("logo.svg", "the shop's logo").await?;
        let admin = User::factory().create().await?;

        let fixtures = StoreFixtures::new(
            &admin,
            ["aria-front.jpg", "aria-side.jpg", "nova-front.jpg"],
        )
        .search("aria", ["aria-front.jpg", "aria-side.jpg"])
        .sort(ProductPhoto::size)
        .outside("../logo.svg");
        assert_store_conforms::<ProductPhotos, _>(&app, fixtures).await
    }
    //#endregion resources/record-stores/4
}
