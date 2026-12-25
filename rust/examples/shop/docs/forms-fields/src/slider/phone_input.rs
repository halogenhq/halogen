//! The samples of docs/forms/phone-input.md.

pub mod usage {
    //#region forms/phone-input/1
    use halogen::form::{Form, PhoneInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((PhoneInput::new(Customer::phone).default_country("US"),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),))
        }
    }
    //#endregion forms/phone-input/1
}

pub mod only {
    use crate::models::Customer;
    use halogen::form::{Form, PhoneInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/phone-input/only
            PhoneInput::new(Customer::phone)
                .default_country("US")
                .only(["US", "CA", "GB"]),
            //#endregion forms/phone-input/only
        ))
    }
}

pub mod national {
    use crate::models::Customer;
    use halogen::form::{Form, PhoneFormat, PhoneInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/phone-input/national
            PhoneInput::new(Customer::phone)
                .default_country("US")
                .format(PhoneFormat::National),
            //#endregion forms/phone-input/national
        ))
    }
}

pub mod autocomplete {
    use crate::models::Customer;
    use halogen::form::{Autocomplete, Form, PhoneInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/phone-input/autocomplete
            PhoneInput::new(Customer::phone)
                .default_country("US")
                .autocomplete(Autocomplete::Off),
            //#endregion forms/phone-input/autocomplete
        ))
    }
}
