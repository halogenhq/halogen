//! The samples of docs/rust/getting-started/index.md.

pub mod choose_starting_point {
    //#region getting-started/index/1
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
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .sortable()
                    .searchable(),
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .sortable(),
            ))
        }
    }
    //#endregion getting-started/index/1
}
