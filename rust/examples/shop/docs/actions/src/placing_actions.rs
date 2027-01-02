//! The samples of docs/actions/index.md.

pub mod list_resources_actions {
    //#region actions/placing-actions/1
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};
    use halogen::{Icon, ResourcePage};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::Order;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        let open_customer =
            UrlAction::new("Open customer")
                .icon(Icon::User)
                .url_with(|order: &Order| {
                    CustomerResource::url(ResourcePage::Edit(&order.customer_id)).ok()
                });

        actions.add::<MarkAsShipped>().group(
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
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin cancels orders in bulk.")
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
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the catalog.")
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

pub mod page_link {
    use super::page_dashboard::ArchiveSoldOut;

    //#region actions/placing-actions/page-link
    use halogen::Icon;
    use halogen::action::{PageActions, PageUrlAction};

    use crate::admin::dashboard::ShopDashboard;
    use crate::models::User;

    fn header_actions(actions: PageActions<ShopDashboard>) -> PageActions<ShopDashboard> {
        actions.add::<ArchiveSoldOut>().add_url(
            PageUrlAction::new("Open the store")
                .icon(Icon::ExternalLink)
                .url_with(|_user: &User| Ok("https://shop.example.com".to_owned()))
                .open_url_in_new_tab(),
        )
    }
    //#endregion actions/placing-actions/page-link
}

pub mod user_menu {
    //#region actions/placing-actions/5
    use halogen::action::PanelAction;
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

    impl PanelAction<User> for ChangeMyName {
        type Input = ChangeMyNameInput;

        fn definition(
            definition: ActionDefinition<(), ChangeMyNameInput>,
        ) -> ActionDefinition<(), ChangeMyNameInput> {
            definition.icon(Icon::UserPen).schema([TextInput::new(
                ChangeMyNameInput::name,
            )
            .required()
            .max_length(255)])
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
            .in_panel::<Warehouse>(|actions| actions.add::<EditAction>())
    }
    //#endregion actions/placing-actions/6
}

pub mod add_url_action {
    pub fn open_customer() -> UrlAction<Order> {
        UrlAction::new("Open customer")
            .icon(Icon::User)
            .url_with(|order: &Order| {
                CustomerResource::url(halogen::ResourcePage::Edit(&order.customer_id))
                    .ok()
            })
    }
    //#region actions/placing-actions/url-actions-1
    use halogen::Icon;
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};

    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::{Customer, Order};

    fn email() -> UrlAction<Customer> {
        UrlAction::new("Email")
            .icon(Icon::Mail)
            .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
    }

    fn new_order() -> UrlAction<Customer> {
        UrlAction::new("New order")
            .icon(Icon::ShoppingCart)
            .url_with(|customer: &Customer| {
                OrderResource::create_url_with(|data| {
                    data.insert(Order::customer_id, customer.id);
                    data.insert(Order::shipping_country, customer.country.clone());
                })
                .ok()
            })
    }

    pub fn record_actions(
        actions: Actions<CustomerResource>,
    ) -> Actions<CustomerResource> {
        actions.add_url(email()).group(
            ActionGroup::new()
                .add_url(new_order())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/placing-actions/url-actions-1
}

pub mod place {
    //#region actions/placing-actions/url-actions-2
    use halogen::action::UrlAction;
    use halogen::entries::TextEntry;

    use crate::models::Customer;

    fn email() -> UrlAction<Customer> {
        UrlAction::new("Email")
            .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
    }

    fn entry() -> TextEntry<Customer, String> {
        TextEntry::new(Customer::email).suffix_url_action(email())
    }
    //#endregion actions/placing-actions/url-actions-2
}

pub mod show_only_users_who {
    //#region actions/placing-actions/url-actions-3
    use halogen::Icon;
    use halogen::action::UrlAction;

    use crate::admin::resources::ProductResource;
    use crate::models::{Category, Product, ProductPolicy};

    fn add_product() -> UrlAction<Category> {
        UrlAction::new("Add product")
            .icon(Icon::Plus)
            .url_with(|category: &Category| {
                ProductResource::create_url_with(|data| {
                    data.insert(Product::category_id, category.id);
                })
                .ok()
            })
            .visible_for(ProductPolicy::create)
    }
    //#endregion actions/placing-actions/url-actions-3
}

pub mod open_list_header {
    //#region actions/placing-actions/url-actions-5
    use halogen::action::{Actions, ResourceUrlAction};
    use halogen::widgets::ListUrl;
    use halogen::{Badge, Color, Icon};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    fn drafts() -> ResourceUrlAction<ProductResource> {
        ResourceUrlAction::new("Drafts")
            .icon(Icon::Pencil)
            .badge()
            .color(Color::Gray)
            .url_with(|_user: &User| {
                ListUrl::<ProductResource>::new()
                    .filter(Product::status, "draft")
                    .url()
            })
            .visible_for(ProductPolicy::create)
            .count_badge_with(|user: User| async move {
                let drafts = ProductResource::scoped_query(&user)?
                    .filter(Product::status.eq(ProductStatus::Draft))
                    .count()
                    .await?;
                Ok((drafts > 0).then(|| Badge::new(drafts)))
            })
    }

    pub fn index_header_actions(
        actions: Actions<ProductResource>,
        _: &(),
    ) -> Actions<ProductResource> {
        actions.add_resource_url(drafts())
    }
    //#endregion actions/placing-actions/url-actions-5
}
