//! The samples of docs/resources/global-search.md.

pub mod choose_searchable_columns {
    //#region resources/global-search/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name,
        globally_searchable_attributes = [Customer::name, Customer::email]
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).searchable()])
        }
    }
    //#endregion resources/global-search/1
}

pub mod match_related_values {
    //#region resources/global-search/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns([TextColumn::new(Order::number).searchable()])
                .filters([SelectFilter::relationship(Order::customer, Customer::name)])
        }
    }
    //#endregion resources/global-search/2
}

pub mod add_useful_result_details {
    use halogen::form::{Form, TextInput};
    use halogen::i18n::Label;
    use halogen::table::{Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
    )]
    impl halogen::ResourceHooks for OrderResource {
        //#region resources/global-search/4
        fn modify_global_search_query(
            query: Builder<Order>,
            _search: &str,
        ) -> Builder<Order> {
            query.with(Order::customer)
        }

        fn global_search_result_details(order: &Order) -> Vec<(Label, String)> {
            vec![
                ("Customer".into(), order.customer.name.clone()),
                ("Total".into(), format!("${}", order.total)),
            ]
        }
        //#endregion resources/global-search/4

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod change_titles_destinations {
    use crate::models::{Customer, Order, OrderPolicy};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
    )]
    impl halogen::ResourceHooks for OrderResource {
        //#region resources/global-search/5
        fn global_search_result_title(order: &Order) -> String {
            format!("Order #{}", order.number)
        }

        /// An order opens on the list, searched by its number, beside its row's actions.
        fn global_search_result_url(order: &Order) -> Option<String> {
            Some(format!("/admin/orders?search={}", order.number))
        }
        //#endregion resources/global-search/5
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod change_titles_destinations_2 {
    use halogen::action::UrlAction;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name,
        globally_searchable_attributes = [Customer::name, Customer::email]
    )]
    impl halogen::ResourceHooks for CustomerResource {
        //#region resources/global-search/6
        fn global_search_result_actions() -> Vec<UrlAction<Customer>> {
            vec![
                UrlAction::new("Email")
                    .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
                UrlAction::new("Orders")
                    .url_with(|customer: &Customer| {
                        format!("/admin/orders?filter[customer]={}", customer.id)
                    })
                    .open_url_in_new_tab(),
            ]
        }
        //#endregion resources/global-search/6

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).searchable()])
        }
    }
}

pub mod match_whole_phrase {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    //#region resources/global-search/whole-phrase
    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name,
        globally_searchable_attributes = [Product::name, Product::sku],
        split_global_search_terms = false
    )]
    //#endregion resources/global-search/whole-phrase
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod limit_order_results {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    //#region resources/global-search/7
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)],
        global_search_results_limit = 5,
        global_search_sort = 1
    )]
    //#endregion resources/global-search/7
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod rank_order_results {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    //#region resources/global-search/ranking
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)],
        rank_global_search_results
    )]
    //#endregion resources/global-search/ranking
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod search_own_sources_2 {
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::search::Handbook;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/global-search/10
            .global_search_provider(Handbook)
        //#endregion resources/global-search/10
    }
}

pub mod configure_request_behaviour {
    use std::time::Duration;

    use halogen::{Key, KeyBinding, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/global-search/11
            .global_search_debounce(Duration::from_millis(300))
            .global_search_key_bindings([
                KeyBinding::primary(Key::K),
                KeyBinding::primary(Key::Slash),
            ])
        //#endregion resources/global-search/11
    }
}

pub mod turn_search_off {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/global-search/off
            .without_global_search()
        //#endregion resources/global-search/off
    }
}

pub mod include_nested_records {
    //#region resources/global-search/12
    use halogen::form::{Form, TextInput};
    use halogen::i18n::Label;
    use halogen::table::{Table, TextColumn};
    use laravel::db::Builder;

    use crate::admin::resources::OrderResource;
    use crate::models::{OrderItem, OrderItemPolicy, Product};

    #[halogen::resource(
        model = OrderItem,
        policy = OrderItemPolicy,
        parent = OrderResource,
        parent_relationship = OrderItem::order,
        navigation_label = "Items",
        globally_searchable_attributes = [(OrderItem::product, Product::name)]
    )]
    impl halogen::ResourceHooks for OrderItemResource {
        fn modify_global_search_query(
            query: Builder<OrderItem>,
            _search: &str,
        ) -> Builder<OrderItem> {
            query.with(OrderItem::product)
        }

        fn global_search_result_title(item: &OrderItem) -> String {
            item.product.name.clone()
        }

        fn global_search_result_details(item: &OrderItem) -> Vec<(Label, String)> {
            vec![("Order".into(), format!("#{}", item.order.number))]
        }

        fn form(form: Form<OrderItem>) -> Form<OrderItem> {
            form.components([TextInput::new(OrderItem::quantity).required().min_value(1)])
        }

        fn table(table: Table<OrderItem>) -> Table<OrderItem> {
            table.columns([TextColumn::relationship(OrderItem::product, Product::name)
                .label("Product")])
        }
    }
    //#endregion resources/global-search/12
}
