//! The samples of docs/tables/editable-columns.md.

pub mod usage {
    //#region tables/editable-cells/checkbox-column-1
    use halogen::form::{Checkbox, Form, TextInput};
    use halogen::table::{CheckboxColumn, Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                Checkbox::new(Product::featured),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                CheckboxColumn::new(Product::featured).label("Featured"),
            ))
        }
    }
    //#endregion tables/editable-cells/checkbox-column-1
}
