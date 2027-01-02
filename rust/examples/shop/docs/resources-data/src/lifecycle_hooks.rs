//! The samples of docs/resources/lifecycle-hooks.md.

pub mod refuse_validated_write {
    //#region resources/lifecycle-hooks/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name,
        soft_deletes = Customer::deleted_at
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
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).sortable().searchable()])
        }
    }
    //#endregion resources/lifecycle-hooks/1
}

pub mod run_follow_up_work {
    //#region resources/lifecycle-hooks/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::{cache, db};

    use crate::models::{Product, ProductPolicy, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        async fn after_delete(_product: &Product, _user: &User) -> laravel::Result<()> {
            db::after_commit(async || {
                cache::forget("storefront.catalog").await?;
                Ok(())
            })
            .await
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).sortable().searchable()])
        }
    }
    //#endregion resources/lifecycle-hooks/2
}

pub mod keep_one_record_featured {
    use halogen::form::{Form, Toggle};
    use halogen::table::{Table, TextColumn};

    use crate::models::{ProductPolicy, User};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([Toggle::new(Product::featured)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }

        //#region resources/lifecycle-hooks/one-record
        async fn after_create(
            product: &Product,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            feature_alone(product).await
        }

        async fn after_save(
            product: &Product,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            feature_alone(product).await
        }
        //#endregion resources/lifecycle-hooks/one-record
    }

    //#region resources/lifecycle-hooks/feature-alone
    use laravel::model::update;

    use crate::models::Product;

    /// Takes the other products off the home page once `product` is on it.
    async fn feature_alone(product: &Product) -> laravel::Result<()> {
        if product.featured {
            update!(Product::query()
                .filter(Product::featured.eq(true))
                .filter(Product::id.ne(product.id)) { featured: false })
            .await?;
        }
        Ok(())
    }
    //#endregion resources/lifecycle-hooks/feature-alone
}

pub mod change_forms_values_theyre {
    //#region resources/lifecycle-hooks/3
    use halogen::form::{
        DateTimePicker, Form, FormData, Select, TextInput, ToggleButtons,
    };
    use halogen::table::{Table, TextColumn};
    use laravel::time::Timestamp;

    use crate::models::{Customer, Order, OrderPolicy, OrderStatus, User};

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
                Select::relationship(Order::customer_id, Customer::name)
                    .searchable()
                    .required(),
                TextInput::new(Order::total).required().min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                ToggleButtons::new(Order::status).enum_options(),
                DateTimePicker::new(Order::shipped_at),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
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
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion resources/lifecycle-hooks/4
}

pub mod replace_creation {
    //#region resources/lifecycle-hooks/replacing-writes-1
    use halogen::form::{DateTimePicker, Form, FormData, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::create;
    use laravel::time::Timestamp;

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// An order entered by the team takes the next number, as the store's own orders
        /// do.
        async fn create_record(
            data: FormData<Order>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<Order> {
            create!(Order {
                customer_id: data.get(Order::customer_id).unwrap_or_default(),
                number: next_number().await?,
                total: data.get(Order::total).unwrap_or_default(),
                shipping_country: data.get(Order::shipping_country).unwrap_or_default(),
                placed_at: data.get(Order::placed_at).unwrap_or_else(Timestamp::now),
            })
            .await
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }

    /// The number after the last order's.
    async fn next_number() -> laravel::Result<String> {
        let last = Order::query().order_by(Order::id.desc()).first().await?;
        let last = last
            .and_then(|order| order.number.parse::<u64>().ok())
            .unwrap_or(10_000);
        Ok((last + 1).to_string())
    }
    //#endregion resources/lifecycle-hooks/replacing-writes-1
}

pub mod replace_saving_deletion {
    //#region resources/lifecycle-hooks/replacing-writes-2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::update;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        /// Erases the customer's personal data and keeps the row that their orders point
        /// to.
        async fn delete_record(
            mut customer: Customer,
            _user: &User,
        ) -> laravel::Result<()> {
            let email = format!("erased-{}@shop.invalid", customer.id);
            update!(customer {
                name: "Erased customer".to_owned(),
                email,
                phone: None
            })
            .await
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).sortable().searchable()])
        }
    }
    //#endregion resources/lifecycle-hooks/replacing-writes-2
}

pub mod replace_one_actions_write {
    //#region resources/lifecycle-hooks/replacing-writes-3
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::update;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<EditAction>()
                    .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
            )
        }

        fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add::<ViewAction>()
                .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).sortable().searchable()])
        }
    }

    impl CustomerResource {
        async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
            let email = format!("erased-{}@shop.invalid", customer.id);
            update!(customer {
                name: "Erased customer".to_owned(),
                email,
                phone: None
            })
            .await
        }
    }
    //#endregion resources/lifecycle-hooks/replacing-writes-3
}

pub mod add_save_counter {
    //#region resources/lifecycle-hooks/stale-saves-1
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .alter("orders", |table| {
                table.big_integer("lock_version").default(0);
            })
            .await
    }
    //#endregion resources/lifecycle-hooks/stale-saves-1
}

pub mod add_save_counter_2 {
    //#region resources/lifecycle-hooks/stale-saves-2
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        version = Order::lock_version
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion resources/lifecycle-hooks/stale-saves-2
}

