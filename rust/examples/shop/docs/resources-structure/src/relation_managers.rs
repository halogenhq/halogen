//! The samples of docs/resources/managing-relationships.md and nested-resources.md.

pub mod declare_register_manager {
    //#region resources/relation-managers/3
    use halogen::Icon;
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number,
        icon = Icon::ShoppingCart
    )]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20)
                    .unique(),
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
            table.columns((
                TextColumn::new(Order::number).prefix("#").searchable(),
                TextColumn::new(Order::status)
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::new(Order::total).money("USD"),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
        }
    }

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).searchable()])
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<OrdersRelationManager>()
        }
    }
    //#endregion resources/relation-managers/3
}

pub mod act_on_the_owner {
    //#region resources/managing-relationships/owner-actions
    use halogen::action::{CreateAction, UrlAction};
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

    #[derive(Action)]
    pub struct CancelOpenOrders;

    impl Action for CancelOpenOrders {
        type Model = Customer;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Customer, ()>,
        ) -> ActionDefinition<Customer, ()> {
            definition.requires_confirmation()
        }

        async fn authorize(user: &User, customer: &Customer) -> laravel::Result<Access> {
            Ok(CustomerPolicy::update(user, customer).into())
        }

        async fn handle(
            customer: &mut Customer,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let cancelled = Order::query()
                .filter(Order::customer_id.eq(customer.id))
                .filter(
                    Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]),
                )
                .update()
                .status(OrderStatus::Cancelled)
                .await?;
            Ok(ActionResult::success(format!(
                "{cancelled} orders cancelled."
            )))
        }
    }

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for CustomerOrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).prefix("#")])
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions
                .add::<CreateAction>()
                .add_owner_action::<CancelOpenOrders>()
                .add_owner_url(
                    UrlAction::new("Write to the customer").url_with(
                        |customer: &Customer| format!("mailto:{}", customer.email),
                    ),
                )
        }
    }
    //#endregion resources/managing-relationships/owner-actions
}

pub mod attach_existing_records {
    //#region resources/relation-managers/4
    use laravel::model::{BelongsToMany, join_row, model};
    use laravel::time::Timestamp;

    use crate::models::Product;

    /// A company the shop buys stock from.
    #[model]
    pub struct Supplier {
        pub id: i64,
        pub name: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to_many]
        pub products: BelongsToMany<Product, Supply>,
    }

    /// The row of `product_supplier` that links a supplier to a product it delivers.
    #[join_row(table = "product_supplier")]
    pub struct Supply {
        /// Whether the shop orders the product from this supplier first.
        #[default]
        pub preferred: bool,
        /// How many days the supplier's deliveries take.
        pub lead_time_days: Option<i32>,
    }
    //#endregion resources/relation-managers/4
}

pub mod attach_existing_records_2 {
    use crate::models::User;
    use laravel::auth::policy;
    use laravel::model::{BelongsToMany, join_row, model};
    use laravel::time::Timestamp;
    #[model]
    pub struct Supplier {
        pub id: i64,
        pub name: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
        #[belongs_to_many]
        pub products: BelongsToMany<Product, Supply>,
    }
    #[join_row(table = "product_supplier")]
    pub struct Supply {
        #[default]
        pub preferred: bool,
        pub lead_time_days: Option<i32>,
    }
    pub struct SupplierPolicy;
    #[policy]
    impl SupplierPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn create(user: &User) -> bool {
            user.is_admin()
        }
        pub fn update(user: &User, _supplier: &Supplier) -> bool {
            user.is_admin()
        }
        pub fn delete(user: &User, _supplier: &Supplier) -> bool {
            user.is_admin()
        }
    }
    //#region resources/relation-managers/5
    use halogen::action::{
        Actions, AttachAction, BulkActions, DetachAction, DetachBulkAction,
    };
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    use crate::models::Product;

    #[halogen::relation_manager(
        relationship = Supplier::products,
        record_title_attribute = Product::name
    )]
    impl halogen::RelationManagerHooks for ProductsRelationManager {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextColumn::new(Product::stock).numeric(0),
            ))
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<AttachAction>()
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<DetachAction>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<DetachBulkAction>()
        }
    }
    //#endregion resources/relation-managers/5
}

