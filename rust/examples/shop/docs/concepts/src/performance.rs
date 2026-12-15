//! The samples of docs/rust/concepts/performance.md.

pub mod counts_pagination {
    //#region concepts/performance/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
                .columns((TextColumn::new(Customer::name).searchable().sortable(),))
                .count_limit(10_000)
        }
    }
    //#endregion concepts/performance/1
}
