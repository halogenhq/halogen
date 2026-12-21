//! The samples of docs/rust/resources/view-page.md.

pub mod build_read_only_summary {
    //#region resources/view-page/1
    use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Customer, Order, OrderItem, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.columns(2).components((
                TextEntry::relationship(Order::customer, Customer::name)
                    .label("Customer"),
                TextEntry::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
                TextEntry::new(Order::total).money("USD"),
                TextEntry::new(Order::placed_at).label("Placed").date_time(),
                TextEntry::new(Order::shipping_country).label("Ships to"),
                TextEntry::new(Order::shipped_at)
                    .date_time()
                    .placeholder("Not shipped yet"),
                RepeatableEntry::relationship(Order::items)
                    .label("Items")
                    .grid(2)
                    .schema((
                        TextEntry::new(OrderItem::quantity),
                        TextEntry::new(OrderItem::unit_price)
                            .label("Each")
                            .money("USD"),
                    ))
                    .column_span_full(),
                TextEntry::new(Order::notes)
                    .placeholder("No notes")
                    .column_span_full(),
            ))
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/view-page/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod separate_reading_editing {
    //#region resources/view-page/2
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn view(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(user: &User, order: &Order) -> bool {
            user.is_admin() || order.status.is_open()
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }
    }
    //#endregion resources/view-page/2
}

pub mod separate_reading_editing_2 {
    use crate::models::User;
    use laravel::auth::policy;
    pub struct OrderPolicy;
    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn view(_user: &User, _order: &Order) -> bool {
            true
        }
        pub fn create(_user: &User) -> bool {
            true
        }
        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }
        pub fn delete(_user: &User, _order: &Order) -> bool {
            true
        }
    }
    //#region resources/view-page/3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::Order;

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
    }
    //#endregion resources/view-page/3

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod place_record_operations_header {
    //#region resources/view-page/4
    use halogen::Icon;
    use halogen::action::{Actions, EditAction, UrlAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add_url(packing_slip()).add::<EditAction>()
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }

    /// The order's packing slip, which the store's site renders for printing.
    pub fn packing_slip() -> UrlAction<Order> {
        UrlAction::new("Packing slip")
            .icon(Icon::Printer)
            .url_with(|order: &Order| format!("/orders/{}/packing-slip", order.number))
            .open_url_in_new_tab()
    }
    //#endregion resources/view-page/4

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod read_without_leaving_list {
    //#region resources/view-page/5
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required().max_length(255),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name).searchable(),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add_with::<ViewAction>(|definition| definition.in_modal())
                    .add::<EditAction>()
                    .add::<DeleteAction>(),
            )
        }
    }
    //#endregion resources/view-page/5
}

pub mod customers_without_neighbours {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    //#region resources/view-page/without-record-navigation
    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        without_record_navigation,
        record_title_attribute = Customer::name
    )]
    //#endregion resources/view-page/without-record-navigation
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
}
