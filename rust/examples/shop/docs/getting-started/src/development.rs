//! The samples of docs/rust/getting-started/development.md.

pub mod change_resource {
    //#region getting-started/development/2
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }
    //#endregion getting-started/development/2
}
