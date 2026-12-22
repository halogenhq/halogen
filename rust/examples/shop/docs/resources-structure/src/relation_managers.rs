//! The samples of docs/resources/managing-relationships.md.

pub mod declare_register_manager {
    //#region resources/relation-managers/3
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions, Icon};

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus};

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
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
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
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<OrdersRelationManager>()
        }
    }
    //#endregion resources/relation-managers/3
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
    use halogen::relation_manager::{HeaderActions, RelationManagers};
    use halogen::table::{IconColumn, Table, TextColumn};

    use crate::models::Product;

    #[halogen::relation_manager(
        relationship = Supplier::products,
        record_title_attribute = Product::name
    )]
    impl halogen::RelationManagerHooks for ProductsRelationManager {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .searchable(),
                TextColumn::new(Product::stock).numeric(0),
                IconColumn::join_row(Supply::preferred).boolean(),
                TextColumn::join_row(Supply::lead_time_days).suffix(" days"),
            ))
        }

        /// The team knows a product by its SKU as often as by its name.
        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add_with::<AttachAction>(|attach| {
                attach
                    .preload()
                    .search_columns([Product::sku, Product::name])
            })
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<DetachAction>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<DetachBulkAction>()
        }
    }

    #[halogen::resource(
        model = Supplier,
        policy = SupplierPolicy,
        record_title_attribute = Supplier::name
    )]
    impl halogen::ResourceHooks for SupplierResource {
        fn form(form: Form<Supplier>) -> Form<Supplier> {
            form.components((TextInput::new(Supplier::name).required().max_length(255),))
        }

        fn table(table: Table<Supplier>) -> Table<Supplier> {
            table.columns((TextColumn::new(Supplier::name).searchable(),))
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<ProductsRelationManager>()
        }
    }
    //#endregion resources/relation-managers/5
}

pub mod pick_from_table {
    use halogen::action::AttachAction;
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::HeaderActions;
    use halogen::table::{Table, TextColumn};

    use super::attach_existing_records_2::Supplier;
    use crate::models::Product;

    #[halogen::relation_manager(
        relationship = Supplier::products,
        record_title_attribute = Product::name
    )]
    impl halogen::RelationManagerHooks for ProductsRelationManager {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }

        //#region resources/relation-managers/6
        fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
            actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
        }
        //#endregion resources/relation-managers/6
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
            form.components((Textarea::new(Note::body).required().max_length(2000),))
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
            form.components(
                (TextInput::new(OrderItem::quantity).required().min_value(1),),
            )
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns((
                TextColumn::relationship(OrderItem::product, Product::name).searchable(),
                TextColumn::relationship(OrderItem::order, Order::number).prefix("#"),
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

pub mod run_application_actions {
    //#region resources/relation-managers/7
    use halogen::action::{Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Customer, Order, OrderPolicy, OrderStatus, User};

    #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions
                .add::<MarkAsShipped>()
                .add::<EditAction>()
                .add::<DeleteAction>()
        }
    }
    impl Action<OrdersRelationManager> for MarkAsShipped {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.icon(Icon::Truck)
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
    //#endregion resources/relation-managers/7
}

pub mod arrange_count_managers {
    //#region resources/relation-managers/8
    use halogen::Badge;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        async fn badge(customer: &Customer) -> laravel::Result<Option<Badge>> {
            let orders = customer.orders().count().await?;
            Ok((orders > 0).then(|| Badge::new(orders)))
        }
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion resources/relation-managers/8
}

pub mod declare_parent_relationship {
    //#region resources/relation-managers/nested-resources-1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Badge, SubNavigation};
    use laravel::auth::policy;

    use crate::models::{Order, OrderItem, OrderPolicy, Product, User};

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

        /// An order's pages: the order, its editing, and its lines.
        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().resource::<OrderItemResource>()
        }
    }

    /// The lines of an order, under the order's URL and breadcrumbs.
    #[halogen::resource(
        model = OrderItem,
        policy = OrderItemPolicy,
        parent = OrderResource,
        parent_relationship = OrderItem::order,
        navigation_label = "Items"
    )]
    impl halogen::ResourceHooks for OrderItemResource {
        /// The order's lines, counted on its Items item.
        async fn navigation_badge(
            _user: &User,
            order: &Order,
        ) -> laravel::Result<Option<Badge>> {
            let lines = order.items().count().await?;
            Ok((lines > 0).then(|| Badge::new(lines)))
        }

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
    //#endregion resources/relation-managers/nested-resources-1
}

pub mod list_in_a_manager {
    use halogen::form::{Form, Select, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use super::declare_parent_relationship::OrderItemPolicy;
    use crate::models::{Order, OrderItem, OrderPolicy, Product};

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

        //#region resources/relation-managers/nested-resources-relation-manager
        /// The order's lines under its form and its details, as its Items page lists them.
        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.resource::<OrderItemResource>()
        }
        //#endregion resources/relation-managers/nested-resources-relation-manager
    }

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
                    .required(),
                TextInput::new(OrderItem::quantity).required().min_value(1),
                TextInput::new(OrderItem::unit_price)
                    .required()
                    .min_value(0.0),
            ))
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns((
                TextColumn::relationship(OrderItem::product, Product::name)
                    .label("Product"),
                TextColumn::new(OrderItem::quantity).numeric(0),
            ))
        }
    }
}
