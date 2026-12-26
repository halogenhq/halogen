//! The samples of docs/tutorial/customers-and-orders.md.

pub mod relation_graph_has_typed {
    //#region getting-started/tutorial-orders/3
    use laravel::auth::{Access, policy};
    use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::time::{Timestamp, ToSpan};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, Product, User};

    /// Where an order is on its way to the customer. Its label, color and icon are the
    /// same in the list's tabs and badges, the form's buttons and the dashboard.
    #[derive(
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq,
        Serialize,
        Deserialize,
        laravel::Enum,
        halogen::HasLabel,
        halogen::HasColor,
        halogen::HasIcon,
        halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum OrderStatus {
        /// Placed, and waiting for its payment to clear.
        #[color(Warning)]
        #[icon(Clock)]
        Pending,
        /// Paid, and being packed.
        #[color(Info)]
        #[icon(Package)]
        Processing,
        #[color(Primary)]
        #[icon(Truck)]
        Shipped,
        #[color(Success)]
        #[icon(PackageCheck)]
        Delivered,
        #[color(Danger)]
        #[icon(CircleX)]
        Cancelled,
    }

    impl OrderStatus {
        /// Whether the order still waits to leave the warehouse.
        pub fn is_open(self) -> bool {
            matches!(self, OrderStatus::Pending | OrderStatus::Processing)
        }
    }

    /// A customer's order, found by its number in URLs, as in `/admin/orders/10263/edit`.
    #[model(route_key = "number")]
    pub struct Order {
        pub id: i64,
        pub customer_id: i64,
        pub number: String,
        #[default]
        pub status: OrderStatus,
        /// What the customer paid, shipping included.
        pub total: Decimal,
        /// The country the order ships to.
        pub shipping_country: String,
        pub notes: Option<String>,
        pub placed_at: Timestamp,
        pub shipped_at: Option<Timestamp>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub customer: BelongsTo<Customer>,
        #[has_many]
        pub items: HasMany<OrderItem>,
    }

    /// A line of an order: a product, how many of it, and the price the customer paid for
    /// each.
    #[model]
    pub struct OrderItem {
        pub id: i64,
        pub order_id: i64,
        pub product_id: i64,
        pub quantity: i32,
        pub unit_price: Decimal,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub order: BelongsTo<Order>,
        #[belongs_to]
        pub product: BelongsTo<Product>,
    }

    /// The whole team takes and ships orders, and only an admin deletes one.
    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }
    }

    #[factory(Order)]
    pub struct OrderFactory;

    /// A pending order, placed in the last month.
    impl OrderFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
            create!(Order {
                customer: Customer::factory(),
                number: fake.unique().number(10_000..=99_999).to_string(),
                total: fake.decimal(10..=900, 2),
                shipping_country: fake.country(),
                placed_at: fake.past(30.days()),
            })
        }
    }
    //#endregion getting-started/tutorial-orders/3
}

pub mod relation_graph_has_typed_2 {
    //#region getting-started/tutorial-orders/4
    use laravel::auth::{Access, policy};
    use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
    use laravel::time::Timestamp;

    use crate::models::{Order, User};

    /// Someone who buys from the shop.
    #[model]
    pub struct Customer {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub phone: Option<String>,
        pub country: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[has_many]
        pub orders: HasMany<Order>,
    }

    /// The whole team looks after the customers, and only an admin deletes one.
    pub struct CustomerPolicy;

    #[policy]
    impl CustomerPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _customer: &Customer) -> bool {
            true
        }

        pub fn delete(user: &User, _customer: &Customer) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes a customer.")
            }
        }
    }

    #[factory(Customer)]
    pub struct CustomerFactory;

    impl CustomerFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
            create!(Customer {
                name: fake.name(),
                email: fake.unique().email(),
                country: "United States",
            })
        }
    }
    //#endregion getting-started/tutorial-orders/4
}

pub mod relation_graph_has_typed_3 {
    use laravel::db::Json;
    use laravel::model::{BelongsTo, HasMany, model};
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

    use crate::models::{Category, OrderItem, ProductStatus};

