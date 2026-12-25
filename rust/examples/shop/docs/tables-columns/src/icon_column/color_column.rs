//! The samples of docs/tables/color-column.md.

pub mod usage {
    use halogen::form::{Form, TextInput};
    use halogen::table::{ColorColumn, Table};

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
                //#region tables/icon-column/color-column-1
                ColorColumn::new(Product::colors)
                    .label("Comes in")
                    .copyable()
                    .wrap(),
                //#endregion tables/icon-column/color-column-1
            ))
        }
    }
}

pub mod swatches {
    //#region tables/color-column/swatches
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
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name),
                ColorColumn::new(Product::colors),
            ))
        }
    }
    //#endregion tables/color-column/swatches
}
