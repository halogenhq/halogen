//! The test samples of docs/rust/infolists/key-value-entry.md.

mod testing {
    //#region infolists/key-value-entry/5
    use std::collections::BTreeMap;

    use app::admin::resources::ProductResource;
    use app::models::{Product, User};
    use halogen::testing::prelude::*;
    use laravel::db::Json;
    use laravel::model::create;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_shows_its_specifications(app: Application) -> laravel::Result<()> {
        let admin = User::factory().create().await?;
        let product = create!(Product::factory() {
            specifications: Some(Json(BTreeMap::from([("Weight".into(), "250 g".into())]))),
        })
        .await?;

        app.halogen()
            .show::<ProductResource>(&product.slug)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .resource::<ProductResource>()
            .assert_infolist_entry_state(
                Product::specifications,
                BTreeMap::from([("Weight", "250 g")]),
            );
        Ok(())
    }
    //#endregion infolists/key-value-entry/5
}
