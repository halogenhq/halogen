//! The test samples of docs/rust/tutorial/products.md.

mod store_has_catalog_data {
    use app::seeders::{catalog, team};
    //#region tutorial/products/7
    use laravel::db::seeder;

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;
        catalog().await?; // [!code ++]

        Ok(())
    }
    //#endregion tutorial/products/7
}
