//! The samples of docs/forms/layout.md.

pub mod usage {
    //#region forms/layout/fused-group-1
    use halogen::form::{Form, FusedGroup, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((FusedGroup::new("Region and country").columns(3).schema((
            TextInput::new(Customer::region),
            TextInput::new(Customer::country).required().column_span(2),
        )),))
    }
    //#endregion forms/layout/fused-group-1
}
