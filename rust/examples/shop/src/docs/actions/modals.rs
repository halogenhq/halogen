//! The samples of docs/rust/actions/modals.md.

pub mod give_action_input {
    //#region actions/modals/1
    use halogen::form::TextInput;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, User};

    #[derive(Action)]
    pub struct Restock;

    #[derive(Input, Serialize, Deserialize)]
    pub struct RestockInput {
        /// How many units arrived from the supplier.
        pub quantity: i32,
    }

    impl Action<ProductResource> for Restock {
        type Input = RestockInput;

        fn definition(
            definition: ActionDefinition<Product, RestockInput>,
        ) -> ActionDefinition<Product, RestockInput> {
            definition
                .icon(Icon::PackagePlus)
                .schema((TextInput::new(RestockInput::quantity)
                    .label("Units received")
                    .required()
                    .min_value(1)
                    .max_value(10_000)
                    .suffix("units"),))
                .modal_description("The units go on sale as soon as you add them.")
                .modal_submit_action_label("Add to stock")
                .modal_width(Width::Medium)
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: RestockInput,
        ) -> laravel::Result<ActionResult> {
            let stock = product.stock + input.quantity;
            product.update().stock(stock).await?;
            Ok(ActionResult::success(format!(
                "{} now has {stock} units.",
                product.name
            )))
        }
    }
    //#endregion actions/modals/1
}

pub mod fill_input_record {
    //#region actions/modals/2
    use halogen::form::Select;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::OrderResource;
    use crate::models::{Customer, Order, OrderPolicy, User};

    #[derive(Action)]
    pub struct ChangeCustomer;

    #[derive(Input, Serialize, Deserialize)]
    pub struct ChangeCustomerInput {
        pub customer_id: i64,
    }

    impl Action<OrderResource> for ChangeCustomer {
        type Input = ChangeCustomerInput;

        fn definition(
            definition: ActionDefinition<Order, ChangeCustomerInput>,
        ) -> ActionDefinition<Order, ChangeCustomerInput> {
            definition
                .icon(Icon::UserPen)
                .schema((Select::relationship(
                    ChangeCustomerInput::customer_id,
                    Customer::name,
                )
                .label("Customer")
                .searchable()
                .required(),))
                .fill_with(|order: &Order, _user: &User| ChangeCustomerInput {
                    customer_id: order.customer_id,
                })
                .modal_heading_with(|order: &Order| {
                    format!("Move order #{}", order.number)
                })
                .modal_description(
                    "The order, its items and its total go to this customer.",
                )
                .modal_width(Width::Medium)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            input: ChangeCustomerInput,
        ) -> laravel::Result<ActionResult> {
            order.update().customer_id(input.customer_id).await?;
            Ok(ActionResult::success("Customer changed."))
        }
    }
    //#endregion actions/modals/2
}

pub mod reuse_relationship_select {
    //#region actions/modals/3
    use halogen::form::Select;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, User};

    #[derive(Action)]
    pub struct ChangeCustomer;

    #[derive(Input, Serialize, Deserialize)]
    pub struct ChangeCustomerInput {
        pub customer_id: i64,
    }

    impl Action<OrderResource> for ChangeCustomer {
        type Input = ChangeCustomerInput;

        fn definition(
            definition: ActionDefinition<Order, ChangeCustomerInput>,
        ) -> ActionDefinition<Order, ChangeCustomerInput> {
            definition
                .icon(Icon::UserPen)
                .schema((Select::new(ChangeCustomerInput::customer_id)
                    .label("Customer")
                    .options([
                        (2_i64, "Ethan Carter"),
                        (3_i64, "Poppy Turner"),
                        (9_i64, "Hugo Fontaine"),
                    ])
                    .required(),))
                .modal_heading("Move order")
                .modal_description(
                    "The order, its items and its total go to this customer.",
                )
                .modal_width(Width::Medium)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            input: ChangeCustomerInput,
        ) -> laravel::Result<ActionResult> {
            order.update().customer_id(input.customer_id).await?;
            Ok(ActionResult::success("Customer changed."))
        }
    }
    //#endregion actions/modals/3
}

pub mod upload_files {
    //#region actions/modals/4
    use halogen::form::FileUpload;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use laravel::db::Json;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, User};

    #[derive(Action)]
    pub struct AddPhotos;

    #[derive(Input, Serialize, Deserialize)]
    pub struct AddPhotosInput {
        pub photos: Json<Vec<String>>,
    }

    impl Action<ProductResource> for AddPhotos {
        type Input = AddPhotosInput;

        fn definition(
            definition: ActionDefinition<Product, AddPhotosInput>,
        ) -> ActionDefinition<Product, AddPhotosInput> {
            definition.icon(Icon::ImagePlus).schema((FileUpload::new(
                AddPhotosInput::photos,
            )
            .image()
            .disk("public")
            .directory("products")
            .required()
            .max_files(8),))
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: AddPhotosInput,
        ) -> laravel::Result<ActionResult> {
            let mut images = product
                .images
                .clone()
                .map(|images| images.0)
                .unwrap_or_default();
            images.extend(input.photos.0);
            product.update().images(Some(Json(images))).await?;
            Ok(ActionResult::success("Photos added."))
        }
    }
    //#endregion actions/modals/4
}

