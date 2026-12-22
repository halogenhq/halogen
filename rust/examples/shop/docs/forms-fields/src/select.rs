//! The samples of docs/forms/select.md.

pub mod usage {
    //#region forms/select/1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasDescription, HasOptions};

    use crate::models::{Customer, CustomerPolicy, Newsletter};

    /// The countries the shop ships to.
    const COUNTRIES: [&str; 5] = [
        "Canada",
        "France",
        "Germany",
        "United Kingdom",
        "United States",
    ];

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                Select::new(Customer::country)
                    .options(COUNTRIES.map(|country| (country, country)))
                    .searchable()
                    .required(),
                Select::new(Customer::newsletters)
                    .options(Newsletter::options())
                    .descriptions(Newsletter::descriptions())
                    .multiple(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/select/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod options_1 {
    use crate::models::{Order, OrderStatus};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/3
            Select::new(Order::status).options([
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Processing, "Being packed"),
                (OrderStatus::Shipped, "With the carrier"),
            ]),
            //#endregion forms/select/3
        ))
    }
}

pub mod enum_options {
    use crate::models::Order;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/4
            Select::new(Order::status).enum_options(),
            //#endregion forms/select/4
        ))
    }
}

pub mod option_groups {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/5
            Select::new(Customer::country).option_groups([
                (
                    "North America",
                    vec![("Canada", "Canada"), ("United States", "United States")],
                ),
                ("Europe", vec![("France", "France"), ("Germany", "Germany")]),
            ]),
            //#endregion forms/select/5
        ))
    }
}

pub mod boolean {
    use crate::models::Product;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/select/6
            Select::new(Product::featured).boolean(),
            //#endregion forms/select/6
        ))
    }
}

pub mod time_zone {
    use crate::models::User;
    use halogen::form::{Form, Select};
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            //#region forms/select/time-zone
            Select::time_zone(User::timezone),
            //#endregion forms/select/time-zone
        ))
    }
}

pub mod country {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/country
            Select::country(Customer::country).required(),
            //#endregion forms/select/country
        ))
    }
}

pub mod only {
    use crate::models::User;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<User>) -> Form<User> {
        form.components((
            //#region forms/select/only
            Select::language(User::locale).only(["en", "es"]),
            //#endregion forms/select/only
        ))
    }
}

pub mod preferred {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/preferred
            Select::country(Customer::country).preferred(["US", "GB"]),
            //#endregion forms/select/preferred
        ))
    }
}

pub mod search_results {
    //#region forms/select/7
    use halogen::form::{Form, Select};

    use crate::models::Order;

    /// The countries the shop ships to, by name.
    const COUNTRIES: [&str; 8] = [
        "Australia",
        "Canada",
        "France",
        "Germany",
        "Japan",
        "Spain",
        "United Kingdom",
        "United States",
    ];

    /// The first 50 countries whose name holds `search`.
    async fn countries_matching(
        search: String,
    ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
        let search = search.to_lowercase();
        Ok(COUNTRIES
            .into_iter()
            .filter(|country| country.to_lowercase().contains(&search))
            .take(50)
            .map(|country| (country, country))
            .collect())
    }

    /// The label of a country the shop ships to, and `None` for any other.
    async fn shipping_country(country: String) -> laravel::Result<Option<String>> {
        Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::shipping_country)
            .search_results_with(countries_matching)
            .option_label_with(shipping_country),))
    }
    //#endregion forms/select/7

    fn messages(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/messages
            Select::new(Order::shipping_country)
                .search_results_with(countries_matching)
                .option_label_with(shipping_country)
                .search_prompt("Type the name of a country.")
                .searching_message("Looking for countries...")
                .no_search_results_message("We don't ship there yet."),
            //#endregion forms/select/messages
        ))
    }
}

pub mod option_label {
    //#region forms/select/8
    use halogen::form::{Form, Select};

    use crate::models::Order;

    const COUNTRIES: [&str; 2] = ["Canada", "United States"];
    async fn countries_matching(
        search: String,
    ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
        let search = search.to_lowercase();
        Ok(COUNTRIES
            .into_iter()
            .filter(|country| country.to_lowercase().contains(&search))
            .map(|country| (country, country))
            .collect())
    }
    /// The country in capitals, as the carrier's labels print it.
    async fn carrier_label(country: String) -> laravel::Result<Option<String>> {
        Ok(COUNTRIES
            .contains(&country.as_str())
            .then(|| country.to_uppercase()))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::shipping_country)
            .search_results_with(countries_matching)
            .option_label_with(carrier_label),))
    }
    //#endregion forms/select/8
}

pub mod default {
    use crate::models::{Customer, Newsletter};
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/9
            Select::new(Customer::newsletters)
                .enum_options()
                .multiple()
                .default([Newsletter::NewArrivals]),
            //#endregion forms/select/9
        ))
    }
}

pub mod default_2 {
    use crate::models::{Order, OrderStatus, User};
    use halogen::form::{Form, Select};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/10
            // Admins enter the orders that a customer pays by invoice, already paid.
            Select::new(Order::status)
                .enum_options()
                .default_with(|user: &User| {
                    if user.is_admin() {
                        OrderStatus::Processing
                    } else {
                        OrderStatus::Pending
                    }
                }),
            //#endregion forms/select/10
        ))
    }
}

