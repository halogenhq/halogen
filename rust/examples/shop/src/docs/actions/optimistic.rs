//! The samples of docs/rust/actions/optimistic.md.

pub mod patch_row_once {
    //#region actions/optimistic/1
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkAsShipped;

    impl Action<OrderResource> for MarkAsShipped {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::Truck)
                .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await?;
            Ok(ActionResult::success(format!(
                "Order #{} shipped.",
                order.number
            )))
        }
    }
    //#endregion actions/optimistic/1
}

pub mod patch_selected_rows {
    //#region actions/optimistic/2
    use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkSelectedAsShipped;

    impl BulkAction<OrderResource> for MarkSelectedAsShipped {
        type Input = ();

        fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
            definition
                .label("Mark as shipped")
                .icon(Icon::Truck)
                .deselect_records_after_completion()
                .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: &(),
        ) -> laravel::Result<()> {
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await
        }
    }
    //#endregion actions/optimistic/2
}

pub mod patch_record {
    //#region actions/optimistic/3
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, User};

    #[derive(Action)]
    pub struct ToggleFeatured;

    impl Action<ProductResource> for ToggleFeatured {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Product, ()>,
        ) -> ActionDefinition<Product, ()> {
            definition
                .icon(Icon::Star)
                .optimistic_with(|product: &Product| {
                    RowPatch::new().set(Product::featured, !product.featured)
                })
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let featured = !product.featured;
            product.update().featured(featured).await?;
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/optimistic/3
}

pub mod run_record_user_saw {
    //#region actions/optimistic/4
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

    #[derive(Action)]
    pub struct RefundOrder;
    impl Action<OrderResource> for RefundOrder {
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Refund")
                .icon(Icon::Undo2)
                .color(Color::Danger)
                .requires_confirmation()
                .requires_version()
        }
        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            _order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/optimistic/4
}
