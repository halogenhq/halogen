//! The samples of docs/actions/results-and-undo.md.

pub mod write_toast_buttons {
    //#region actions/results/1
    use halogen::{
        Action, ActionDefinition, ActionResult, Notification, NotificationAction,
        ResourcePage,
    };
    use laravel::auth::Access;

    use crate::admin::resources::CustomerResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct CancelOrder;
    impl Action for CancelOrder {
        type Model = Order;
        type User = User;
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.requires_confirmation()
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
            let customer = CustomerResource::url(ResourcePage::Edit(&order.customer_id))?;
            Ok(ActionResult::success(cancelled(&order.number, customer)))
        }
    }

    pub fn cancelled(number: &str, customer_url: String) -> Notification {
        Notification::new(format!("Order #{number} cancelled."))
            .body("Let the customer know why.")
            .persistent()
            .actions([NotificationAction::new("Open customer").url(customer_url)])
    }
    //#endregion actions/results/1
}

pub mod outcomes {
    //#region actions/results-and-undo/outcomes
    use halogen::{ActionResult, Notification, Status};

    use crate::models::{Order, OrderStatus, User};

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        Ok(match order.status {
            OrderStatus::Pending => {
                ActionResult::danger("The payment hasn't cleared yet.")
            }
            OrderStatus::Shipped => ActionResult::notify(
                Notification::new("The parcel is already on its way.")
                    .status(Status::Info),
            ),
            _ => ActionResult::none(),
        })
    }
    //#endregion actions/results-and-undo/outcomes
}

pub mod reveal {
    //#region actions/results-and-undo/reveal
    use halogen::{Action, ActionDefinition, ActionResult, RevealedValues};
    use laravel::auth::Access;

    use crate::models::{Customer, CustomerPolicy, User};

    #[derive(Action)]
    pub struct RotateApiKey;

    impl Action for RotateApiKey {
        type Model = Customer;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Customer, ()>,
        ) -> ActionDefinition<Customer, ()> {
            definition
                .label("Rotate API key")
                .requires_confirmation()
                .reveals()
        }

        async fn authorize(user: &User, customer: &Customer) -> laravel::Result<Access> {
            Ok(CustomerPolicy::update(user, customer).into())
        }

        async fn handle(
            customer: &mut Customer,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let key = rotate_key(customer).await?;
            Ok(ActionResult::reveal(
                RevealedValues::new("API key rotated")
                    .description("Copy the key now. The old one stopped working.")
                    .value("Key ID", key.id)
                    .value("API key", key.secret),
            ))
        }
    }
    //#endregion actions/results-and-undo/reveal

    pub struct ApiKey {
        pub id: String,
        pub secret: String,
    }

    // Stands for the service that stores the key's hash.
    async fn rotate_key(customer: &Customer) -> laravel::Result<ApiKey> {
        Ok(ApiKey {
            id: format!("customer-{}", customer.id),
            secret: laravel::str::random(40),
        })
    }
}

pub mod redirects {
    //#region actions/results-and-undo/redirects
    use halogen::{ActionResult, ResourcePage};

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    fn open_the_order(order: &Order) -> laravel::Result<ActionResult> {
        let edit = OrderResource::url(ResourcePage::Edit(&order.number))?;
        Ok(ActionResult::success("Order placed.").redirect(edit))
    }

    fn open_the_carriers_site(order: &Order) -> ActionResult {
        ActionResult::success("Pickup booked.")
            .redirect_external(format!("https://carrier.example/track/{}", order.number))
            .open_in_new_tab()
    }
    //#endregion actions/results-and-undo/redirects
}

pub mod data {
    //#region actions/results-and-undo/data
    use halogen::ActionResult;
    use serde::Serialize;

    #[derive(Serialize)]
    struct Pickup {
        reference: String,
    }

    fn booked(reference: String) -> ActionResult {
        ActionResult::success("Pickup booked.").data(Pickup { reference })
    }
    //#endregion actions/results-and-undo/data
}

