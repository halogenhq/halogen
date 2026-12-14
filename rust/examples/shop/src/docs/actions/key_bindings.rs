//! The samples of docs/rust/actions/key-bindings.md.

pub mod bind_key {
    //#region actions/key-bindings/1
    use halogen::{
        Action, ActionDefinition, ActionResult, Icon, Key, KeyBinding, RowPatch,
    };
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkAsShipped;
    impl Action<OrderResource> for MarkAsShipped {
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::Truck)
                .optimistic_with(|_order: &Order| {
                    RowPatch::new().set(Order::status, OrderStatus::Shipped)
                })
                .key_bindings([KeyBinding::new(Key::S)])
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
    //#endregion actions/key-bindings/1
}
