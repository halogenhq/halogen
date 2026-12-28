//! The test samples of docs/reference/events.md.

mod write_events {
    //#region reference/events/1
    use halogen::events::RecordUpdated;
    use laravel::event::{Event, listener};

    use crate::models::Product;

    /// Takes a product off the home page once a save in the panel sells its stock out.
    #[listener(at_dispatch)]
    pub async fn unfeature_sold_out(event: Event<RecordUpdated>) -> laravel::Result<()> {
        let sold_out = event.change("stock").is_some_and(|stock| stock.new == 0);
        let Some(key) = event
            .key
            .as_i64()
            .filter(|_| event.resource == "products" && sold_out)
        else {
            return Ok(());
        };
        let mut product = Product::find_or_fail(key).await?;
        if product.featured {
            product.update().featured(false).await?;
        }
        Ok(())
    }
    //#endregion reference/events/1

    //#region reference/events/test-a-listener
    use halogen::events::FieldChange;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_product_that_sells_out_leaves_the_home_page(
        app: Application,
    ) -> laravel::Result<()> {
        let mut kettle = Product::factory().create().await?;
        kettle.update().featured(true).await?;

        let mut event = RecordUpdated::fixture();
        event.resource = "products".to_owned();
        event.key = json!(kettle.id);
        event.changes = vec![FieldChange::new("stock", 3, 0)];
        app.listener(unfeature_sold_out, event).await?;

        assert!(!Product::find_or_fail(kettle.id).await?.featured);
        Ok(())
    }
    //#endregion reference/events/test-a-listener
}
