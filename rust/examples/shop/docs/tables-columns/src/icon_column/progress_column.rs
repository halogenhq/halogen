//! The samples of docs/tables/progress-column.md.

pub mod usage {
    use halogen::form::{Form, TextInput};
    use halogen::table::{ProgressColumn, Table};

    use crate::models::{Product, ProductPolicy};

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
            table.columns((
                //#region tables/icon-column/progress-column-1
                ProgressColumn::new(Product::stock)
                    .max_value(100)
                    .sortable(),
                //#endregion tables/icon-column/progress-column-1
            ))
        }
    }
}

pub mod max {
    use halogen::form::Form;
    use halogen::table::{ProgressColumn, Table};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                //#region tables/icon-column/progress-column-3
                ProgressColumn::new(Product::sale_price)
                    .max(Product::price)
                    .placeholder("Not on sale"),
                //#endregion tables/icon-column/progress-column-3
            ))
        }
    }
}

pub mod max_with {
    use halogen::table::{ProgressColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/progress-column-4
            ProgressColumn::new(Product::stock).max_with(|product: &Product| {
                product.stock_levels.as_ref().map(|levels| levels[1])
            }),
            //#endregion tables/icon-column/progress-column-4
        ))
    }
}

pub mod thresholds {
    use halogen::Color;
    use halogen::table::{ProgressColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/progress-column-5
            ProgressColumn::new(Product::stock)
                .max_value(100)
                .color(Color::Danger)
                .thresholds([(20, Color::Warning), (50, Color::Success)]),
            //#endregion tables/icon-column/progress-column-5
        ))
    }
}

pub mod lower_is_better {
    use halogen::table::{ProgressColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/progress-column-6
            ProgressColumn::new(Product::cost)
                .max(Product::price)
                .placeholder("No cost yet")
                .lower_is_better(),
            //#endregion tables/icon-column/progress-column-6
        ))
    }
}

pub mod description_with {
    use halogen::table::{ProgressColumn, Table};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/progress-column-7
            ProgressColumn::new(Product::stock)
                .max_value(100)
                .description_with(|product: &Product| {
                    (product.stock < 30).then(|| "Running low".to_owned())
                }),
            //#endregion tables/icon-column/progress-column-7
        ))
    }
}

pub mod count {
    use halogen::form::Form;
    use halogen::table::{ProgressColumn, Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/icon-column/progress-column-8
                ProgressColumn::count(Customer::orders)
                    .label("Loyalty")
                    .max_value(10),
                //#endregion tables/icon-column/progress-column-8
            ))
        }
    }
}

pub mod sum {
    use halogen::form::Form;
    use halogen::table::{ProgressColumn, Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/icon-column/progress-column-9
                ProgressColumn::sum(Customer::orders, Order::total)
                    .label("Spent")
                    .max_value(1_000.0),
                //#endregion tables/icon-column/progress-column-9
            ))
        }
    }
}

pub mod tooltip {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/progress-column/tooltip
            ProgressColumn::new(Product::stock)
                .max_value(100)
                .tooltip_with(|product: &Product| {
                    format!("{} units in stock", product.stock)
                }),
            //#endregion tables/progress-column/tooltip
        ))
    }
}
