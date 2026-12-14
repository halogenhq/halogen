//! The samples of docs/rust/concepts/schema-and-renderers.md.

pub mod declarations_produce_descriptions {
    //#region concepts/schema-and-renderers/1
    use halogen::form::{Form, Select, TextInput};

    use crate::models::{Category, Product};

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32),
            Select::relationship(Product::category_id, Category::name)
                .label("Category")
                .searchable()
                .required(),
        ))
    }
    //#endregion concepts/schema-and-renderers/1
}