pub mod store_details_about_a_link {
    use halogen::action::{Actions, AttachAction, DetachAction, EditAction};
    use halogen::form::{Form, TextInput, Toggle};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{IconColumn, Table, TextColumn};

    use super::attach_existing_records_2::{Supplier, Supply};
    use crate::models::Product;

    #[halogen::relation_manager(
        relationship = Supplier::products,
        record_title_attribute = Product::name
    )]
    impl halogen::RelationManagerHooks for ProductsRelationManager {
        //#region resources/managing-relationships/join-row
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                IconColumn::join_row(Supply::preferred).boolean(),
                TextColumn::join_row(Supply::lead_time_days).suffix(" days"),
            ))
        }

        fn join_row_form(form: Form<Supply>) -> Form<Supply> {
            form.components((
                Toggle::new(Supply::preferred),
                TextInput::new(Supply::lead_time_days)
                    .min_value(0)
                    .suffix("days"),
            ))
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<AttachAction>()
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<DetachAction>()
        }
        //#endregion resources/managing-relationships/join-row
    }
}

pub mod choose_records_to_attach {
    use halogen::Width;
    use halogen::action::AttachAction;
    use halogen::relation_manager::HeaderActions;
    use laravel::db::Builder;

    use super::attach_existing_records_2::ProductsRelationManager;
    use crate::models::{Product, ProductStatus};

    pub mod search {
        use super::*;

        //#region resources/managing-relationships/search-columns
        fn header_actions(
            actions: HeaderActions<ProductsRelationManager>,
        ) -> HeaderActions<ProductsRelationManager> {
            actions.add_with::<AttachAction>(|attach| {
                attach
                    .preload()
                    .search_columns([Product::sku, Product::name])
            })
        }
        //#endregion resources/managing-relationships/search-columns
    }

    pub mod query {
        use super::*;

        //#region resources/managing-relationships/query
        fn header_actions(
            actions: HeaderActions<ProductsRelationManager>,
        ) -> HeaderActions<ProductsRelationManager> {
            actions.add_with::<AttachAction>(|attach| {
                attach.scope(|products: Builder<Product>| {
                    products.filter(Product::status.eq(ProductStatus::Active))
                })
            })
        }
        //#endregion resources/managing-relationships/query
    }

    pub mod table {
        use super::*;

        //#region resources/relation-managers/6
        fn header_actions(
            actions: HeaderActions<ProductsRelationManager>,
        ) -> HeaderActions<ProductsRelationManager> {
            actions.add_with::<AttachAction>(|attach| {
                attach.pick_from_table().modal_width(Width::FourExtraLarge)
            })
        }
        //#endregion resources/relation-managers/6
    }
}

pub mod associate_through_a_key {
    use laravel::auth::policy;
    use laravel::model::{HasMany, model};

    use crate::models::User;

    //#region resources/managing-relationships/associate
    use halogen::action::{
        Actions, AssociateAction, BulkActions, DissociateAction, DissociateBulkAction,
    };
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    use crate::models::Order;

    /// A member of the team, with the orders they took by phone.
    #[model(table = "users")]
    pub struct Teammate {
        pub id: i64,
        pub name: String,

        #[has_many(foreign_key = "user_id")]
        pub phone_orders: HasMany<Order>,
    }

    #[halogen::relation_manager(
        relationship = Teammate::phone_orders,
        foreign_key = Order::user_id,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for PhoneOrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::new(Order::total).money("USD"),
            ))
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<AssociateAction>()
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<DissociateAction>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<DissociateBulkAction>()
        }
    }
    //#endregion resources/managing-relationships/associate

    pub struct TeammatePolicy;

    #[policy]
    impl TeammatePolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn create(_user: &User) -> bool {
            true
        }
        pub fn update(_user: &User, _teammate: &Teammate) -> bool {
            true
        }
        pub fn delete(_user: &User, _teammate: &Teammate) -> bool {
            true
        }
    }
}

pub mod associate_through_a_morph {
    //#region resources/relation-managers/supplier-notes-models
    use laravel::model::{MorphMany, MorphTo, MorphType, model, morph};
    use laravel::time::Timestamp;

    /// What the team keeps notes on.
    #[morph]
    pub enum Notable {
        Supplier(Supplier),
    }