    //#region getting-started/tutorial-orders/5
    /// Something the shop sells, found by its slug in URLs, as in
    /// `/admin/products/aria-headphones/edit`.
    #[model(route_key = "slug")]
    pub struct Product {
        pub id: i64,
        pub category_id: i64,
        pub name: String,
        pub slug: String,
        /// The stock-keeping unit that the warehouse labels the product with.
        pub sku: String,
        /// The store page's description, as HTML.
        pub description: Option<String>,
        pub price: Decimal,
        /// The units on the shelf.
        #[default]
        pub stock: i32,
        #[default]
        pub status: ProductStatus,
        /// Shown on the store's home page.
        #[default]
        pub featured: bool,
        /// The paths of the product's photos on the `public` disk, the first of them its
        /// cover.
        pub images: Option<Json<Vec<String>>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub category: BelongsTo<Category>,
        #[has_many]
        pub order_items: HasMany<OrderItem>,
    }
    //#endregion getting-started/tutorial-orders/5
}

pub mod panel_shows_customer_choices {
    //#region getting-started/tutorial-orders/7
    use halogen::form::{
        ContainerSize, DateTimePicker, Flex, Form, Section, Select, TextInput, Textarea,
        ToggleButtons,
    };
    use halogen::table::{SortDirection, Tab, Table, TextColumn};
    use halogen::{Color, Icon};

    use crate::admin::Department;
    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

    /// The customers' orders, newest first, which the team ships from the list.
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        navigation_icon = Icon::ShoppingCart,
        navigation_group = Department::Sales,
        navigation_sort = 1,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// The order beside an aside that keeps where it is on its way in view.
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([Flex::new().from(ContainerSize::Xl3).schema((
                Section::new("Order").columns(2).schema((
                    TextInput::new(Order::number)
                        .prefix("#")
                        .required()
                        .max_length(20)
                        .unique(),
                    Select::relationship(Order::customer_id, Customer::name)
                        .label("Customer")
                        .searchable()
                        .required(),
                    TextInput::new(Order::total)
                        .prefix("$")
                        .required()
                        .min_value(0.0),
                    TextInput::new(Order::shipping_country)
                        .required()
                        .max_length(100),
                    DateTimePicker::new(Order::placed_at).required(),
                    Textarea::new(Order::notes).rows(3).column_span_full(),
                )),
                Section::new("Status").without_grow().schema((
                    ToggleButtons::new(Order::status)
                        .enum_options()
                        .enum_colors()
                        .enum_icons()
                        .default(OrderStatus::Pending)
                        .columns(1),
                    DateTimePicker::new(Order::shipped_at),
                )),
            ))])
        }

        /// The team works through the orders by status, from the tabs, and finds one by
        /// its number or its customer's name.
        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number)
                        .label("Order")
                        .prefix("#")
                        .sortable()
                        .searchable(),
                    TextColumn::relationship(Order::customer, Customer::name)
                        .label("Customer")
                        .description(Order::shipping_country)
                        .sortable()
                        .searchable(),
                    TextColumn::new(Order::status)
                        .badge()
                        .enum_labels()
                        .enum_colors()
                        .enum_icons()
                        .sortable(),
                    TextColumn::count(Order::items).label("Items"),
                    TextColumn::new(Order::total).money("USD").sortable(),
                    TextColumn::new(Order::placed_at)
                        .label("Placed")
                        .date_time()
                        .sortable(),
                ))
                .tabs([
                    Tab::new("all"),
                    Tab::new("pending")
                        .icon(Icon::Clock)
                        .filter(Order::status, OrderStatus::Pending)
                        .badge_count()
                        .badge_color(Color::Warning),
                    Tab::new("processing")
                        .icon(Icon::Package)
                        .filter(Order::status, OrderStatus::Processing)
                        .badge_count()
                        .badge_color(Color::Info),
                    Tab::new("shipped")
                        .icon(Icon::Truck)
                        .filter(Order::status, OrderStatus::Shipped),
                    Tab::new("delivered")
                        .icon(Icon::PackageCheck)
                        .filter(Order::status, OrderStatus::Delivered),
                    Tab::new("cancelled")
                        .icon(Icon::CircleX)
                        .filter(Order::status, OrderStatus::Cancelled),
                ])
                .search_placeholder("Search by order number or customer")
                .default_sort(Order::placed_at, SortDirection::Desc)
        }
    }
    //#endregion getting-started/tutorial-orders/7
}

pub mod panel_shows_customer_choices_2 {
    //#region getting-started/tutorial-orders/8
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::models::{Customer, CustomerPolicy};