pub mod multiple {
    //#region forms/select/11
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Select::new(Customer::newsletters).enum_options().multiple(),))
    }
    //#endregion forms/select/11
}

pub mod max_items {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/12
            Select::new(Customer::newsletters)
                .enum_options()
                .min_items(1)
                .max_items(2),
            //#endregion forms/select/12
        ))
    }
}

pub mod reorderable {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/13
            // The customer's welcome email leads with the first newsletter.
            Select::new(Customer::newsletters)
                .enum_options()
                .multiple()
                .reorderable(),
            //#endregion forms/select/13
        ))
    }
}

pub mod searchable {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    const COUNTRIES: [&str; 2] = ["Canada", "United States"];
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/14
            Select::new(Customer::country)
                .options(COUNTRIES.map(|country| (country, country)))
                .searchable(),
            //#endregion forms/select/14
        ))
    }
}

pub mod search_debounce {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    use std::time::Duration;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/15
            Select::relationship(Order::customer_id, Customer::name)
                .search_debounce(Duration::from_millis(500)),
            //#endregion forms/select/15
        ))
    }
}

pub mod descriptions {
    use crate::models::{Customer, Newsletter};
    use halogen::HasDescription;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/16
            Select::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions()),
            //#endregion forms/select/16
        ))
    }
}

pub mod icons {
    //#region forms/select/17
    use halogen::HasIcon;
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::status)
            .enum_options()
            .icons(OrderStatus::icons()),))
    }
    //#endregion forms/select/17
}

pub mod disabled_options {
    use crate::models::Order;
    use halogen::form::{Form, Select};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/18
            // The carrier's tracking marks an order delivered, never the team.
            Select::new(Order::status)
                .enum_options()
                .disabled_options_with(|status: &str| status == "delivered"),
            //#endregion forms/select/18
        ))
    }
}

pub mod no_search_results_message {
    use crate::models::{Customer, Order};
    use halogen::form::{Form, Select};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/select/19
            Select::relationship(Order::customer_id, Customer::name)
                .no_search_results_message(
                    "No customer by that name. Add them from Customers first.",
                ),
            //#endregion forms/select/19
        ))
    }
}

pub mod position {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    use halogen::schema::SelectPosition;
    const COUNTRIES: [&str; 2] = ["Canada", "United States"];
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/20
            Select::new(Customer::country)
                .options(COUNTRIES.map(|country| (country, country)))
                .position(SelectPosition::Top),
            //#endregion forms/select/20
        ))
    }
}

pub mod prefix {
    //#region forms/select/21
    use halogen::form::*;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((Select::new(Customer::discount)
            .options([(0, "0"), (5, "5"), (10, "10"), (15, "15")])
            .prefix("Discount"),))
    }
    //#endregion forms/select/21
}

pub mod suffix {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/22
            Select::new(Customer::discount)
                .options([(0, "0"), (5, "5"), (10, "10"), (15, "15")])
                .suffix("% off"),
            //#endregion forms/select/22
        ))
    }
}

pub mod prefix_icon {
    //#region forms/select/23
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::status)
            .enum_options()
            .prefix_icon(halogen::Icon::Truck),))
    }
    //#endregion forms/select/23
}

pub mod suffix_icon {
    //#region forms/select/24
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::status)
            .enum_options()
            .suffix_icon(halogen::Icon::Truck),))
    }
    //#endregion forms/select/24
}

pub mod no_options_message {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    async fn regions(
        _country: String,
    ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
        Ok(Vec::new())
    }
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/no-options-message
            Select::new(Customer::region)
                .options_with(Customer::country, regions)
                .loading_message("Loading the regions...")
                .no_options_message("Addresses in this country have no region."),
            //#endregion forms/select/no-options-message
        ))
    }
}

pub mod placeholder {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/placeholder
            Select::new(Customer::region)
                .options([("CA", "California"), ("NY", "New York"), ("TX", "Texas")])
                .placeholder("Choose a state")
                .without_selectable_placeholder(),
            //#endregion forms/select/placeholder
        ))
    }
}

pub mod wrapping {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/wrapping
            Select::new(Customer::newsletters)
                .enum_options()
                .without_option_label_wrapping(),
            //#endregion forms/select/wrapping
        ))
    }
}

pub mod max_items_for_processing {
    use crate::models::Customer;
    use halogen::form::{Form, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/max-items-for-processing
            Select::new(Customer::newsletters)
                .enum_options()
                .multiple()
                .max_items_for_processing(20),
            //#endregion forms/select/max-items-for-processing
        ))
    }
}

pub mod distinct_sibling_options {
    use crate::models::{Address, Customer};
    use halogen::form::{Form, Repeater, Select};
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/select/distinct-sibling-options
            Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
                address.components((Select::new(Address::label)
                    .options([
                        ("home", "Home"),
                        ("work", "Work"),
                        ("warehouse", "Warehouse"),
                    ])
                    .distinct_sibling_options()
                    .required(),))
            }),
            //#endregion forms/select/distinct-sibling-options
        ))
    }
}