    /// A note of the team's, on a supplier, or on nothing until someone files it.
    #[model]
    pub struct Note {
        pub id: i64,
        pub body: String,
        pub notable_type: Option<MorphType<Notable>>,
        pub notable_id: Option<i64>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[morph_to]
        pub notable: MorphTo<Option<Notable>>,
    }

    #[model]
    pub struct Supplier {
        pub id: i64,
        pub name: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[morph_many(Note::notable)]
        pub notes: MorphMany<Note>,
    }
    //#endregion resources/relation-managers/supplier-notes-models

    //#region resources/relation-managers/supplier-notes
    use halogen::action::{
        Actions, AssociateAction, CreateAction, DissociateAction, EditAction,
    };
    use halogen::form::{Form, Textarea};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    #[halogen::relation_manager(
        relationship = Supplier::notes,
        morph_to = Note::notable,
        record_title_attribute = Note::body
    )]
    impl halogen::RelationManagerHooks for NotesRelationManager {
        fn form(form: Form<Note>) -> Form<Note> {
            form.components([Textarea::new(Note::body).required().max_length(2000)])
        }

        fn table(table: Table<Note>) -> Table<Note> {
            table.columns((
                TextColumn::new(Note::body).limit(80).searchable(),
                TextColumn::new(Note::created_at).date_time().sortable(),
            ))
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<CreateAction>().add::<AssociateAction>()
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<DissociateAction>()
        }
    }
    //#endregion resources/relation-managers/supplier-notes
}

pub mod list_through_another_relation {
    //#region resources/relation-managers/customer-items
    use halogen::action::{Actions, ViewAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderItem, Product};

    #[halogen::relation_manager(relationship = Customer::items)]
    impl halogen::RelationManagerHooks for ItemsRelationManager {
        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components([TextInput::new(OrderItem::quantity).required().min_value(1)])
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns((
                TextColumn::relationship(OrderItem::product, Product::name)
                    .label("Product")
                    .searchable(),
                TextColumn::relationship(OrderItem::order, Order::number)
                    .label("Order")
                    .prefix("#"),
                TextColumn::new(OrderItem::quantity).numeric(0),
                TextColumn::new(OrderItem::unit_price).money("USD"),
            ))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<ViewAction>()
        }
    }
    //#endregion resources/relation-managers/customer-items
}

pub mod create_through_another_relation {
    use halogen::action::CreateAction;
    use halogen::form::{Form, FormData, Select, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};
    use laravel::model::create;

    use crate::models::{Customer, Order, OrderItem, Product, User};

    #[halogen::relation_manager(relationship = Customer::items)]
    impl halogen::RelationManagerHooks for ItemsRelationManager {
        //#region resources/managing-relationships/create-through
        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components((
                Select::relationship(OrderItem::order_id, Order::number).required(),
                Select::relationship(OrderItem::product_id, Product::name).required(),
                TextInput::new(OrderItem::quantity).required().min_value(1),
                TextInput::new(OrderItem::unit_price).required(),
            ))
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<CreateAction>()
        }

        async fn create_record(
            data: FormData<OrderItem>,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<OrderItem> {
            create!(OrderItem {
                order_id: data.get(OrderItem::order_id).unwrap_or_default(),
                product_id: data.get(OrderItem::product_id).unwrap_or_default(),
                quantity: data.get(OrderItem::quantity).unwrap_or_default(),
                unit_price: data.get(OrderItem::unit_price).unwrap_or_default(),
            })
            .await
        }
        //#endregion resources/managing-relationships/create-through

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns([TextColumn::new(OrderItem::quantity).numeric(0)])
        }
    }
}

pub mod run_application_actions {
    //#region resources/relation-managers/7
    use halogen::action::{Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Customer, Order};

    #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add::<MarkAsShipped>()
                .add::<EditAction>()
                .add::<DeleteAction>()
        }
    }
    //#endregion resources/relation-managers/7
}