    /// The people who buy from the shop, with how many orders each has placed.
    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        navigation_icon = Icon::Users,
        navigation_group = Department::Sales,
        navigation_sort = 2,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .sortable()
                    .searchable(),
                TextColumn::new(Customer::country).sortable(),
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .sortable(),
                TextColumn::new(Customer::created_at)
                    .label("Customer since")
                    .date()
                    .sortable(),
            ))
        }
    }
    //#endregion getting-started/tutorial-orders/8
}

pub mod panel_shows_customer_choices_3 {
    use crate::admin::{dashboard, resources};
    //#region getting-started/tutorial-orders/9
    use halogen::form::FormDefaults;
    use halogen::{Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            // Orders are placed and shipped to the minute.
            .form_defaults(FormDefaults::new().without_seconds())
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::OrderResource>()
            .resource::<resources::CustomerResource>()
            .resource::<resources::ProductResource>()
            .resource::<resources::CategoryResource>()
    }
    //#endregion getting-started/tutorial-orders/9
}

pub mod customers_have_model_contact_2 {
    //#region getting-started/tutorial-orders/customers-2
    use laravel::auth::{Access, policy};
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::time::Timestamp;

    use crate::models::User;

    /// Someone who buys from the shop.
    #[model]
    pub struct Customer {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub phone: Option<String>,
        pub country: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    /// The whole team looks after the customers, and only an admin deletes one.
    pub struct CustomerPolicy;

    #[policy]
    impl CustomerPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _customer: &Customer) -> bool {
            true
        }

        pub fn delete(user: &User, _customer: &Customer) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes a customer.")
            }
        }
    }

    #[factory(Customer)]
    pub struct CustomerFactory;

    impl CustomerFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
            create!(Customer {
                name: fake.name(),
                email: fake.unique().email(),
                country: "United States",
            })
        }
    }
    //#endregion getting-started/tutorial-orders/customers-2
}

pub mod team_has_customer_form {
    //#region getting-started/tutorial-orders/customers-3
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::models::{Customer, CustomerPolicy};

    /// The people who buy from the shop and their contact details.
    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        navigation_icon = Icon::Users,
        navigation_group = Department::Sales,
        navigation_sort = 2,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .sortable()
                    .searchable(),
                TextColumn::new(Customer::country).sortable(),
                TextColumn::new(Customer::created_at)
                    .label("Customer since")
                    .date()
                    .sortable(),
            ))
        }
    }
    //#endregion getting-started/tutorial-orders/customers-3
}

pub mod customers_appear_under_sales {
    use crate::admin::{dashboard, resources};
    //#region getting-started/tutorial-orders/customers-4
    use halogen::form::FormDefaults;
    use halogen::{Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            // Orders are placed and shipped to the minute.
            .form_defaults(FormDefaults::new().without_seconds())
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::CustomerResource>()
            .resource::<resources::ProductResource>()
            .resource::<resources::CategoryResource>()
    }
    //#endregion getting-started/tutorial-orders/customers-4
}

pub mod infolist_presents_order {
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{ContainerSize, Flex, Form, Section, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }

        //#region getting-started/tutorial-orders/view-page-1
        /// The View page reads the order as the form lays it out, beside where it is on
        /// its way, with what the customer ordered under it.
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([Flex::new().from(ContainerSize::Xl3).schema((
                Section::new("Order").columns(2).schema((
                    TextEntry::new(Order::number).prefix("#"),
                    TextEntry::relationship(Order::customer, Customer::name)
                        .label("Customer"),
                    TextEntry::new(Order::total).money("USD"),
                    TextEntry::new(Order::shipping_country),
                    TextEntry::new(Order::placed_at).label("Placed").date_time(),
                    TextEntry::new(Order::notes)
                        .placeholder("No notes")
                        .column_span_full(),
                )),
                Section::new("Status").without_grow().schema((
                    TextEntry::new(Order::status)
                        .badge()
                        .enum_labels()
                        .enum_colors(),
                    TextEntry::new(Order::shipped_at)
                        .label("Shipped")
                        .since()
                        .placeholder("Not shipped"),
                )),
            ))])
        }
        //#endregion getting-started/tutorial-orders/view-page-1

        //#region getting-started/tutorial-orders/view-page-2
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<ViewAction>()
                    .add::<EditAction>()
                    .add::<DeleteAction>(),
            )
        }
        //#endregion getting-started/tutorial-orders/view-page-2
    }
}

pub mod items_have_policy_resource {
    //#region getting-started/tutorial-orders/view-page-3
    use laravel::auth::policy;
    use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

