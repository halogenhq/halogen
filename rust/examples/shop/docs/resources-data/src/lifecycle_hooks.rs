//! The samples of docs/rust/resources/lifecycle-hooks.md.

pub mod refuse_validated_write {
    //#region resources/lifecycle-hooks/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        /// A customer whose order hasn't shipped yet stays, so the order keeps its
        /// address.
        async fn before_delete(customer: &Customer, _user: &User) -> laravel::Result<()> {
            let open = Order::query()
                .filter(Order::customer_id.eq(customer.id))
                .filter(
                    Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]),
                )
                .count()
                .await?;
            if open > 0 {
                return Err(laravel::abort_with(
                    409,
                    format!(
                        "{} has {open} orders to ship. Ship or cancel them first.",
                        customer.name
                    ),
                ));
            }
            Ok(())
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }
    //#endregion resources/lifecycle-hooks/1
}

pub mod run_follow_up_work {
    //#region resources/lifecycle-hooks/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::storage;

    use crate::models::{Product, ProductPolicy, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        async fn after_delete(product: &Product, _user: &User) -> laravel::Result<()> {
            let disk = storage::disk("public")?;
            for path in product.images.iter().flat_map(|images| images.iter()) {
                disk.delete(path).await?;
            }
            Ok(())
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).sortable().searchable(),))
        }
    }
    //#endregion resources/lifecycle-hooks/2
}

pub mod change_forms_values_theyre {
    //#region resources/lifecycle-hooks/3
    use halogen::HasOptions;
    use halogen::form::{DateTimePicker, Form, FormData, TextInput, ToggleButtons};
    use halogen::table::{Table, TextColumn};
    use laravel::time::Timestamp;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        async fn mutate_before_create(
            data: &mut FormData<Order>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            stamp_shipment(data);
            Ok(())
        }

        async fn mutate_before_save(
            data: &mut FormData<Order>,
            _order: &Order,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            stamp_shipment(data);
            Ok(())
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                ToggleButtons::new(Order::status).options(OrderStatus::options()),
                DateTimePicker::new(Order::shipped_at),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }

    /// Dates an order that the form ships without a time.
    fn stamp_shipment(data: &mut FormData<Order>) {
        if data.get(Order::status) == Some(OrderStatus::Shipped)
            && data.get(Order::shipped_at) == Some(None)
        {
            data.insert(Order::shipped_at, Some(Timestamp::now()));
        }
    }
    //#endregion resources/lifecycle-hooks/3
}

pub mod change_form_shows {
    //#region resources/lifecycle-hooks/4
    use halogen::form::{DateTimePicker, Form, FormData, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        async fn mutate_before_fill(
            data: &mut FormData<Order>,
            order: &Order,
            _user: &User,
        ) -> laravel::Result<()> {
            let left =
                matches!(order.status, OrderStatus::Shipped | OrderStatus::Delivered);
            if left && order.shipped_at.is_none() {
                data.insert(Order::shipped_at, Some(order.placed_at));
            }
            Ok(())
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                DateTimePicker::new(Order::shipped_at),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/lifecycle-hooks/4
}
