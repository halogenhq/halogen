//! The samples of docs/forms/phone-input.md.

pub mod usage {
    use crate::models::Customer;
    use halogen::form::{Form, PhoneInput};
    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            //#region forms/phone-input/1
            PhoneInput::new(Customer::phone).default_country("US"),
            //#endregion forms/phone-input/1
        ))
    }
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
