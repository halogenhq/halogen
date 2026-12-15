//! The samples of docs/rust/layouts/fused-group.md.

pub mod usage {
    //#region layouts/fused-group/1
    use halogen::form::{Form, FusedGroup, Repeater, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Address, Customer, CustomerPolicy};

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
                Repeater::new(Customer::addresses)
                    .schema(|address: Form<Address>| {
                        address.components((
                            TextInput::new(Address::label).required().max_length(50),
                            TextInput::new(Address::street).required(),
                            FusedGroup::new("Postal code and city").columns(3).schema((
                                TextInput::new(Address::postal_code).max_length(20),
                                TextInput::new(Address::city)
                                    .required()
                                    .max_length(100)
                                    .column_span(2),
                            )),
                            TextInput::new(Address::country).required().max_length(100),
                        ))
                    })
                    .item_label(Address::label),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion layouts/fused-group/1

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}