    use crate::models::{Order, Product, User};

    /// A line of an order: a product, how many of it, and the price the customer paid for
    /// each.
    #[model]
    pub struct OrderItem {
        pub id: i64,
        pub order_id: i64,
        pub product_id: i64,
        pub quantity: i32,
        pub unit_price: Decimal,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub order: BelongsTo<Order>,
        #[belongs_to]
        pub product: BelongsTo<Product>,
    }

    /// The whole team keeps an order's lines, as it keeps the order.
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

    #[factory(OrderItem)]
    pub struct OrderItemFactory;

    /// One unit of a product, at its price, on a pending order.
    impl OrderItemFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<OrderItem> {
            create!(OrderItem {
                order: Order::factory(),
                product: Product::factory(),
                quantity: 1,
                unit_price: fake.decimal(5..=500, 2),
            })
        }
    }
    //#endregion getting-started/tutorial-orders/view-page-3
}

pub mod record_page_includes_lines_2 {
    //#region getting-started/tutorial-orders/view-page-6
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use crate::admin::relation_managers::ItemsRelationManager;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<ItemsRelationManager>()
        }
    }
    //#endregion getting-started/tutorial-orders/view-page-6
}

pub mod record_page_includes_lines_3 {
    use crate::admin::{dashboard, resources};
    //#region getting-started/tutorial-orders/view-page-7
    use halogen::form::FormDefaults;
    use halogen::{Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            // Orders are placed and shipped to the minute.
            .form_defaults(FormDefaults::new().without_seconds())
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::OrderResource>()
            .resource::<resources::CustomerResource>()
            .resource::<resources::ProductResource>()
            .resource::<resources::CategoryResource>()
            .resource::<resources::OrderItemResource>()
    }
    //#endregion getting-started/tutorial-orders/view-page-7
}

pub mod total_follows_items {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::numeric::Decimal;

    use crate::models::{Order, OrderItem, User};

    //#region getting-started/tutorial-orders/view-page-8
    pub async fn update_total(item: &OrderItem) -> laravel::Result<()> {
        let mut order = Order::find_or_fail(item.order_id).await?;
        let total = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .get()
            .await?
            .iter()
            .fold(Decimal::from(0), |total, item| {
                total + &item.unit_price * Decimal::from(item.quantity)
            });
        order.update().total(total).await?;

        Ok(())
    }
    //#endregion getting-started/tutorial-orders/view-page-8

    #[halogen::relation_manager(relationship = Order::items)]
    impl halogen::RelationManagerHooks for ItemsRelationManager {
        //#region getting-started/tutorial-orders/view-page-9
        async fn after_create(
            item: &OrderItem,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            update_total(item).await
        }

        async fn after_save(
            item: &OrderItem,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            update_total(item).await
        }

        async fn after_delete(item: &OrderItem, _user: &User) -> laravel::Result<()> {
            update_total(item).await
        }
        //#endregion getting-started/tutorial-orders/view-page-9

        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components((
                TextInput::new(OrderItem::product_id).required(),
                TextInput::new(OrderItem::quantity).required(),
                TextInput::new(OrderItem::unit_price).required(),
            ))
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns([TextColumn::new(OrderItem::quantity)])
        }
    }
}

pub mod items_keep_their_order {
    use halogen::form::{Form, Operation, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use super::total_follows_items::update_total;
    use crate::models::{Order, OrderItem, OrderItemPolicy, User};

    #[halogen::resource(model = OrderItem, policy = OrderItemPolicy, navigation = false)]
    impl halogen::ResourceHooks for OrderItemResource {
        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components((
                //#region getting-started/tutorial-orders/view-page-10
                Select::relationship(OrderItem::order_id, Order::number)
                    .label("Order")
                    .searchable()
                    .required()
                    .disabled_on(Operation::Edit),
                //#endregion getting-started/tutorial-orders/view-page-10
                TextInput::new(OrderItem::product_id).required(),
                TextInput::new(OrderItem::quantity).required(),
                TextInput::new(OrderItem::unit_price).required(),
            ))
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns([TextColumn::new(OrderItem::quantity)])
        }

        async fn after_create(
            item: &OrderItem,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            update_total(item).await
        }

        async fn after_save(
            item: &OrderItem,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            update_total(item).await
        }

        async fn after_delete(item: &OrderItem, _user: &User) -> laravel::Result<()> {
            update_total(item).await
        }
    }
}
