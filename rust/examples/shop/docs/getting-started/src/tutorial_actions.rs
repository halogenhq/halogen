//! The samples of docs/tutorial/actions-and-dashboard.md.

pub mod policy_decides_whether_order {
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
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }

        //#region getting-started/tutorial-actions/1
        /// Hands an order to the carrier, once it has been paid for or packed.
        pub fn ship(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("Only a pending or processing order ships.")
            }
        }
        //#endregion getting-started/tutorial-actions/1
    }
}

pub mod typed_action_records_shipment {
    //#region getting-started/tutorial-actions/2
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Hands a pending or processing order to the carrier. The row shows it shipped at
    /// once, while the server writes it.
    #[derive(Action)]
    pub struct MarkAsShipped;

    impl Action for MarkAsShipped {
        type Model = Order;
        type User = User;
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
    //#endregion getting-started/tutorial-actions/2
}

pub mod selection_has_per_record {
    //#region getting-started/tutorial-actions/4
    use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Hands a pending or processing order to the carrier. The row shows it shipped at
    /// once, while the server writes it.
    #[derive(Action)]
    pub struct MarkAsShipped;

    impl Action for MarkAsShipped {
        type Model = Order;
        type User = User;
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

    impl BulkAction for MarkSelectedAsShipped {
        type Model = Order;
        type User = User;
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
    //#endregion getting-started/tutorial-actions/4
}

pub mod overview_compares_two_periods_2 {
    //#region getting-started/tutorial-actions/dashboard-2
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::ShopOverview; // [!code ++]
    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<ShopOverview>(|widget| widget.eager()) // [!code ++]
        }
    }
    //#endregion getting-started/tutorial-actions/dashboard-2
}

pub mod revenue_appears_weekly_buckets_2 {
    //#region getting-started/tutorial-actions/dashboard-4
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::{RevenuePerWeek, ShopOverview};
    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
                .add_with::<ShopOverview>(|widget| widget.eager())
                .add::<RevenuePerWeek>() // [!code ++]
        }
    }
    //#endregion getting-started/tutorial-actions/dashboard-4
}
