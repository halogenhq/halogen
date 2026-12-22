//! The samples of docs/tables/filters.md.

pub mod usage {
    //#region tables/filters/select-filter-1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{SelectFilter, Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters((
                    SelectFilter::new(Product::status)
                        .options(ProductStatus::options())
                        .multiple()
                        .placeholder("Any status"),
                    SelectFilter::relationship(Product::category, Category::name)
                        .label("Category"),
                ))
        }
    }
    //#endregion tables/filters/select-filter-1
}

pub mod options_1 {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/select-filter-3
            SelectFilter::<Order>::new(Order::status).options([
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Processing, "Packing"),
            ]),
            //#endregion tables/filters/select-filter-3
        ))
    }
}

pub mod enum_options {
    use crate::models::Product;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.filters((
            //#region tables/filters/select-filter-4
            SelectFilter::<Product>::new(Product::status)
                .enum_options()
                .multiple(),
            //#endregion tables/filters/select-filter-4
        ))
    }
}

pub mod empty_option {
    use crate::models::Category;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Category>) -> Table<Category> {
        table.filters((
            //#region tables/filters/select-filter-5
            SelectFilter::relationship(Category::parent, Category::name)
                .label("Parent")
                .empty_option()
                .empty_option_label("Top level"),
            //#endregion tables/filters/select-filter-5
        ))
    }
}

pub mod default {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/select-filter-6
            SelectFilter::<Order>::new(Order::status)
                .options(OrderStatus::options())
                .multiple()
                .default([OrderStatus::Pending, OrderStatus::Processing]),
            //#endregion tables/filters/select-filter-6
        ))
    }
}

pub mod preload {
    use crate::models::{Customer, Order};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/select-filter-7
            SelectFilter::relationship(Order::customer, Customer::name)
                .searchable()
                .preload(),
            //#endregion tables/filters/select-filter-7
        ))
    }
}

pub mod query {
    use crate::models::{Category, Product, User};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.filters((
            //#region tables/filters/select-filter-8
            SelectFilter::relationship(Product::category, Category::name)
                .label("Shelf")
                .query_with(|query, _user: &User| {
                    query.filter(Category::parent_id.is_not_null())
                }),
            //#endregion tables/filters/select-filter-8
        ))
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

pub mod option_label {
    use crate::models::{Customer, Order};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/filters/select-filter-9
            SelectFilter::relationship(Order::customer, Customer::name)
                .searchable()
                .option_label_with(|customer: &Customer| {
                    format!("{} ({})", customer.name, customer.email)
                }),
            //#endregion tables/filters/select-filter-9
        ))
    }
}
