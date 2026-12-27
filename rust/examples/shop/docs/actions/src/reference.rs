//! The samples of docs/actions/built-in-actions.md.

pub mod actions_id {
    use crate::models::{Order, User};
    use halogen::{ActionDefinition, ActionResult};
    use laravel::auth::Access;
    //#region actions/reference/1
    use halogen::Action;

    #[derive(Action)]
    #[action(id = "mark-as-shipped")]
    pub struct ShipOrder;
    //#endregion actions/reference/1
    impl Action for ShipOrder {
        type Model = Order;
        type User = User;
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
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
}

pub mod adjust_built_action {
    //#region actions/reference/built-in-actions-1
    use halogen::Width;
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};

    use crate::admin::resources::OrderResource;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| {
                    definition.in_modal().slide_over().modal_width(Width::Large)
                })
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/reference/built-in-actions-1
}

pub mod name_delete_button {
    //#region actions/built-in-actions/customize
    use halogen::Icon;
    use halogen::action::{Actions, DeleteAction};

    use crate::admin::resources::OrderResource;

    pub fn edit_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions.add_with::<DeleteAction>(|action| {
            action
                .label("Discard")
                .icon(Icon::PackageX)
                .modal_heading("Discard this order?")
                .modal_description("Its invoice stays with your accountant.")
                .modal_submit_action_label("Yes, discard it")
        })
    }
    //#endregion actions/built-in-actions/customize
}

pub mod delete_drafts {
    //#region actions/built-in-actions/visibility
    use halogen::action::{Actions, DeleteAction};

    use crate::admin::resources::ProductResource;
    use crate::models::ProductStatus;

    pub fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
        actions.add_with::<DeleteAction>(|action| {
            action.visible_with(|product| product.status == ProductStatus::Draft)
        })
    }
    //#endregion actions/built-in-actions/visibility
}

pub mod copy_record {
    //#region actions/reference/built-in-actions-2
    use halogen::action::{
        ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction,
    };

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductStatus};

    pub fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<ReplicateAction>(|definition| {
                    definition
                        .label("Duplicate as a variant")
                        .excluded_attributes([Product::images])
                        .mutate_record_data_with(|data, product: &Product| {
                            data.insert(
                                Product::slug,
                                format!("{}-variant", product.slug),
                            );
                            data.insert(Product::sku, format!("{}-V", product.sku));
                            data.insert(Product::status, ProductStatus::Draft);
                        })
                })
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/reference/built-in-actions-2
}

pub mod copy_items {
    //#region actions/built-in-actions/copied-items
    use halogen::action::{Actions, ReplicateAction};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus};

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add_with::<ReplicateAction>(|definition| {
            definition
                .label("Order again")
                .copied_items(Order::items)
                .mutate_record_data_with(|data, order: &Order| {
                    data.insert(Order::number, format!("{}-2", order.number));
                    data.insert(Order::status, OrderStatus::Pending);
                })
        })
    }
    //#endregion actions/built-in-actions/copied-items
}
