//! The samples of docs/rust/reference/server-api.md.

pub mod modules_of_halogen {
    //#region reference/server-api/1
    use halogen::json::Map;
    use halogen::records::RunTarget;

    use crate::models::User;

    /// Marks the order that a courier picked up as shipped, for the member of staff who handed it over.
    pub async fn ship(staff: &User, number: &str) -> laravel::Result<()> {
        let panel = halogen::panel::<User>().await?;
        let orders = panel.records(staff, "orders").await?;
        let order = RunTarget::Record {
            key: number.to_owned(),
            version: None,
        };
        orders.run("mark-as-shipped", order, Map::new()).await?;
        Ok(())
    }
    //#endregion reference/server-api/1
}