pub mod take_a_file {
    use halogen::action::{Actions, AttachAction, EditAction};
    use halogen::form::{FileUpload, Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    use super::attach_existing_records_2::Supplier;
    use crate::models::Product;

    #[halogen::relation_manager(
        relationship = Supplier::products,
        record_title_attribute = Product::name
    )]
    impl halogen::RelationManagerHooks for ProductsRelationManager {
        //#region resources/managing-relationships/files
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                FileUpload::new(Product::manual)
                    .disk("public")
                    .directory("manuals")
                    .accepted_file_types(["application/pdf"]),
            ))
        }
        //#endregion resources/managing-relationships/files

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }

        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add::<AttachAction>()
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>()
        }
    }
}

pub mod create_in_a_slide_over {
    use halogen::Width;
    use halogen::action::CreateAction;
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        //#region resources/managing-relationships/slide-over
        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add_with::<CreateAction>(|create| {
                create.slide_over().modal_width(Width::Large)
            })
        }
        //#endregion resources/managing-relationships/slide-over

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).prefix("$").required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number).prefix("#"),
                TextColumn::new(Order::total).money("USD"),
            ))
        }
    }
}

pub mod arrange_count_managers {
    use halogen::form::{
        DateTimePicker, Form, FormData, Operation, Rule, Rules, TextInput,
    };
    use halogen::relation_manager::{RelationGroup, RelationManagers};
    use halogen::table::{Table, TextColumn};
    use halogen::{Badge, Icon, Notification, Status};

    use super::declare_register_manager::{
        CustomerResource, OrdersRelationManager as Orders,
    };
    use super::list_through_another_relation::ItemsRelationManager;
    use crate::models::{Customer, Order, OrderStatus, User};

    pub mod order {
        use super::*;

        //#region resources/managing-relationships/several
        fn relation_managers(
            managers: RelationManagers<CustomerResource>,
        ) -> RelationManagers<CustomerResource> {
            managers.add::<Orders>().add::<ItemsRelationManager>()
        }
        //#endregion resources/managing-relationships/several
    }

    pub mod loading {
        use super::*;

        //#region resources/managing-relationships/eager
        fn relation_managers(
            managers: RelationManagers<CustomerResource>,
        ) -> RelationManagers<CustomerResource> {
            managers
                .add_with::<Orders>(|orders| orders.eager())
                .add_with::<ItemsRelationManager>(|items| {
                    items.hidden_on(Operation::Edit)
                })
        }
        //#endregion resources/managing-relationships/eager
    }

    pub mod view_page {
        use super::*;

        //#region resources/managing-relationships/without-read-only
        fn relation_managers(
            managers: RelationManagers<CustomerResource>,
        ) -> RelationManagers<CustomerResource> {
            managers.add_with::<Orders>(|orders| orders.without_read_only())
        }
        //#endregion resources/managing-relationships/without-read-only
    }

    pub mod group {
        use super::*;

        //#region resources/managing-relationships/group
        fn relation_managers(
            managers: RelationManagers<CustomerResource>,
        ) -> RelationManagers<CustomerResource> {
            managers.group(
                RelationGroup::new("Sales")
                    .icon(Icon::ShoppingCart)
                    .add::<Orders>()
                    .add_with::<ItemsRelationManager>(|items| items.eager()),
            )
        }
        //#endregion resources/managing-relationships/group
    }

    pub mod form_tab {
        use super::*;

        //#region resources/managing-relationships/combine
        fn relation_managers(
            managers: RelationManagers<CustomerResource>,
        ) -> RelationManagers<CustomerResource> {
            managers.combine_with_form_tabs().add::<Orders>()
        }
        //#endregion resources/managing-relationships/combine
    }

    //#region resources/managing-relationships/title
    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number,
        title = "Purchases",
        icon = Icon::ShoppingBag
    )]
    //#endregion resources/managing-relationships/title
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        //#region resources/relation-managers/8
        async fn badge(customer: &Customer) -> laravel::Result<Option<Badge>> {
            let orders = customer.orders().count().await?;
            Ok((orders > 0).then(|| Badge::new(orders)))
        }
        //#endregion resources/relation-managers/8

        //#region resources/managing-relationships/visible
        fn is_visible(customer: &Customer, user: &User) -> bool {
            customer.deleted_at.is_none() || user.is_admin()
        }
        //#endregion resources/managing-relationships/visible

        //#region resources/managing-relationships/rules
        fn rules(_user: &User, _order: Option<&Order>) -> Rules<Order> {
            Rules::new().field(Order::number, [Rule::not_one_of(["TEST"])])
        }
        //#endregion resources/managing-relationships/rules

        //#region resources/managing-relationships/locked
        async fn form_locked(order: &Order, _user: &User) -> Option<String> {
            (order.status == OrderStatus::Delivered)
                .then(|| "This order was delivered, so it can't change.".to_owned())
        }
        //#endregion resources/managing-relationships/locked

        //#region resources/managing-relationships/hooks
        async fn mutate_before_create(
            data: &mut FormData<Order>,
            _input: &(),
            user: &User,
        ) -> laravel::Result<()> {
            data.insert(Order::user_id, user.id);
            Ok(())
        }

        fn created_notification(order: &Order) -> Option<Notification> {
            Some(
                Notification::new(format!("Order {} added", order.number))
                    .status(Status::Success),
            )
        }
        //#endregion resources/managing-relationships/hooks

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
}

