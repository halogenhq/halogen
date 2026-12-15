//! The samples of docs/rust/tutorial/view-page.md.

pub mod infolist_presents_order {
    //#region tutorial/view-page/1
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{ContainerSize, Flex, Form, Section, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }

        /// The View page reads the order as the form lays it out, beside where it is on
        /// its way, with what the customer ordered under it.
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components((Flex::new().from(ContainerSize::Xl3).schema((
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
                        .labels(OrderStatus::options())
                        .colors(OrderStatus::colors()),
                    TextEntry::new(Order::shipped_at)
                        .label("Shipped")
                        .since()
                        .placeholder("Not shipped"),
                )),
            )),))
        }
    }
    //#endregion tutorial/view-page/1
}

pub mod items_have_policy_resource {
    //#region tutorial/view-page/3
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

    /// The whole team keeps an order's lines, as it keeps the order. // [!code ++]
    pub struct OrderItemPolicy; // [!code ++]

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
    //#endregion tutorial/view-page/3
}

pub mod record_page_includes_lines_2 {
    //#region tutorial/view-page/6
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use crate::admin::relation_managers::ItemsRelationManager;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<ItemsRelationManager>()
        }
    }
    //#endregion tutorial/view-page/6
}

pub mod record_page_includes_lines_3 {
    use crate::admin::{dashboard, resources};
    //#region tutorial/view-page/7
    use halogen::form::FormDefaults;
    use halogen::{Colors, Icon, NavigationGroup, Panel};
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
            .colors(Colors::new().primary("#3654d5"))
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
    //#endregion tutorial/view-page/7
}
