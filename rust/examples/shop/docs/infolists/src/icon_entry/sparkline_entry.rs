//! The samples of docs/infolists/icon-entry.md.

pub mod trend {
    use halogen::entries::{Infolist, SparklineEntry};
    use halogen::form::Form;
    use halogen::table::Table;
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((
                //#region infolists/icon-entry/sparkline-entry-1
                SparklineEntry::trend(Customer::orders, Order::placed_at)
                    .per(Interval::Month)
                    .last(12)
                    .label("Orders per month"),
                //#endregion infolists/icon-entry/sparkline-entry-1
            ))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}
