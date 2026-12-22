//! The samples of docs/actions/index.md.

pub mod write_does {
    //#region actions/index/write-an-action-2
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Calls off an order that hasn't left the warehouse.
    #[derive(Action)]
    pub struct CancelOrder;

    impl Action<OrderResource> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::CircleX)
                .color(Color::Danger)
                .requires_confirmation()
                .modal_description(
                    "The customer gets no parcel, and the order leaves the open tabs.",
                )
                .visible_with(|order: &Order| order.status.is_open())
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success(format!(
                "Order #{} cancelled.",
                order.number
            )))
        }
    }
    //#endregion actions/index/write-an-action-2
}

pub mod list_resource {
    //#region actions/index/write-an-action-3
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

    use crate::admin::actions::{CancelOrder, MarkAsShipped};
    use crate::admin::resources::OrderResource;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>().group(
            ActionGroup::new()
                .add::<CancelOrder>() // [!code ++]
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/index/write-an-action-3
}

pub mod serve_several_resources_one {
    //#region actions/index/write-an-action-4
    use halogen::{Action, ActionDefinition, ActionResult, ModelResource};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct CancelOrder;

    impl<R: ModelResource<Model = Order, User = User>> Action<R> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.visible_with(|order: &Order| order.status.is_open())
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success("Order cancelled."))
        }
    }
    //#endregion actions/index/write-an-action-4
}

pub mod resource_headers {
    //#region actions/index/resource-headers
    use halogen::Icon;
    use halogen::action::{Actions, DeleteAction, EditAction, ResourceUrlAction};

    use crate::admin::actions::{CancelStaleOrders, MarkAsShipped};
    use crate::admin::resources::OrderResource;
    use crate::models::User;

    fn index_header_actions(
        actions: Actions<OrderResource>,
        _configuration: &(),
    ) -> Actions<OrderResource> {
        actions.add_resource_action::<CancelStaleOrders>()
    }

    fn create_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add_resource_url(
            ResourceUrlAction::new("Shipping rates")
                .icon(Icon::Truck)
                .url_with(|_user: &User| Ok("https://carrier.example/rates".into())),
        )
    }

    pub fn edit_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>().add::<DeleteAction>()
    }

    fn view_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>().add::<EditAction>()
    }
    //#endregion actions/index/resource-headers
}

pub mod trigger_label {
    //#region actions/index/trigger-label
    use halogen::action::Actions;
    use halogen::{Color, Icon};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    pub fn view_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions.add_with::<MarkAsShipped>(|action| {
            action
                .label("Ship")
                .icon(Icon::PackageCheck)
                .color(Color::Success)
        })
    }
    //#endregion actions/index/trigger-label
}

pub mod trigger_styles {
    use crate::placing_actions::add_url_action::open_customer;
    //#region actions/index/trigger-styles
    use halogen::action::Actions;

    use crate::admin::actions::{DownloadPackingSlip, MarkAsShipped, ResendConfirmation};
    use crate::admin::resources::OrderResource;

    pub fn view_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions
            .add_with::<MarkAsShipped>(|action| action.label("Ship").button())
            .add_with::<ResendConfirmation>(|action| action.label("Resend").link())
            .add_with::<DownloadPackingSlip>(|action| {
                action
                    .icon_button()
                    .tooltip("Download the packing slip as CSV")
            })
            .add_url(open_customer().badge())
    }
    //#endregion actions/index/trigger-styles
}

pub mod trigger_size {
    //#region actions/index/trigger-size
    use halogen::action::Actions;
    use halogen::schema::{ActionSize, IconPosition};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    pub fn view_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions.add_with::<MarkAsShipped>(|action| {
            action
                .button()
                .outlined()
                .size(ActionSize::ExtraSmall)
                .icon_position(IconPosition::After)
        })
    }
    //#endregion actions/index/trigger-size
}

pub mod labeled_from {
    //#region actions/index/labeled-from
    use halogen::action::Actions;
    use halogen::schema::ContainerSize;

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add_with::<MarkAsShipped>(|action| {
            action.button().labeled_from(ContainerSize::Md)
        })
    }
    //#endregion actions/index/labeled-from
}

pub mod count_badge {
    //#region actions/index/count-badge
    use halogen::action::Actions;
    use halogen::{Badge, Color};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    pub fn view_header_actions(
        actions: Actions<OrderResource>,
    ) -> Actions<OrderResource> {
        actions.add_with::<MarkAsShipped>(|action| {
            action.count_badge(Badge::new("Beta").color(Color::Info))
        })
    }
    //#endregion actions/index/count-badge
}

