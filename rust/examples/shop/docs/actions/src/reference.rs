//! The samples of docs/rust/actions/reference.md.

pub mod actions_id {
    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};
    use halogen::{ActionDefinition, ActionResult};
    use laravel::auth::Access;
    //#region actions/reference/1
    use halogen::Action;

    #[derive(Action)]
    #[action(id = "mark-as-shipped")]
    pub struct ShipOrder;
    //#endregion actions/reference/1
    impl Action<OrderResource> for ShipOrder {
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
