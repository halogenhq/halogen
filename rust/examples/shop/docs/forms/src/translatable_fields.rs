//! The samples of docs/forms/translatable-fields.md.

pub mod required_locales {
    //#region forms/translatable-fields/required-locales
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::summary)
            .translatable()
            .required_locales(["en", "vi"]),))
    }
    //#endregion forms/translatable-fields/required-locales
}

pub mod expression {
    //#region forms/translatable-fields/expression
    use halogen::form::{Form, TextInput, Toggle, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::summary).translatable(),
            Toggle::new(Product::featured).visible_when(field(Product::summary).filled()),
        ))
    }
    //#endregion forms/translatable-fields/expression
}
