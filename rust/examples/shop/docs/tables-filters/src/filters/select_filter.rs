//! The samples of docs/tables/filters.md.

pub mod options_1 {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/select-filter-3
            SelectFilter::new(Order::status).options([
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Processing, "Being packed"),
            ]),
            //#endregion tables/filters/select-filter-3
        ))
    }
}

pub mod enum_options {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/select-filter-enum
            SelectFilter::new(Order::status).enum_options(),
            //#endregion tables/filters/select-filter-enum
        ))
    }
}

pub mod multiple {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/select-filter-4
            SelectFilter::new(Product::status).enum_options().multiple(),
            //#endregion tables/filters/select-filter-4
        ))
    }
}

pub mod placeholder {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/select-filter-placeholder
            SelectFilter::new(Product::status)
                .enum_options()
                .placeholder("Any status"),
            //#endregion tables/filters/select-filter-placeholder
        ))
    }
}

pub mod empty_option {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),)).filters((
            //#region tables/filters/select-filter-5
            SelectFilter::new(Customer::region)
                .options([("CA", "California"), ("NY", "New York"), ("TX", "Texas")])
                .empty_option()
                .empty_option_label("No region"),
            //#endregion tables/filters/select-filter-5
        ))
    }
}

pub mod default {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/select-filter-6
            SelectFilter::new(Order::status)
                .enum_options()
                .multiple()
                .default([OrderStatus::Pending, OrderStatus::Processing]),
            //#endregion tables/filters/select-filter-6
        ))
    }
}

pub mod options_with {
    use crate::models::*;
    use halogen::table::{SelectFilter, Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/options-with
            SelectFilter::new(Order::shipping_country).options_with(
                |_user: User| async move {
                    let countries: Vec<String> = Order::query()
                        .distinct()
                        .order_by(Order::shipping_country)
                        .pluck(Order::shipping_country)
                        .await?;
                    Ok(countries
                        .into_iter()
                        .map(|country| (country.clone(), country))
                        .collect::<Vec<_>>())
                },
            ),
            //#endregion tables/filters/options-with
        ))
    }
}

pub mod relationship {
    use halogen::form::Form;
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),)).filters((
                //#region tables/filters/select-filter-1
                SelectFilter::relationship(Order::customer, Customer::name),
                //#endregion tables/filters/select-filter-1
            ))
        }
    }
}

pub mod preload {
    use halogen::form::Form;
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),)).filters((
                //#region tables/filters/select-filter-7
                SelectFilter::relationship(Order::customer, Customer::name)
                    .searchable()
                    .preload(),
                //#endregion tables/filters/select-filter-7
            ))
        }
    }
}

pub mod query {
    use halogen::form::Form;
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),)).filters((
                //#region tables/filters/select-filter-8
                SelectFilter::relationship(Product::category, Category::name).query_with(
                    |query, _user: &User| query.filter(Category::parent_id.is_not_null()),
                ),
                //#endregion tables/filters/select-filter-8
            ))
        }
    }
}

pub mod option_label {
    use halogen::form::Form;
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),)).filters((
                //#region tables/filters/select-filter-9
                SelectFilter::relationship(Order::customer, Customer::name)
                    .option_label_with(|customer: &Customer| {
                        format!("{} ({})", customer.name, customer.email)
                    }),
                //#endregion tables/filters/select-filter-9
            ))
        }
    }
}

pub mod of_a_query {
    use halogen::table::{SelectFilter, Table};
    use laravel::db::Builder;

    use crate::models::{Customer, Order, User};

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/select-filter-customer-country
            SelectFilter::query("customer_country")
                .label("Customer’s country")
                .multiple()
                .search_results_with(countries_matching)
                .option_labels_with(country_labels)
                .query_with(
                    |query: Builder<Order>, _user: &User, countries: &[String]| {
                        let customers = Customer::query()
                            .filter(Customer::country.is_in(countries.to_vec()))
                            .select_column(Customer::id);
                        query.filter(Order::customer_id.is_in(customers))
                    },
                ),
            //#endregion tables/filters/select-filter-customer-country
        ))
    }

    //#region tables/filters/select-filter-countries
    /// The first 50 countries that customers live in whose name holds `search`.
    async fn countries_matching(
        search: String,
    ) -> laravel::Result<Vec<(String, String)>> {
        let countries: Vec<String> = Customer::query()
            .filter(Customer::country.contains(&search))
            .distinct()
            .order_by(Customer::country)
            .limit(50)
            .pluck(Customer::country)
            .await?;
        Ok(countries
            .into_iter()
            .map(|country| (country.clone(), country))
            .collect())
    }

    /// The countries of `countries` that a customer lives in.
    async fn country_labels(
        countries: Vec<String>,
    ) -> laravel::Result<Vec<(String, String)>> {
        let known: Vec<String> = Customer::query()
            .filter(Customer::country.is_in(countries))
            .distinct()
            .pluck(Customer::country)
            .await?;
        Ok(known
            .into_iter()
            .map(|country| (country.clone(), country))
            .collect())
    }
    //#endregion tables/filters/select-filter-countries
}
