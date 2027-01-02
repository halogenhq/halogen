//! The samples of docs/actions/bulk-actions.md.

pub mod write_bulk_action {
    //#region actions/bulk-actions/1
    use halogen::{Action, ActionDefinition, BulkAction, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Hands every selected order that is still open to the carrier, and skips the
    /// others.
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
    //#endregion actions/bulk-actions/1
}

pub mod change_a_field {
    //#region actions/bulk-actions/change-a-field
    use halogen::form::Select;
    use halogen::{Action, ActionDefinition, BulkAction, Icon, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, Product, ProductPolicy, User};

    /// Moves the selected products to one category.
    #[derive(Action)]
    pub struct ChangeCategory;

    #[derive(Input, Serialize, Deserialize)]
    pub struct ChangeCategoryInput {
        pub category_id: i64,
    }

    impl BulkAction for ChangeCategory {
        type Model = Product;
        type User = User;
        type Input = ChangeCategoryInput;

        fn definition(
            definition: ActionDefinition<Product, ChangeCategoryInput>,
        ) -> ActionDefinition<Product, ChangeCategoryInput> {
            definition
                .icon(Icon::FolderInput)
                .schema([Select::relationship(
                    ChangeCategoryInput::category_id,
                    Category::name,
                )
                .label("Category")
                .searchable()
                .required()])
                .deselect_records_after_completion()
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: &ChangeCategoryInput,
        ) -> laravel::Result<()> {
            product.update().category_id(input.category_id).await
        }
    }
    //#endregion actions/bulk-actions/change-a-field
}

pub mod write_bulk_action_2 {
    //#region actions/bulk-actions/2
    use halogen::action::{BulkActionGroup, BulkActions, DeleteBulkAction};

    use crate::admin::actions::MarkSelectedAsShipped;
    use crate::admin::resources::OrderResource;

    pub fn toolbar_actions(
        actions: BulkActions<OrderResource>,
    ) -> BulkActions<OrderResource> {
        actions
            .add::<MarkSelectedAsShipped>()
            .group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }
    //#endregion actions/bulk-actions/2
}

pub mod run_all_none {
    //#region actions/bulk-actions/3
    use halogen::form::TextInput;
    use halogen::{Action, ActionDefinition, BulkAction, Fail, Icon, Input};
    use laravel::auth::Access;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    #[derive(Action)]
    pub struct PutOnSale;

    #[derive(Input, Serialize, Deserialize)]
    pub struct PutOnSaleInput {
        pub percent: i32,
    }

    impl BulkAction for PutOnSale {
        type Model = Product;
        type User = User;
        type Input = PutOnSaleInput;

        fn definition(
            definition: ActionDefinition<Product, PutOnSaleInput>,
        ) -> ActionDefinition<Product, PutOnSaleInput> {
            definition
                .icon(Icon::Percent)
                .schema([TextInput::new(PutOnSaleInput::percent)
                    .label("Discount")
                    .required()
                    .min_value(5)
                    .max_value(70)
                    .suffix("%")])
                .atomic()
                .failure_notification_title("The sale didn't start")
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: &PutOnSaleInput,
        ) -> laravel::Result<()> {
            if product.status != ProductStatus::Active {
                return Err(Fail(format!("{} isn't in the store", product.name)).into());
            }
            let factor = Decimal::from(100 - input.percent) / Decimal::from(100);
            let price = (product.price.clone() * factor).round(2);
            product.update().sale_price(Some(price)).await
        }
    }
    //#endregion actions/bulk-actions/3
}

pub mod select_records {
    //#region actions/bulk-actions/selectable
    use halogen::table::{Table, TextColumn};

    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns([TextColumn::new(Order::number)])
            .selectable()
            .paginated([10, 25, 50])
            .max_selectable_records(50)
    }
    //#endregion actions/bulk-actions/selectable
}

pub mod skip_or_fail {
    //#region actions/bulk-actions/skip
    use halogen::{Fail, Skip};
    use laravel::numeric::Decimal;

