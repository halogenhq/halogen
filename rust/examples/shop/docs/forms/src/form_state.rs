//! The samples of docs/rust/forms/form-state.md.

pub mod initial_loaded_values {
    //#region forms/form-state/1
    use halogen::form::TextInput;

    use crate::models::Product;

    fn main() {
        let _ = TextInput::new(Product::sku)
            .after_state_hydrated(|sku: String| sku.to_uppercase());
    }
    //#endregion forms/form-state/1
}
