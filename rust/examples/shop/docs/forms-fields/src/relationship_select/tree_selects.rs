//! The samples of docs/forms/relationship-select.md.

pub mod expanded {
    use crate::models::{Category, Product};
    use halogen::form::{Form, Select};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/relationship-select/tree-selects-3
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .label("Category")
                .required()
                .expanded(),
            //#endregion forms/relationship-select/tree-selects-3
        ])
    }
}