pub mod report_changes {
    use crate::models::Product;
    async fn move_stock(_product: &Product, _shelf: &str) -> laravel::Result<String> {
        Ok("A-1".into())
    }
    //#region actions/results-and-undo/changes
    use halogen::ActionResult;
    use halogen::action::changed;
    use halogen::events::ActionChange;

    async fn move_to(product: &Product, shelf: String) -> laravel::Result<ActionResult> {
        let before = move_stock(product, &shelf).await?;
        changed(ActionChange::new("shelf", "Shelf", before, shelf))?;
        Ok(ActionResult::success("Product moved."))
    }
    //#endregion actions/results-and-undo/changes
}

pub mod run_action_toast {
    //#region actions/results/2
    use halogen::{Notification, NotificationAction, Status};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    fn payment_cleared(order: &Order) -> laravel::Result<()> {
        Notification::new(format!("Order #{} is paid", order.number))
            .status(Status::Success)
            .actions([NotificationAction::new("Mark as shipped")
                .button()
                .run::<OrderResource, MarkAsShipped>(&order.number)?
                .close()])
            .send()
    }
    //#endregion actions/results/2
}

pub mod hand_user_file {
    //#region actions/results/3
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::http::Download;

    use crate::models::{Order, OrderItem, Product, User};

    #[derive(Action)]
    pub struct DownloadPackingSlip;

    impl Action for DownloadPackingSlip {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Packing slip")
                .icon(Icon::Download)
                .downloads()
        }

        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let items = OrderItem::query()
                .filter(OrderItem::order_id.eq(order.id))
                .get()
                .await?;
            let mut slip = format!(
                "Order,{}\nShip to,{}\n\nQuantity,SKU\n",
                order.number, order.shipping_country
            );
            for item in items {
                let product = Product::query()
                    .filter(Product::id.eq(item.product_id))
                    .first()
                    .await?;
                let sku = product
                    .map(|product: Product| product.sku)
                    .unwrap_or_default();
                slip.push_str(&format!("{},{sku}\n", item.quantity));
            }
            let name = format!("packing-slip-{}.csv", order.number);
            Ok(ActionResult::download(Download::new(name, slip)))
        }
    }
    //#endregion actions/results/3
}

pub mod open_file {
    //#region actions/results/open-file
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::http::Download;
    use laravel::storage;

    use crate::models::{Order, User};

    #[derive(Action)]
    pub struct OpenInvoice;

    impl Action for OpenInvoice {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.label("Invoice").icon(Icon::FileText).openable()
        }

        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let disk = storage::disk("local")?;
            let path = format!("invoices/{}.pdf", order.number);
            if disk.missing(&path).await? {
                return Ok(ActionResult::danger("This order has no invoice yet."));
            }
            let name = format!("invoice-{}.pdf", order.number);
            Ok(ActionResult::download(Download::new(
                name,
                disk.get(&path).await?,
            )))
        }
    }
    //#endregion actions/results/open-file
}

pub mod download_selection {
    //#region actions/results/download-selection
    use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon};
    use laravel::auth::Access;
    use laravel::http::Download;

    use crate::models::{Order, OrderItem, Product, User};

    #[derive(Action)]
    pub struct DownloadPickingList;

    impl BulkCollectionAction for DownloadPickingList {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
            definition
                .label("Picking list")
                .icon(Icon::Download)
                .downloads()
        }

        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            orders: &mut [Order],
            _user: &User,
            _input: &(),
        ) -> laravel::Result<ActionResult> {
            let mut list = String::new();
            for order in orders.iter() {
                let items = OrderItem::query()
                    .filter(OrderItem::order_id.eq(order.id))
                    .get()
                    .await?;
                for item in items {
                    let product = Product::find_or_fail(item.product_id).await?;
                    list.push_str(&format!(
                        "{},{},{}\n",
                        order.number, product.sku, item.quantity
                    ));
                }
            }
            if list.is_empty() {
                return Ok(ActionResult::danger("These orders have no items."));
            }
            Ok(ActionResult::download(Download::new(
                "picking-list.csv",
                format!("Order,SKU,Quantity\n{list}"),
            )))
        }
    }
    //#endregion actions/results/download-selection
}

