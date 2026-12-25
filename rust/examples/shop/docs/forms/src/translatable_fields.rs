//! The samples of docs/forms/translatable-fields.md.

pub mod usage {
    //#region forms/translatable-fields/field
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::summary)
                .translatable()
                .max_length(160),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
    }
    //#endregion forms/translatable-fields/field
}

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
