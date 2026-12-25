//! The samples of docs/forms/index.md.

pub mod initial_loaded_values {
    use crate::models::Product;
    use halogen::form::{Form, TextInput};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/index/form-state-1
            TextInput::new(Product::sku)
                .label("SKU")
                .after_state_hydrated(|sku: String| sku.to_uppercase()),
            //#endregion forms/index/form-state-1
        ])
    }
}
