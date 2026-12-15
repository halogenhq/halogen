//! The samples of docs/rust/resources/nested-resources.md.

pub mod declare_parent_relationship {
    //#region resources/nested-resources/1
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
    //#endregion resources/nested-resources/1
}