pub mod divide_input_steps {
    //#region actions/modals/5
    use halogen::form::{DateTimePicker, Step, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, ResourcePage};
    use laravel::auth::Access;
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::{Customer, Order, User};

    #[derive(Action)]
    pub struct TakePhoneOrder;

    #[derive(Input, Serialize, Deserialize)]
    pub struct PhoneOrderInput {
        pub number: String,
        pub total: Decimal,
        pub shipping_country: String,
        pub placed_at: Timestamp,
    }

    impl Action<CustomerResource> for TakePhoneOrder {
        type Input = PhoneOrderInput;

        fn definition(
            definition: ActionDefinition<Customer, PhoneOrderInput>,
        ) -> ActionDefinition<Customer, PhoneOrderInput> {
            definition
                .icon(Icon::Phone)
                .steps([
                    Step::new("Order").schema((
                        TextInput::new(PhoneOrderInput::number)
                            .prefix("#")
                            .required()
                            .max_length(20),
                        TextInput::new(PhoneOrderInput::total)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                    )),
                    Step::new("Shipping").schema((
                        TextInput::new(PhoneOrderInput::shipping_country)
                            .required()
                            .max_length(100),
                        DateTimePicker::new(PhoneOrderInput::placed_at).required(),
                    )),
                ])
                .modal_submit_action_label("Place order")
        }

        async fn authorize(
            _user: &User,
            _customer: &Customer,
        ) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            customer: &mut Customer,
            _user: &User,
            input: PhoneOrderInput,
        ) -> laravel::Result<ActionResult> {
            let order = Order::create()
                .customer_id(customer.id)
                .number(input.number)
                .total(input.total)
                .shipping_country(input.shipping_country)
                .placed_at(input.placed_at)
                .await?;
            let edit = OrderResource::url(ResourcePage::Edit(&order.number))?;
            Ok(ActionResult::success("Order placed.").redirect(edit))
        }
    }
    //#endregion actions/modals/5
}

pub mod offer_another_action_footer {
    //#region actions/modals/6
    use halogen::action::FooterAction;
    use halogen::form::TextInput;
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    #[derive(Action)]
    pub struct Restock;

    #[derive(Input, Serialize, Deserialize)]
    pub struct RestockInput {
        pub quantity: i32,
    }

    impl Action<ProductResource> for Restock {
        type Input = RestockInput;

        fn definition(
            definition: ActionDefinition<Product, RestockInput>,
        ) -> ActionDefinition<Product, RestockInput> {
            definition
                .icon(Icon::PackagePlus)
                .schema((TextInput::new(RestockInput::quantity)
                    .label("Units received")
                    .required()
                    .min_value(1)
                    .max_value(10_000)
                    .suffix("units"),))
                .modal_submit_action_label("Add to stock")
                .extra_footer_action::<RestockAndActivate>()
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: RestockInput,
        ) -> laravel::Result<ActionResult> {
            let stock = product.stock + input.quantity;
            product.update().stock(stock).await?;
            Ok(ActionResult::success("Stock added."))
        }
    }

    #[derive(Action)]
    pub struct RestockAndActivate;

    #[derive(Input, Serialize, Deserialize)]
    pub struct RestockAndActivateInput {
        pub quantity: i32,
    }

    impl Action<ProductResource> for RestockAndActivate {
        type Input = RestockAndActivateInput;

        fn definition(
            definition: ActionDefinition<Product, RestockAndActivateInput>,
        ) -> ActionDefinition<Product, RestockAndActivateInput> {
            definition
                .icon(Icon::CircleCheck)
                .schema((TextInput::new(RestockAndActivateInput::quantity)
                    .required()
                    .min_value(1),))
                .modal_description("The product goes on sale with these units.")
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: RestockAndActivateInput,
        ) -> laravel::Result<ActionResult> {
            let stock = product.stock + input.quantity;
            product
                .update()
                .stock(stock)
                .status(ProductStatus::Active)
                .await?;
            Ok(ActionResult::success(format!(
                "{} is on sale.",
                product.name
            )))
        }
    }

    impl FooterAction<RestockInput> for RestockAndActivate {
        type Resource = ProductResource;

        fn fill(
            _product: &Product,
            _user: &User,
            restock: RestockInput,
        ) -> RestockAndActivateInput {
            RestockAndActivateInput {
                quantity: restock.quantity,
            }
        }
    }
    //#endregion actions/modals/6
}