pub mod per_record {
    //#region actions/index/per-record
    use halogen::{ActionDefinition, Badge, Color, Icon};

    use crate::models::Product;

    fn definition(
        definition: ActionDefinition<Product, ()>,
    ) -> ActionDefinition<Product, ()> {
        definition
            .label_with(|product: &Product| {
                if product.featured {
                    "Unfeature"
                } else {
                    "Feature"
                }
            })
            .icon_with(|product| {
                if product.featured {
                    Icon::StarOff
                } else {
                    Icon::Star
                }
            })
            .color_with(|product| {
                if product.featured {
                    Color::Gray
                } else {
                    Color::Warning
                }
            })
            .badge_with(|product| (product.stock == 0).then(|| Badge::new("Sold out")))
    }
    //#endregion actions/index/per-record
}

pub mod group_trigger {
    //#region actions/index/group-trigger
    use halogen::Icon;
    use halogen::action::{ActionGroup, Actions};

    use crate::admin::actions::{DownloadPackingSlip, ResendConfirmation};
    use crate::admin::resources::OrderResource;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.group(
            ActionGroup::new()
                .label("Documents")
                .icon(Icon::Files)
                .button()
                .add::<DownloadPackingSlip>()
                .add::<ResendConfirmation>(),
        )
    }
    //#endregion actions/index/group-trigger
}

pub mod group_menu {
    //#region actions/index/group-menu
    use halogen::Width;
    use halogen::action::{ActionGroup, Actions};
    use halogen::schema::DropdownPlacement;

    use crate::admin::actions::{DownloadPackingSlip, ResendConfirmation};
    use crate::admin::resources::OrderResource;

    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.group(
            ActionGroup::new()
                .dropdown_placement(DropdownPlacement::BottomStart)
                .dropdown_width(Width::Small)
                .max_height(240)
                .add::<DownloadPackingSlip>()
                .add::<ResendConfirmation>(),
        )
    }
    //#endregion actions/index/group-menu
}

pub mod button_group {
    //#region actions/index/button-group
    use halogen::action::{ActionGroup, Actions};

    use crate::admin::actions::{DownloadPackingSlip, MarkAsShipped, ResendConfirmation};
    use crate::admin::resources::OrderResource;

    pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.group(
            ActionGroup::new()
                .button_group()
                .add_with::<MarkAsShipped>(|action| action.label("Ship"))
                .group(
                    ActionGroup::new()
                        .add::<DownloadPackingSlip>()
                        .add::<ResendConfirmation>(),
                ),
        )
    }
    //#endregion actions/index/button-group
}

pub mod key_bindings {
    //#region actions/index/key-bindings
    use halogen::action::Actions;
    use halogen::{Key, KeyBinding};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    fn view_header_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add_with::<MarkAsShipped>(|action| {
            action.key_bindings([KeyBinding::primary(Key::S).shift()])
        })
    }
    //#endregion actions/index/key-bindings
}

pub mod denial_notification {
    //#region actions/index/denial-notification
    use halogen::ActionDefinition;
    use laravel::auth::Access;

    use crate::models::{Order, User};

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .authorization_notification()
            .authorization_message("Ask an admin to archive this order.")
    }

    async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(user.is_admin().into())
    }
    //#endregion actions/index/denial-notification
}

pub mod new_tab {
    //#region actions/index/new-tab
    use halogen::Icon;
    use halogen::action::UrlAction;

    use crate::models::{Order, OrderStatus};

    fn track_parcel() -> UrlAction<Order> {
        UrlAction::new("Track parcel")
            .icon(Icon::MapPin)
            .url_with(|order: &Order| {
                Some(format!("https://carrier.example/track/{}", order.number))
            })
            .visible_with(|order: &Order| order.status == OrderStatus::Shipped)
            .open_url_in_new_tab()
    }
    //#endregion actions/index/new-tab
}

pub mod call_a_service {
    use crate::models::{Order, OrderPolicy, OrderStatus, User};
    use laravel::auth::Access;
    async fn book_pickup(_order: &Order) -> laravel::Result<String> {
        Ok("PU-1".into())
    }
    //#region actions/index/call-a-service
    use halogen::{Action, ActionDefinition, ActionResult};

    use crate::admin::resources::OrderResource;

    #[derive(Action)]
    pub struct BookPickup;

    impl Action<OrderResource> for BookPickup {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.without_database_transactions()
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            // The carrier may take seconds to answer.
            let reference = book_pickup(order).await?;
            order
                .update()
                .status(OrderStatus::Processing)
                .notes(Some(format!("Pickup {reference}")))
                .await?;
            Ok(ActionResult::success("Pickup booked."))
        }
    }
    //#endregion actions/index/call-a-service
}
