//! The samples of docs/forms/validation.md.

pub mod messages_additional_rules {
    //#region forms/validation/validation-rules-1
    use halogen::form::{RuleKind, TextInput};

    use crate::models::Product;

    fn main() {
        let _ = TextInput::new(Product::sku)
            .required()
            .max_length(32)
            .validation_attribute("stock code")
            .validation_message(
                RuleKind::MaxLength,
                "The :attribute must fit within :max characters.",
            );
    }
    //#endregion forms/validation/validation-rules-1
}