pub mod count_nested_records {
    use halogen::Badge;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use super::declare_parent_relationship::{OrderItemPolicy, OrderResource};
    use crate::models::{Order, OrderItem, User};

    #[halogen::resource(
        model = OrderItem,
        policy = OrderItemPolicy,
        parent = OrderResource,
        parent_relationship = OrderItem::order
    )]
    impl halogen::ResourceHooks for OrderItemResource {
        //#region resources/nested-resources/badge
        async fn navigation_badge(
            _user: &User,
            order: &Order,
        ) -> laravel::Result<Option<Badge>> {
            let lines = order.items().count().await?;
            Ok((lines > 0).then(|| Badge::new(lines)))
        }
        //#endregion resources/nested-resources/badge

        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components([TextInput::new(OrderItem::quantity).required()])
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns([TextColumn::new(OrderItem::quantity)])
        }
    }
}

pub mod declare_parent_relationship {
    use halogen::relation_manager::RelationManagers;
    use halogen::{ResourcePage, SubNavigation};
    use laravel::auth::policy;

    use crate::models::{Order, OrderPolicy, User};

    //#region resources/relation-managers/nested-resources-1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{OrderItem, Product};

    #[halogen::resource(
        model = OrderItem,
        policy = OrderItemPolicy,
        parent = OrderResource,
        parent_relationship = OrderItem::order,
        navigation_label = "Items"
    )]
    impl halogen::ResourceHooks for OrderItemResource {
        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components((
                Select::relationship(OrderItem::product_id, Product::name)
                    .label("Product")
                    .searchable()
                    .required(),
                TextInput::new(OrderItem::quantity).required().min_value(1),
                TextInput::new(OrderItem::unit_price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
            ))
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns((
                TextColumn::relationship(OrderItem::product, Product::name)
                    .label("Product"),
                TextColumn::new(OrderItem::quantity).numeric(0),
                TextColumn::new(OrderItem::unit_price)
                    .label("Each")
                    .money("USD"),
            ))
        }
    }
    //#endregion resources/relation-managers/nested-resources-1

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }

        //#region resources/nested-resources/sub-navigation
        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().resource::<OrderItemResource>()
        }
        //#endregion resources/nested-resources/sub-navigation

        //#region resources/relation-managers/nested-resources-relation-manager
        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.resource::<OrderItemResource>()
        }
        //#endregion resources/relation-managers/nested-resources-relation-manager
    }

    pub mod configured {
        use halogen::form::Operation;

        use super::*;

        //#region resources/nested-resources/manager-options
        fn relation_managers(
            managers: RelationManagers<OrderResource>,
        ) -> RelationManagers<OrderResource> {
            managers.resource_with::<OrderItemResource>(|items| {
                items.eager().hidden_on(Operation::Edit)
            })
        }
        //#endregion resources/nested-resources/manager-options
    }

    //#region resources/nested-resources/url
    pub fn items_url(order: &Order) -> laravel::Result<String> {
        OrderItemResource::url(&order.number, ResourcePage::Index)
    }
    //#endregion resources/nested-resources/url

    /// The team changes an order's lines while it hasn't shipped.
    pub struct OrderItemPolicy;

    #[policy]
    impl OrderItemPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _item: &OrderItem) -> bool {
            true
        }

        pub fn delete(_user: &User, _item: &OrderItem) -> bool {
            true
        }
    }
}
