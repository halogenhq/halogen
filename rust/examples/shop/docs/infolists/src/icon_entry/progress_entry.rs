//! The samples of docs/infolists/color-and-progress-entries.md.

pub mod usage {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/progress-entry-1
            ProgressEntry::new(Product::stock).max_value(100),
            //#endregion infolists/icon-entry/progress-entry-1
        ])
    }
}

pub mod max {
    use halogen::entries::{Infolist, ProgressEntry};

    use crate::models::{Product, ProductPolicy};

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/progress-entry-3
            ProgressEntry::new(Product::cost)
                .max(Product::price)
                .visible_for(ProductPolicy::view_cost),
            //#endregion infolists/icon-entry/progress-entry-3
        ])
    }
}

pub mod max_with {
    use halogen::entries::{Infolist, ProgressEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/progress-entry-4
            ProgressEntry::new(Product::stock).max_with(|product: &Product| {
                product.stock_levels.as_ref().map(|levels| levels[1])
            }),
            //#endregion infolists/icon-entry/progress-entry-4
        ])
    }
}

pub mod thresholds {
    use halogen::Color;
    use halogen::entries::{Infolist, ProgressEntry};

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/icon-entry/progress-entry-5
            ProgressEntry::new(Product::stock)
                .max_value(100)
                .color(Color::Danger)
                .thresholds([(20, Color::Warning), (50, Color::Success)]),
            //#endregion infolists/icon-entry/progress-entry-5
        ])
    }
}

pub mod lower_is_better {
    use halogen::entries::{Infolist, ProgressEntry};

    use crate::models::{Product, ProductPolicy};

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/color-and-progress-entries/lower-is-better
            ProgressEntry::new(Product::cost)
                .max(Product::price)
                .lower_is_better()
                .visible_for(ProductPolicy::view_cost),
            //#endregion infolists/color-and-progress-entries/lower-is-better
        ])
    }
}

pub mod count {
    use halogen::entries::{Infolist, ProgressEntry};
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components([
                //#region infolists/icon-entry/progress-entry-6
                ProgressEntry::count(Customer::orders)
                    .label("Loyalty")
                    .max_value(10),
                //#endregion infolists/icon-entry/progress-entry-6
            ])
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}

pub mod sum {
    use halogen::entries::{Infolist, ProgressEntry};
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components([
                //#region infolists/icon-entry/progress-entry-7
                ProgressEntry::sum(Customer::orders, Order::total)
                    .label("Spent")
                    .max_value(1_000.0),
                //#endregion infolists/icon-entry/progress-entry-7
            ])
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}