    use crate::models::{Order, OrderStatus, User};

    async fn handle(order: &mut Order, _user: &User, _input: &()) -> laravel::Result<()> {
        if order.status == OrderStatus::Pending {
            return Err(Skip("waiting for payment".into()).into());
        }
        if order.total == Decimal::from(0) {
            return Err(Fail("nothing to refund".into()).into());
        }
        order.update().status(OrderStatus::Cancelled).await
    }
    //#endregion actions/bulk-actions/skip
}

pub mod titles {
    //#region actions/bulk-actions/titles
    use halogen::ActionDefinition;

    use crate::models::Order;

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .success_notification_title("The carrier has every order")
            .failure_notification_title("Some orders stayed behind")
    }
    //#endregion actions/bulk-actions/titles
}

pub mod handle_selection_one_call {
    //#region actions/bulk-actions/4
    use halogen::form::{TextInput, Textarea};
    use halogen::{
        Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon, Input,
    };
    use laravel::auth::Access;
    use laravel::mail::{self, Message};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, CustomerPolicy, User};

    #[derive(Action)]
    pub struct EmailCustomers;

    #[derive(Input, Serialize, Deserialize)]
    pub struct EmailCustomersInput {
        pub subject: String,
        pub message: String,
    }

    impl BulkCollectionAction for EmailCustomers {
        type Model = Customer;
        type User = User;
        type Input = EmailCustomersInput;

        fn definition(
            definition: ActionDefinition<Customer, EmailCustomersInput>,
        ) -> ActionDefinition<Customer, EmailCustomersInput> {
            definition.label("Email").icon(Icon::Mail).schema((
                TextInput::new(EmailCustomersInput::subject)
                    .required()
                    .max_length(150),
                Textarea::new(EmailCustomersInput::message).required(),
            ))
        }

        async fn authorize(user: &User, customer: &Customer) -> laravel::Result<Access> {
            Ok(CustomerPolicy::update(user, customer).into())
        }

        async fn handle(
            customers: &mut [Customer],
            user: &User,
            input: &EmailCustomersInput,
        ) -> laravel::Result<ActionResult> {
            let addresses: Vec<&str> = customers
                .iter()
                .map(|customer| customer.email.as_str())
                .collect();
            let message = Message::new()
                .subject(input.subject.clone())
                .text(input.message.clone());
            mail::to(user.email.as_str())
                .bcc(addresses)
                .queue(message)
                .await?;
            Ok(ActionResult::success(format!(
                "Emailed {} customers.",
                customers.len()
            )))
        }
    }
    //#endregion actions/bulk-actions/4
}

pub mod read_selection_record_action {
    //#region actions/bulk-actions/5
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    #[derive(Action)]
    pub struct CopyCategoryToSelected;

    #[derive(Input, Serialize, Deserialize)]
    pub struct CopyCategoryInput {
        /// The selected products' slugs, within the products list's scope.
        pub products: Vec<String>,
    }

    impl Action for CopyCategoryToSelected {
        type Model = Product;
        type User = User;
        type Input = CopyCategoryInput;

        fn definition(
            definition: ActionDefinition<Product, CopyCategoryInput>,
        ) -> ActionDefinition<Product, CopyCategoryInput> {
            definition
                .label("Copy category to selected")
                .icon(Icon::FolderInput)
                .requires_confirmation()
                .access_selected_records(CopyCategoryInput::products)
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            user: &User,
            input: CopyCategoryInput,
        ) -> laravel::Result<ActionResult> {
            let selected = Product::query()
                .filter(Product::slug.is_in(input.products))
                .get()
                .await?;
            let mut copied = 0;
            for mut other in selected
                .into_iter()
                .filter(|other: &Product| other.id != product.id)
            {
                if ProductPolicy::update(user, &other).allowed() {
                    other.update().category_id(product.category_id).await?;
                    copied += 1;
                }
            }
            Ok(ActionResult::success(format!(
                "Copied the category to {copied} products."
            )))
        }
    }
    //#endregion actions/bulk-actions/5
}