pub mod trash {
    use crate::models::{Product, ProductPolicy, User};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name,
        soft_deletes = Product::deleted_at
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }

        //#region resources/lifecycle-hooks/restore
        async fn before_restore(product: &Product, _user: &User) -> laravel::Result<()> {
            let taken = Product::query()
                .filter(Product::name.eq(&product.name))
                .filter(Product::deleted_at.is_null())
                .exists()
                .await?;
            if taken {
                return Err(laravel::abort_with(
                    409,
                    format!(
                        "Another product is called {}. Rename it first.",
                        product.name
                    ),
                ));
            }
            Ok(())
        }
        //#endregion resources/lifecycle-hooks/restore
    }
}

pub mod menu {
    use crate::models::{Category, CategoryPolicy, User};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::{cache, db};

    #[halogen::resource(model = Category, policy = CategoryPolicy)]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components([TextInput::new(Category::name).required()])
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns([TextColumn::new(Category::name)])
                .reorderable(Category::position)
        }

        //#region resources/lifecycle-hooks/check
        async fn before_create(_input: &(), _user: &User) -> laravel::Result<()> {
            Self::check_menu().await
        }

        async fn before_save(
            _category: &Category,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            Self::check_menu().await
        }

        async fn before_reorder(
            _categories: &[Category],
            _user: &User,
        ) -> laravel::Result<()> {
            Self::check_menu().await
        }
        //#endregion resources/lifecycle-hooks/check

        //#region resources/lifecycle-hooks/refresh
        async fn after_create(
            _category: &Category,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            Self::refresh_menu().await
        }

        async fn after_save(
            _category: &Category,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            Self::refresh_menu().await
        }

        async fn after_reorder(
            _categories: &[Category],
            _user: &User,
        ) -> laravel::Result<()> {
            Self::refresh_menu().await
        }
        //#endregion resources/lifecycle-hooks/refresh
    }

    //#region resources/lifecycle-hooks/forget
    impl CategoryResource {
        async fn refresh_menu() -> laravel::Result<()> {
            db::after_commit(async || {
                cache::forget("storefront.menu").await?;
                Ok(())
            })
            .await
        }
    }
    //#endregion resources/lifecycle-hooks/forget

    //#region resources/lifecycle-hooks/publishing
    impl CategoryResource {
        async fn check_menu() -> laravel::Result<()> {
            if cache::has("storefront.publishing").await? {
                return Err(laravel::abort_with(
                    409,
                    "Wait for the menu to finish publishing.",
                ));
            }
            Ok(())
        }
    }
    //#endregion resources/lifecycle-hooks/publishing
}

pub mod tags {
    use crate::models::{Product, Tag, TagPolicy, User};
    use halogen::action::{
        Actions, AttachAction, CreateAction, DetachAction, EditAction,
    };
    use halogen::form::{Form, FormData, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};
    use laravel::model::create;
    use laravel::str::Str;

    #[halogen::resource(model = Tag, policy = TagPolicy)]
    impl halogen::ResourceHooks for TagResource {
        fn form(form: Form<Tag>) -> Form<Tag> {
            form.components([TextInput::new(Tag::name).required()])
        }
        fn table(table: Table<Tag>) -> Table<Tag> {
            table.columns([TextColumn::new(Tag::name)])
        }

        //#region resources/lifecycle-hooks/save
        async fn save_record(
            mut tag: Tag,
            data: FormData<Tag>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<Tag> {
            if let Some(name) = data.get(Tag::name) {
                tag.update().slug(name.slug()).name(name).await?;
            }
            Ok(tag)
        }
        //#endregion resources/lifecycle-hooks/save
    }

    //#region resources/lifecycle-hooks/manager
    #[halogen::relation_manager(relationship = Product::tags, record_title_attribute = Tag::name)]
    impl halogen::RelationManagerHooks for TagsRelationManager {
        fn form(form: Form<Tag>) -> Form<Tag> {
            form.components([TextInput::new(Tag::name).required()])
        }
        fn table(table: Table<Tag>) -> Table<Tag> {
            table.columns([TextColumn::new(Tag::name)])
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions
                .add_with::<CreateAction>(CreateAction::create_with(Self::create_tag))
                .add::<AttachAction>()
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add_with::<EditAction>(EditAction::save_with(Self::rename_tag))
                .add::<DetachAction>()
        }
    }

    impl TagsRelationManager {
        async fn create_tag(
            data: FormData<Tag>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<Tag> {
            let name = data.get(Tag::name).unwrap_or_default();
            let slug = name.slug();
            create!(Tag { name, slug }).await
        }

        async fn rename_tag(
            mut tag: Tag,
            data: FormData<Tag>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<Tag> {
            if let Some(name) = data.get(Tag::name) {
                tag.update().name(name).await?;
            }
            Ok(tag)
        }
    }
    //#endregion resources/lifecycle-hooks/manager
}

pub mod opt_out {
    use crate::models::{Tag, TagPolicy};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    //#region resources/lifecycle-hooks/transactions
    #[halogen::resource(model = Tag, policy = TagPolicy, database_transactions = false)]
    //#endregion resources/lifecycle-hooks/transactions
    impl halogen::ResourceHooks for TagResource {
        fn form(form: Form<Tag>) -> Form<Tag> {
            form.components([TextInput::new(Tag::name).required()])
        }
        fn table(table: Table<Tag>) -> Table<Tag> {
            table.columns([TextColumn::new(Tag::name)])
        }
    }
}
