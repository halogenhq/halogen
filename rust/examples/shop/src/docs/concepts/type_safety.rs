//! The samples of docs/rust/concepts/type-safety.md.

pub mod typed_columns {
    //#region concepts/type-safety/1
    use halogen::form::{Form, TextInput, Toggle};

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sku).required().max_length(32),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
            Toggle::new(Product::featured),
        ))
    }
    //#endregion concepts/type-safety/1
}