pub mod download_list {
    //#region actions/results/download-list
    use halogen::action::ResourceAction;
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::http::Download;

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};

    #[derive(Action)]
    pub struct DownloadStockList;

    impl ResourceAction<ProductResource> for DownloadStockList {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Stock list")
                .icon(Icon::Download)
                .downloads()
        }

        async fn authorize(_user: &User) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let mut list = "SKU,Stock\n".to_owned();
            for product in Product::query().order_by(Product::sku).get().await? {
                list.push_str(&format!("{},{}\n", product.sku, product.stock));
            }
            Ok(ActionResult::download(Download::new(
                "stock-list.csv",
                list,
            )))
        }
    }
    //#endregion actions/results/download-list
}

pub mod report_partial_work {
    //#region actions/results/4
    use halogen::ActionResult;
    use halogen::action::ActionStep;

    fn label_refused() -> ActionResult {
        ActionResult::partial(
            ["Charged the card"],
            [ActionStep::new("Printed the shipping label")
                .reason("The carrier's service is down")],
        )
    }
    //#endregion actions/results/4
}

pub mod make_run_undoable {
    //#region actions/results/undo-1
    use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
                .undoable()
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
    //#endregion actions/results/undo-1
}

pub mod undo_another_action {
    //#region actions/results/undo-2
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, OrderItem, OrderPolicy, OrderStatus, Product, User};

    /// Calls off a pending order and puts its items back on the shelf.
    #[derive(Action)]
    pub struct CancelOrder;

    /// Opens a cancelled order again and takes its items off the shelf.
    #[derive(Action)]
    pub struct ReopenOrder;

    impl Action for CancelOrder {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::CircleX)
                .color(Color::Danger)
                .visible_with(|order: &Order| order.status == OrderStatus::Pending)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            if order.status != OrderStatus::Pending {
                return Ok(Access::deny("Only a pending order can be cancelled."));
            }
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            restock(order, 1).await?;
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success("Order cancelled.").undo::<ReopenOrder>())
        }
    }

    impl Action for ReopenOrder {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Reopen")
                .icon(Icon::RotateCcw)
                .visible_with(|order: &Order| order.status == OrderStatus::Cancelled)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            if order.status != OrderStatus::Cancelled {
                return Ok(Access::deny("Only a cancelled order can be reopened."));
            }
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            restock(order, -1).await?;
            order.update().status(OrderStatus::Pending).await?;
            Ok(ActionResult::success("Order reopened."))
        }
    }

    /// Puts each item of `order` back in stock, or with `-1` takes it out.
    async fn restock(order: &Order, sign: i32) -> laravel::Result<()> {
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .order_by(OrderItem::product_id)
            .get()
            .await?;
        for item in items {
            let mut product = Product::query()
                .filter(Product::id.eq(item.product_id))
                .lock_for_update()
                .first_or_fail()
                .await?;
            let stock = product.stock + sign * item.quantity;
            if stock < 0 {
                laravel::abort!(409, "There isn't enough stock to reopen this order.");
            }
            product.update().stock(stock).await?;
        }
        Ok(())
    }
    //#endregion actions/results/undo-2
}

pub mod patch_row_once {
    //#region actions/results/optimistic-1
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
    //#endregion actions/results/optimistic-1
}

pub mod patch_selected_rows {
    //#region actions/results/optimistic-2
    use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await
        }
    }
    //#endregion actions/results/optimistic-2
}

pub mod patch_record {
    //#region actions/results/optimistic-3
    use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::models::{Product, ProductPolicy, User};

    #[derive(Action)]
    pub struct ToggleFeatured;

    impl Action for ToggleFeatured {
        type Model = Product;
        type User = User;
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
    //#endregion actions/results/optimistic-3
}

pub mod run_record_user_saw {
    //#region actions/results/optimistic-4
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, User};

    #[derive(Action)]
    pub struct RefundOrder;
    impl Action for RefundOrder {
        type Model = Order;
        type User = User;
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
    //#endregion actions/results/optimistic-4
}
