//! The samples of docs/rust/tutorial/actions.md.

pub mod policy_decides_whether_order {
    //#region tutorial/actions/1
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    /// The whole team takes and ships orders, and only an admin deletes one.
    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin deletes an order."),
            }
        }

        /// Hands an order to the carrier, once it has been paid for or packed. // [!code
        /// ++]
        pub fn ship(_user: &User, order: &Order) -> Access {
            // [!code ++]
            match order.status.is_open() {
                // [!code ++]
                true => Access::allow(),
                false => Access::deny("Only a pending or processing order ships."),
            }
        }
    }
    //#endregion tutorial/actions/1
}

pub mod typed_action_records_shipment {
    //#region tutorial/actions/2
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Hands a pending or processing order to the carrier. The row shows it shipped at
    /// once, while the server writes it.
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
            ship(order).await?;
            Ok(ActionResult::success(format!(
                "Order #{} shipped.",
                order.number
            )))
        }
    }

    async fn ship(order: &mut Order) -> laravel::Result<()> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await
    }
    //#endregion tutorial/actions/2
}

pub mod open_orders_offer_action {
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, User};

    // The tutorial's orders before the View page, with the action that its first step
    // writes.
    #[derive(Action)]
    pub struct MarkAsShipped;

    impl Action<OrderResource> for MarkAsShipped {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            _order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::success("Shipped."))
        }
    }

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }

        //#region tutorial/actions/3
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add::<MarkAsShipped>()
                .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
        }
        //#endregion tutorial/actions/3
    }
}

pub mod selection_has_per_record {
    //#region tutorial/actions/4
    use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Hands a pending or processing order to the carrier. The row shows it shipped at
    /// once, while the server writes it.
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
            ship(order).await?;
            Ok(ActionResult::success(format!(
                "Order #{} shipped.",
                order.number
            )))
        }
    }

    /// Hands every selected order that is still open to the carrier, and skips the
    /// others. The selected rows show the orders shipped at once, while the server writes
    /// them.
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
            ship(order).await
        }
    }

    async fn ship(order: &mut Order) -> laravel::Result<()> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await
    }
    //#endregion tutorial/actions/4
}
