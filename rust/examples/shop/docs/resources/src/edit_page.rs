//! The samples of docs/rust/resources/edit-page.md.

pub mod choose_save_destinations {
    //#region resources/edit-page/1
    use halogen::ResourcePage;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn edit_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
            ResourcePage::Index
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion resources/edit-page/1
}

pub mod choose_save_destinations_2 {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    //#region resources/edit-page/2
    use halogen::{Panel, RedirectPage};
    use halogen_react::React;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource_create_page_redirect(RedirectPage::View)
            .resource_edit_page_redirect(RedirectPage::Index)
    }
    //#endregion resources/edit-page/2
}

pub mod word_save_confirmation {
    //#region resources/edit-page/3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Notification, Status};

    use crate::models::{Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn saved_notification(product: &Product) -> Option<Notification> {
            let body = match product.status {
                ProductStatus::Active => {
                    format!("{} is live: the store shows this version.", product.name)
                }
                _ => product.name.clone(),
            };
            Some(
                Notification::new("Product saved")
                    .status(Status::Success)
                    .body(body),
            )
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/edit-page/3
}

pub mod narrow_short_form {
    //#region resources/edit-page/4
    use halogen::Width;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.max_width(Width::FourExtraLarge).components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }
        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),))
        }
    }
    //#endregion resources/edit-page/4
}

pub mod add_header_actions {
    //#region resources/edit-page/5
    use halogen::action::{Actions, DeleteAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }

        fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<CancelOrder>().add::<DeleteAction>()
        }
    }

    /// Cancels an order that hasn't shipped.
    #[derive(Action)]
    pub struct CancelOrder;

    impl Action<OrderResource> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.icon(Icon::CircleX).requires_confirmation()
        }

        async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(match order.status.is_open() {
                true => Access::allow(),
                false => Access::deny("Only a pending or processing order is cancelled."),
            })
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
    //#endregion resources/edit-page/5

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod lock_records_form {
    //#region resources/edit-page/6
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        async fn form_locked(order: &Order, _user: &User) -> Option<String> {
            let reason = match order.status {
                OrderStatus::Delivered => "This order was delivered, so it can't change.",
                OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
                _ => return None,
            };
            Some(reason.to_owned())
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/edit-page/6
}

pub mod save_one_section_own {
    //#region resources/edit-page/7
    use halogen::action::SaveSectionAction;
    use halogen::form::{Form, RichEditor, Section, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                Section::new("Details").schema((
                    TextInput::new(Product::name).required().max_length(255),
                    RichEditor::new(Product::description),
                )),
                Section::new("Pricing & inventory")
                    .columns(2)
                    .footer_actions([SaveSectionAction])
                    .schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                        TextInput::new(Product::stock).min_value(0).suffix("units"),
                    )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/edit-page/7

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}
