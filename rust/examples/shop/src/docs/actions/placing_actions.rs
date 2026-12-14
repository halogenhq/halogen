//! The samples of docs/rust/actions/placing-actions.md.

pub mod list_resources_actions {
    //#region actions/placing-actions/1
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};
    use halogen::{Icon, ResourcePage};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::Order;

    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        let open_customer =
            UrlAction::new("Open customer")
                .icon(Icon::User)
                .url_with(|order: &Order| {
                    CustomerResource::url(ResourcePage::Edit(&order.customer_id)).ok()
                });

        actions
            .group(ActionGroup::new().button_group().add::<MarkAsShipped>())
            .group(
                ActionGroup::new()
                    .group(ActionGroup::new().label("Customer").add_url(open_customer))
                    .add::<EditAction>()
                    .add::<DeleteAction>(),
            )
    }
    //#endregion actions/placing-actions/1
}

pub mod run_action_no_record {
    //#region actions/placing-actions/2
    use halogen::action::ResourceAction;
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::time::{Dates, ToSpan};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    /// Cancels the orders whose payment hasn't cleared in 30 days.
    #[derive(Action)]
    pub struct CancelStaleOrders;

    impl ResourceAction<OrderResource> for CancelStaleOrders {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .icon(Icon::Clock)
                .requires_confirmation()
                .modal_description(
                    "Pending orders placed more than 30 days ago are cancelled.",
                )
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin cancels orders in bulk."),
            })
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let cutoff = laravel::now().minus(30.days()).timestamp();
            let stale = Order::query()
                .filter(
                    Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff),
                )
                .get()
                .await?;
            let count = stale.len();
            for mut order in stale {
                order.update().status(OrderStatus::Cancelled).await?;
            }
            Ok(ActionResult::success(format!(
                "Cancelled {count} stale orders."
            )))
        }
    }
    //#endregion actions/placing-actions/2
}

pub mod page_dashboard {
    //#region actions/placing-actions/3
    use halogen::action::{PageAction, PageActions};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::admin::dashboard::ShopDashboard;
    use crate::models::{Product, ProductStatus, User};

    /// Takes the active products that sold out off the store.
    #[derive(Action)]
    pub struct ArchiveSoldOut;

    impl PageAction<ShopDashboard> for ArchiveSoldOut {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Archive sold-out products")
                .icon(Icon::Archive)
                .requires_confirmation()
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin changes the catalog."),
            })
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let sold_out = Product::query()
                .filter(Product::status.eq(ProductStatus::Active) & Product::stock.eq(0))
                .get()
                .await?;
            let count = sold_out.len();
            for mut product in sold_out {
                product.update().status(ProductStatus::Archived).await?;
            }
            Ok(ActionResult::success(format!("Archived {count} products.")))
        }
    }

    fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
        actions.add::<ArchiveSoldOut>()
    }
    //#endregion actions/placing-actions/3
}

pub mod page_dashboard_2 {
    use crate::models::User;
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;
    #[derive(Action)]
    pub struct ArchiveSoldOut;
    impl PageAction<ShopDashboard> for ArchiveSoldOut {
        type Input = ();
        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.label("Archive sold-out products")
        }
        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::success("Archived 0 products."))
        }
    }
    #[derive(Action)]
    pub struct ReorderLowStock;
    impl PageAction<ShopDashboard> for ReorderLowStock {
        type Input = ();
        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.label("Reorder low stock")
        }
        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::success("Reordered 0 products."))
        }
    }
    //#region actions/placing-actions/4
    use halogen::Icon;
    use halogen::action::{PageAction, PageActionGroup, PageActions};
    use halogen::schema::DropdownPlacement;

    use crate::admin::dashboard::ShopDashboard;

    fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
        actions.group(
            PageActionGroup::new()
                .label("Catalog")
                .icon(Icon::Store)
                .button()
                .outlined()
                .dropdown_placement(DropdownPlacement::BottomStart)
                .add::<ArchiveSoldOut>()
                .group(
                    PageActionGroup::new()
                        .label("Stock")
                        .add::<ReorderLowStock>(),
                ),
        )
    }
    //#endregion actions/placing-actions/4
}

pub mod user_menu {
    //#region actions/placing-actions/5
    use halogen::action::UserMenuAction;
    use halogen::form::TextInput;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::User;

    #[derive(Action)]
    pub struct ChangeMyName;

    #[derive(Input, Serialize, Deserialize)]
    pub struct ChangeMyNameInput {
        pub name: String,
    }

    impl UserMenuAction<User> for ChangeMyName {
        type Input = ChangeMyNameInput;

        fn definition(
            definition: ActionDefinition<(), ChangeMyNameInput>,
        ) -> ActionDefinition<(), ChangeMyNameInput> {
            definition.icon(Icon::UserPen).schema((TextInput::new(
                ChangeMyNameInput::name,
            )
            .required()
            .max_length(255),))
        }

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            user: &User,
            input: ChangeMyNameInput,
        ) -> laravel::Result<ActionResult> {
            let mut me = user.clone();
            me.update().name(input.name).await?;
            Ok(ActionResult::success("Your name is changed."))
        }
    }
    //#endregion actions/placing-actions/5
}

pub mod show_other_actions_each {
    //#region actions/placing-actions/6
    use halogen::action::{Actions, DeleteAction, EditAction};
    use halogen::{Admin, PanelId};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    /// The warehouse's panel, where the packers work.
    pub struct Warehouse;

    impl PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }

    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions
            .add::<MarkAsShipped>()
            .in_panel::<Admin>(|actions| {
                actions.add::<EditAction>().add::<DeleteAction>()
            })
            .in_panel::<Warehouse>(|actions| {
                actions
                    .add_with::<EditAction>(|action| action.label("Add a packing note"))
            })
    }
    //#endregion actions/placing-actions/6
}
