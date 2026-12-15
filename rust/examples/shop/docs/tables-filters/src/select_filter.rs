//! The samples of docs/rust/tables/select-filter.md.

pub mod usage {
    //#region tables/select-filter/1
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
    //#endregion tables/select-filter/1
}

pub mod options_1 {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/select-filter/3
            SelectFilter::<Order>::new(Order::status).options([
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Processing, "Packing"),
            ]),
            //#endregion tables/select-filter/3
        ))
    }
}

pub mod enum_options {
    use crate::models::Product;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.filters((
            //#region tables/select-filter/4
            SelectFilter::<Product>::new(Product::status)
                .enum_options()
                .multiple(),
            //#endregion tables/select-filter/4
        ))
    }
}

pub mod empty_option {
    use crate::models::Category;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Category>) -> Table<Category> {
        table.filters((
            //#region tables/select-filter/5
            SelectFilter::relationship(Category::parent, Category::name)
                .label("Parent")
                .empty_option()
                .empty_option_label("Top level"),
            //#endregion tables/select-filter/5
        ))
    }
}

pub mod default {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/select-filter/6
            SelectFilter::<Order>::new(Order::status)
                .options(OrderStatus::options())
                .multiple()
                .default([OrderStatus::Pending, OrderStatus::Processing]),
            //#endregion tables/select-filter/6
        ))
    }
}

pub mod preload {
    use crate::models::{Customer, Order};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/select-filter/7
            SelectFilter::relationship(Order::customer, Customer::name)
                .searchable()
                .preload(),
            //#endregion tables/select-filter/7
        ))
    }
}

pub mod query {
    use crate::models::{Category, Product, User};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.filters((
            //#region tables/select-filter/8
            SelectFilter::relationship(Product::category, Category::name)
                .label("Shelf")
                .query_with(|query, _user: &User| {
                    query.filter(Category::parent_id.is_not_null())
                }),
            //#endregion tables/select-filter/8
        ))
    }
}

pub mod option_label {
    use crate::models::{Customer, Order};
    use halogen::table::{SelectFilter, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/select-filter/9
            SelectFilter::relationship(Order::customer, Customer::name)
                .searchable()
                .option_label_with(|customer: &Customer| {
                    format!("{} ({})", customer.name, customer.email)
                }),
            //#endregion tables/select-filter/9
        ))
    }
}
