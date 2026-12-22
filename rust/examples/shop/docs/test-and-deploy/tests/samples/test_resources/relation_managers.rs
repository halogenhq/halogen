//! Samples for docs/testing/resources.md.

mod add_related_record {
    //#region testing/resources/relation-manager
    use app::admin::relation_managers::ItemsRelationManager;
    use app::admin::resources::OrderResource;
    use app::models::{Order, OrderItem, Product, User};
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_add_a_product_to_an_order(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let product = Product::factory().create().await?;
        let items = app
            .halogen()
            .relation_manager::<OrderResource, ItemsRelationManager>(&order.number);

        items
            .store(
                FormData::new()
                    .set(OrderItem::product_id, product.id)
                    .set(OrderItem::quantity, 2)
                    .set(OrderItem::unit_price, product.price.clone()),
            )
            .acting_as(&staff)
            .await
            .assert_redirect();

        items
            .page()
            .acting_as(&staff)
            .await
            .assert_halogen()
            .equals(&format!("{}.records.total", items.prop()), 1)
            .equals(&format!("{}.records.data.0.quantity", items.prop()), 2);
        Ok(())
    }
    //#endregion testing/resources/relation-manager
}
