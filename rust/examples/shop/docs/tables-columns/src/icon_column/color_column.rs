//! The samples of docs/tables/icon-column.md.

pub mod usage {
    //#region tables/icon-column/color-column-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{ColorColumn, Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                ColorColumn::new(Product::colors)
                    .label("Comes in")
                    .copyable()
                    .wrap(),
            ))
        }
    }
    //#endregion tables/icon-column/color-column-1
}
